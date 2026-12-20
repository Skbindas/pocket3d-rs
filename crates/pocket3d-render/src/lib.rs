//! Multi-core BVH path tracer (`std::thread::scope`) + pure-Rust PNG & Y4M writers.

use std::f64::consts::PI;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::thread;

use pocket3d_core::{Aabb, Material, SceneCamera, SceneLight, Shader, Vec3};
use pocket3d_lang::{Scene, SkyConfig};

/// Fast deterministic xorshift64* PRNG (no external crate required).
struct Rng(u64);
impl Rng {
    #[inline]
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    #[inline]
    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }
}

#[derive(Clone, Copy)]
struct Ray {
    orig: Vec3,
    dir: Vec3,
    inv_dir: Vec3,
}

impl Ray {
    #[inline]
    fn new(orig: Vec3, dir: Vec3) -> Self {
        let d = dir.normalize();
        Self {
            orig,
            dir: d,
            inv_dir: Vec3::new(
                if d.x.abs() > 1e-12 { 1.0 / d.x } else { f64::INFINITY },
                if d.y.abs() > 1e-12 { 1.0 / d.y } else { f64::INFINITY },
                if d.z.abs() > 1e-12 { 1.0 / d.z } else { f64::INFINITY },
            ),
        }
    }
    #[inline]
    fn new_unit(orig: Vec3, unit_dir: Vec3) -> Self {
        Self {
            orig,
            dir: unit_dir,
            inv_dir: Vec3::new(
                if unit_dir.x.abs() > 1e-12 { 1.0 / unit_dir.x } else { f64::INFINITY },
                if unit_dir.y.abs() > 1e-12 { 1.0 / unit_dir.y } else { f64::INFINITY },
                if unit_dir.z.abs() > 1e-12 { 1.0 / unit_dir.z } else { f64::INFINITY },
            ),
        }
    }
}

#[derive(Clone, Copy)]
struct Tri {
    v0: Vec3,
    e1: Vec3,
    e2: Vec3,
    normal: Vec3,
    n0: Vec3,
    n1: Vec3,
    n2: Vec3,
    smooth: bool,
    mat_idx: usize,
    bbox: Aabb,
    centroid: Vec3,
}

struct Hit {
    pos: Vec3,
    normal: Vec3,
    front_face: bool,
    mat_idx: usize,
}

struct BvhNode {
    bbox: Aabb,
    left: usize,
    right: usize,
    start: usize,
    count: usize,
}

struct Bvh {
    tris: Vec<Tri>,
    nodes: Vec<BvhNode>,
}

#[inline]
fn hit_aabb_dist(b: &Aabb, r: &Ray, t_max: f64) -> Option<f64> {
    let tx0 = (b.min.x - r.orig.x) * r.inv_dir.x;
    let tx1 = (b.max.x - r.orig.x) * r.inv_dir.x;
    let (mut tmin, mut tmax) = if tx0 <= tx1 { (tx0, tx1) } else { (tx1, tx0) };
    if tmin < 0.0005 { tmin = 0.0005; }
    if tmax > t_max { tmax = t_max; }
    if tmax < tmin { return None; }

    let ty0 = (b.min.y - r.orig.y) * r.inv_dir.y;
    let ty1 = (b.max.y - r.orig.y) * r.inv_dir.y;
    let (tymin, tymax) = if ty0 <= ty1 { (ty0, ty1) } else { (ty1, ty0) };
    if tymin > tmin { tmin = tymin; }
    if tymax < tmax { tmax = tymax; }
    if tmax < tmin { return None; }

    let tz0 = (b.min.z - r.orig.z) * r.inv_dir.z;
    let tz1 = (b.max.z - r.orig.z) * r.inv_dir.z;
    let (tzmin, tzmax) = if tz0 <= tz1 { (tz0, tz1) } else { (tz1, tz0) };
    if tzmin > tmin { tmin = tzmin; }
    if tzmax < tmax { tmax = tzmax; }
    if tmax >= tmin { Some(tmin) } else { None }
}

#[inline]
fn hit_aabb(b: &Aabb, r: &Ray, t_max: f64) -> bool {
    hit_aabb_dist(b, r, t_max).is_some()
}

#[inline]
fn hit_tri(t: &Tri, r: &Ray, t_max: f64) -> Option<(f64, f64, f64)> {
    let pvec = r.dir.cross(t.e2);
    let det = t.e1.dot(pvec);
    if det.abs() < 1e-10 {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = r.orig.sub(t.v0);
    let u = tvec.dot(pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = tvec.cross(t.e1);
    let v = r.dir.dot(qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let dist = t.e2.dot(qvec) * inv_det;
    if dist > 0.0005 && dist < t_max {
        Some((dist, u, v))
    } else {
        None
    }
}

impl Bvh {
    fn build(mut tris: Vec<Tri>) -> Self {
        let mut nodes = Vec::with_capacity(tris.len().max(1) * 2);
        if !tris.is_empty() {
            let n = tris.len();
            Self::build_node(&mut tris, &mut nodes, 0, n);
        }
        Self { tris, nodes }
    }

    fn build_node(tris: &mut [Tri], nodes: &mut Vec<BvhNode>, start: usize, end: usize) -> usize {
        let mut bbox = Aabb::empty();
        for t in &tris[start..end] {
            bbox = bbox.merge(&t.bbox);
        }
        let node_idx = nodes.len();
        nodes.push(BvhNode {
            bbox,
            left: 0,
            right: 0,
            start,
            count: end - start,
        });
        let count = end - start;
        if count <= 4 {
            return node_idx;
        }
        let size = bbox.size();
        let axis = if size.x >= size.y && size.x >= size.z {
            0
        } else if size.y >= size.z {
            1
        } else {
            2
        };
        let mid = start + count / 2;
        tris[start..end].sort_by(|a, b| {
            let va = match axis { 0 => a.centroid.x, 1 => a.centroid.y, _ => a.centroid.z };
            let vb = match axis { 0 => b.centroid.x, 1 => b.centroid.y, _ => b.centroid.z };
            va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
        });
        let left = Self::build_node(tris, nodes, start, mid);
        let right = Self::build_node(tris, nodes, mid, end);
        nodes[node_idx].left = left;
        nodes[node_idx].right = right;
        nodes[node_idx].count = 0;
        node_idx
    }

    fn intersect(&self, r: &Ray) -> Option<Hit> {
        if self.nodes.is_empty() {
            return None;
        }
        let mut stack = [(0usize, 0.0f64); 64];
        let root_t = hit_aabb_dist(&self.nodes[0].bbox, r, f64::INFINITY)?;
        let mut sp = 1usize;
        stack[0] = (0, root_t);
        let mut closest_t = f64::INFINITY;
        let mut best_uv = (0.0f64, 0.0f64);
        let mut best_tri: Option<&Tri> = None;

        while sp > 0 {
            sp -= 1;
            let (idx, node_t) = stack[sp];
            if node_t >= closest_t {
                continue;
            }
            let node = &self.nodes[idx];
            if node.count > 0 {
                for t in &self.tris[node.start..node.start + node.count] {
                    if let Some((d, u, v)) = hit_tri(t, r, closest_t) {
                        closest_t = d;
                        best_uv = (u, v);
                        best_tri = Some(t);
                    }
                }
            } else if sp + 2 <= stack.len() {
                let tl = hit_aabb_dist(&self.nodes[node.left].bbox, r, closest_t);
                let tr = hit_aabb_dist(&self.nodes[node.right].bbox, r, closest_t);
                match (tl, tr) {
                    (Some(dl), Some(dr)) => {
                        // Push farther child first so closer child pops first.
                        if dl <= dr {
                            stack[sp] = (node.right, dr);
                            stack[sp + 1] = (node.left, dl);
                        } else {
                            stack[sp] = (node.left, dl);
                            stack[sp + 1] = (node.right, dr);
                        }
                        sp += 2;
                    }
                    (Some(dl), None) => {
                        stack[sp] = (node.left, dl);
                        sp += 1;
                    }
                    (None, Some(dr)) => {
                        stack[sp] = (node.right, dr);
                        sp += 1;
                    }
                    (None, None) => {}
                }
            }
        }

        best_tri.map(|t| {
            let pos = r.orig.add(r.dir.mul(closest_t));
            let geom_n = if t.smooth {
                let w = 1.0 - best_uv.0 - best_uv.1;
                t.n0.mul(w).add(t.n1.mul(best_uv.0)).add(t.n2.mul(best_uv.1)).normalize()
            } else {
                t.normal
            };
            let front_face = r.dir.dot(t.normal) < 0.0;
            let normal = if front_face { geom_n } else { geom_n.mul(-1.0) };
            Hit {
                pos,
                normal,
                front_face,
                mat_idx: t.mat_idx,
            }
        })
    }

    /// Fast boolean shadow-ray occlusion test — exits immediately on the first blocking triangle.
    #[inline]
    fn occluded(&self, r: &Ray, max_dist: f64) -> bool {
        if self.nodes.is_empty() {
            return false;
        }
        let mut stack = [0usize; 64];
        let mut sp = 1usize;
        stack[0] = 0;
        while sp > 0 {
            sp -= 1;
            let node = &self.nodes[stack[sp]];
            if !hit_aabb(&node.bbox, r, max_dist) {
                continue;
            }
            if node.count > 0 {
                for t in &self.tris[node.start..node.start + node.count] {
                    if hit_tri(t, r, max_dist).is_some() {
                        return true;
                    }
                }
            } else if sp + 2 <= stack.len() {
                stack[sp] = node.left;
                stack[sp + 1] = node.right;
                sp += 2;
            }
        }
        false
    }
}

fn sky_color(dir: Vec3, sky: &SkyConfig) -> Vec3 {
    let z = dir.z;
    if z >= 0.0 {
        let t = z.powf(0.55).clamp(0.0, 1.0);
        sky.horizon.mul(1.0 - t).add(sky.zenith.mul(t))
    } else {
        let t = (-z).powf(0.5).clamp(0.0, 1.0);
        sky.horizon.mul(0.55 * (1.0 - t)).add(sky.ground.mul(t))
    }
}

fn random_in_unit_sphere(rng: &mut Rng) -> Vec3 {
    loop {
        let v = Vec3::new(rng.next_f64() * 2.0 - 1.0, rng.next_f64() * 2.0 - 1.0, rng.next_f64() * 2.0 - 1.0);
        if v.len_sq() <= 1.0 && v.len_sq() > 1e-6 {
            return v;
        }
    }
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v.sub(n.mul(2.0 * v.dot(n)))
}

fn refract(uv: Vec3, n: Vec3, etai_over_etat: f64) -> Option<Vec3> {
    let cos_theta = uv.mul(-1.0).dot(n).min(1.0);
    let r_out_perp = uv.add(n.mul(cos_theta)).mul(etai_over_etat);
    let k = 1.0 - r_out_perp.len_sq();
    if k < 0.0 {
        None
    } else {
        Some(r_out_perp.add(n.mul(-k.sqrt())))
    }
}

fn schlick(cosine: f64, ior: f64) -> f64 {
    let r0 = ((1.0 - ior) / (1.0 + ior)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

/// Evaluate procedural surface shader color at world position `p`.
#[inline]
fn eval_albedo(mat: &Material, p: Vec3) -> Vec3 {
    match mat.shader {
        Shader::Solid => mat.color,
        Shader::Wood => {
            let w = (p.y * 5.2 + (p.x * 2.1 + p.z * 3.0).sin() * 0.45).sin() * 0.5 + 0.5;
            let rings = (w * 3.2 + (p.x * 9.0 + p.y * 1.4).sin() * 0.15).fract();
            let grain = 0.68 + 0.32 * rings;
            let dark = mat.color.mul(0.55);
            dark.mul(1.0 - grain).add(mat.color.mul(grain))
        }
        Shader::Marble => {
            let n = (p.x * 2.3 + p.y * 1.7 + p.z * 2.9).sin()
                + 0.5 * (p.x * 5.1 - p.y * 4.3 + p.z * 3.7).sin();
            let vein = (p.x * 3.2 + p.y * 2.2 + n * 1.1).sin().abs().powf(0.35);
            let vein_col = mat.color.mul(0.45);
            vein_col.mul(1.0 - vein).add(mat.color.mul(vein))
        }
        Shader::Checker => {
            let xi = (p.x * 1.5).floor() as i64;
            let yi = (p.y * 1.5).floor() as i64;
            let zi = (p.z * 1.5).floor() as i64;
            if (xi + yi + zi) & 1 == 0 {
                mat.color
            } else {
                mat.color.mul(0.32)
            }
        }
        Shader::Brushed => {
            let streak = 0.90 + 0.10 * ((p.z * 95.0 + p.x * 12.0).sin() * 0.5 + 0.5);
            mat.color.mul(streak)
        }
    }
}

fn trace(
    mut ray: Ray,
    bvh: &Bvh,
    mats: &[Material],
    lights: &[SceneLight],
    sky: &SkyConfig,
    rng: &mut Rng,
    max_depth: u32,
) -> Vec3 {
    let mut throughput = Vec3::new(1.0, 1.0, 1.0);
    let mut radiance = Vec3::ZERO;

    for _depth in 0..max_depth {
        let Some(hit) = bvh.intersect(&ray) else {
            radiance = radiance.add(throughput.mul_vec(sky_color(ray.dir, sky)));
            break;
        };
        let mat = &mats[hit.mat_idx];
        let albedo = eval_albedo(mat, hit.pos);
        if mat.emission.len_sq() > 1e-6 {
            radiance = radiance.add(throughput.mul_vec(mat.emission));
        }

        // Direct lighting (next-event estimation) for diffuse/non-mirror surfaces
        if mat.transmission < 0.5 && mat.metallic < 0.9 {
            for light in lights {
                let jitter = random_in_unit_sphere(rng).mul(light.radius);
                let to_l = light.pos.add(jitter).sub(hit.pos);
                let dist = to_l.len();
                let l_dir = to_l.mul(1.0 / dist.max(1e-6));
                let ndotl = hit.normal.dot(l_dir);
                if ndotl > 0.0 {
                    let s_ray = Ray::new_unit(hit.pos.add(hit.normal.mul(0.001)), l_dir);
                    if !bvh.occluded(&s_ray, dist - 0.01) {
                        let atten = light.intensity / (dist * dist + 1.0);
                        let diffuse_w = (1.0 - mat.metallic) / PI;
                        radiance = radiance.add(
                            throughput
                                .mul_vec(albedo)
                                .mul_vec(light.color)
                                .mul(ndotl * atten * diffuse_w * 3.2),
                        );
                    }
                }
            }
        }

        // Glass / Dielectric
        if mat.transmission > 0.5 {
            let ratio = if hit.front_face { 1.0 / mat.ior } else { mat.ior };
            let unit_dir = ray.dir;
            let cos_theta = unit_dir.mul(-1.0).dot(hit.normal).min(1.0);
            let dir = if schlick(cos_theta, mat.ior) > rng.next_f64() {
                reflect(unit_dir, hit.normal)
            } else {
                refract(unit_dir, hit.normal, ratio).unwrap_or_else(|| reflect(unit_dir, hit.normal))
            };
            let offset = if dir.dot(hit.normal) > 0.0 { hit.normal.mul(0.001) } else { hit.normal.mul(-0.001) };
            throughput = throughput.mul_vec(albedo);
            ray = Ray::new(hit.pos.add(offset), dir);
            continue;
        }

        // Metal vs Diffuse bounce
        if rng.next_f64() < mat.metallic {
            let refl = reflect(ray.dir, hit.normal);
            let fuzz = random_in_unit_sphere(rng).mul(mat.roughness * mat.roughness);
            let next_dir = refl.add(fuzz).normalize();
            if next_dir.dot(hit.normal) <= 0.0 {
                break;
            }
            throughput = throughput.mul_vec(albedo);
            ray = Ray::new_unit(hit.pos.add(hit.normal.mul(0.001)), next_dir);
        } else {
            let diff_dir = hit.normal.add(random_in_unit_sphere(rng).normalize()).normalize();
            throughput = throughput.mul_vec(albedo).mul(0.88);
            if throughput.x.max(throughput.y).max(throughput.z) < 0.04 {
                break;
            }
            ray = Ray::new_unit(hit.pos.add(hit.normal.mul(0.001)), diff_dir);
        }
    }

    radiance
}

#[inline]
fn aces_tonemap(x: f64) -> f64 {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    ((x * (a * x + b)) / (x * (c * x + d) + e)).clamp(0.0, 1.0)
}

#[inline]
fn srgb_lut() -> &'static [u8; 1025] {
    use std::sync::OnceLock;
    static LUT: OnceLock<[u8; 1025]> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut table = [0u8; 1025];
        for (i, slot) in table.iter_mut().enumerate() {
            let mapped = i as f64 / 1024.0;
            let srgb = if mapped <= 0.0031308 {
                12.92 * mapped
            } else {
                1.055 * mapped.powf(1.0 / 2.4) - 0.055
            };
            *slot = (srgb.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
        table
    })
}

#[inline]
fn to_srgb_u8_lut(linear: f64, lut: &[u8; 1025]) -> u8 {
    let mapped = aces_tonemap(linear.max(0.0));
    lut[(mapped * 1024.0 + 0.5) as usize]
}

/// Rendered RGB8 image buffer.
pub struct FrameBuffer {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

/// Render a `Scene` in parallel across all available CPU cores.
pub fn render_scene(scene: &Scene, width: u32, height: u32, samples: u32) -> FrameBuffer {
    let mut tris = Vec::new();
    let mut mats = Vec::with_capacity(scene.parts.len());

    for part in &scene.parts {
        let mat_idx = mats.len();
        mats.push(part.material.clone());
        let cnorms = if part.smooth {
            Some(part.mesh.compute_crease_normals(part.crease_deg))
        } else {
            None
        };
        for (fi, &f) in part.mesh.faces.iter().enumerate() {
            let v0 = part.mesh.vertices[f[0]];
            let v1 = part.mesh.vertices[f[1]];
            let v2 = part.mesh.vertices[f[2]];
            let e1 = v1.sub(v0);
            let e2 = v2.sub(v0);
            let normal = e1.cross(e2).normalize();
            if normal.len_sq() < 1e-6 {
                continue;
            }
            let (n0, n1, n2) = if let Some(ref cn) = cnorms {
                (cn[fi][0], cn[fi][1], cn[fi][2])
            } else {
                (normal, normal, normal)
            };
            let mut bbox = Aabb::empty();
            bbox.include(v0);
            bbox.include(v1);
            bbox.include(v2);
            let centroid = v0.add(v1).add(v2).mul(1.0 / 3.0);
            tris.push(Tri { v0, e1, e2, normal, n0, n1, n2, smooth: part.smooth, mat_idx, bbox, centroid });
        }
    }

    let bvh = Bvh::build(tris);
    let cam: SceneCamera = scene.camera;
    let forward = cam.target.sub(cam.pos).normalize();
    let up_hint = if forward.z.abs() > 0.99 { Vec3::Y } else { Vec3::Z };
    let right = forward.cross(up_hint).normalize();
    let up = right.cross(forward).normalize();
    let aspect = width as f64 / height.max(1) as f64;
    let half_h = (cam.fov_deg.to_radians() * 0.5).tan();
    let half_w = half_h * aspect;

    let max_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(height as usize).max(1);
    let mut rgb = vec![0u8; (width * height * 3) as usize];
    let inv_spp = 1.0 / samples.max(1) as f64;
    let w_usize = width as usize;
    let row_stride = w_usize * 3;
    let chunk_rows = 4usize;

    let srgb = srgb_lut();
    // Dynamic work queue eliminates stragglers on hybrid P/E-core CPUs (Intel 12th gen, ARM big.LITTLE).
    let work: std::sync::Mutex<Vec<(usize, &mut [u8])>> = std::sync::Mutex::new(
        rgb.chunks_mut(chunk_rows * row_stride)
            .enumerate()
            .map(|(ci, band)| (ci * chunk_rows, band))
            .collect(),
    );
    let work_ref = &work;
    let bvh_ref = &bvh;
    let mats_ref = &mats;
    let lights_ref = &scene.lights;
    let sky_ref = &scene.sky;
    let spp = samples.max(1);
    thread::scope(|scope| {
        for _ in 0..max_threads {
            scope.spawn(move || {
                loop {
                    let Some((y_start, band)) = work_ref.lock().unwrap().pop() else {
                        break;
                    };
                    let row_count = band.len() / row_stride;
                    for local_y in 0..row_count {
                        let y = y_start + local_y;
                        let mut rng = Rng(((y as u64).wrapping_mul(0x9E3779B97F4A7C15)) ^ 0xD1B54A32D192ED03);
                        let row_off = local_y * row_stride;
                        for x in 0..w_usize {
                            let mut sum = Vec3::ZERO;
                            for _s in 0..spp {
                                let u = ((x as f64 + rng.next_f64()) / width as f64) * 2.0 - 1.0;
                                let v = 1.0 - ((y as f64 + rng.next_f64()) / height as f64) * 2.0;
                                let dir = forward.add(right.mul(u * half_w)).add(up.mul(v * half_h));
                                let ray = Ray::new(cam.pos, dir);
                                sum = sum.add(trace(ray, bvh_ref, mats_ref, lights_ref, sky_ref, &mut rng, 4));
                            }
                            let off = row_off + x * 3;
                            band[off] = to_srgb_u8_lut(sum.x * inv_spp, srgb);
                            band[off + 1] = to_srgb_u8_lut(sum.y * inv_spp, srgb);
                            band[off + 2] = to_srgb_u8_lut(sum.z * inv_spp, srgb);
                        }
                    }
                }
            });
        }
    });

    if scene.render.denoise && width >= 8 && height >= 8 {
        atrous_denoise(&mut rgb, width as usize, height as usize);
    }
    if scene.render.bloom > 0.01 && width >= 4 && height >= 4 {
        apply_bloom(&mut rgb, width as usize, height as usize, scene.render.bloom);
    }

    FrameBuffer { width, height, rgb }
}

/// Multi-core two-pass A-Trous edge-preserving wavelet denoiser with precomputed exp() LUT
/// and clamp-free interior row fast path.
pub fn atrous_denoise(rgb: &mut [u8], w: usize, h: usize) {
    let max_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let n_threads = ((w * h) / 40_000).clamp(1, max_threads).min(h).max(1);
    let rows_per_chunk = h.div_ceil(n_threads);
    let mut tmp = vec![0u8; rgb.len()];

    for &(step, sigma_c) in &[(1usize, 22.0f32), (2usize, 16.0f32)] {
        // 512-entry exp LUT covering dc in [0, 6 * 2 * sigma_c^2]
        let max_dc = 12.0 * sigma_c * sigma_c;
        let inv_step = 511.0 / max_dc;
        let inv_sc2 = 1.0 / (2.0 * sigma_c * sigma_c);
        let mut lut = [0.0f32; 512];
        for (i, slot) in lut.iter_mut().enumerate() {
            let dc = i as f32 / inv_step;
            *slot = (-dc * inv_sc2).exp();
        }

        let src_ref: &[u8] = rgb;
        let lut_ref = &lut;
        let step_bytes = step * 3;
        thread::scope(|scope| {
            for (ci, band) in tmp.chunks_mut(rows_per_chunk * w * 3).enumerate() {
                let y_start = ci * rows_per_chunk;
                scope.spawn(move || {
                    let rc = band.len() / (w * 3);
                    for ly in 0..rc {
                        let y = y_start + ly;
                        let out_row = ly * w * 3;
                        if y >= step && y + step < h && w > step * 2 {
                            let r_m = (y - step) * w * 3;
                            let r_0 = y * w * 3;
                            let r_p = (y + step) * w * 3;
                            let rows = [r_m, r_0, r_p];
                            // Fast interior pixels: zero clamping/bounds math
                            for x in step..(w - step) {
                                let xb = x * 3;
                                let idx = r_0 + xb;
                                let cr = src_ref[idx] as i32;
                                let cg = src_ref[idx + 1] as i32;
                                let cb = src_ref[idx + 2] as i32;
                                let (mut sr, mut sg, mut sb, mut sw) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                                for (ri, &ro) in rows.iter().enumerate() {
                                    let is_yc = ri == 1;
                                    let cols = [xb - step_bytes, xb, xb + step_bytes];
                                    for (ci2, &cb_off) in cols.iter().enumerate() {
                                        let ni = ro + cb_off;
                                        let nr = src_ref[ni] as i32;
                                        let ng = src_ref[ni + 1] as i32;
                                        let nb = src_ref[ni + 2] as i32;
                                        let dr = nr - cr;
                                        let dg = ng - cg;
                                        let db = nb - cb;
                                        let dc = (dr * dr + dg * dg + db * db) as f32;
                                        let li = ((dc * inv_step) as usize).min(511);
                                        let sp = if is_yc && ci2 == 1 {
                                            1.0
                                        } else if is_yc || ci2 == 1 {
                                            0.65
                                        } else {
                                            0.42
                                        };
                                        let wt = sp * lut_ref[li];
                                        sr += nr as f32 * wt;
                                        sg += ng as f32 * wt;
                                        sb += nb as f32 * wt;
                                        sw += wt;
                                    }
                                }
                                let inv = 1.0 / sw.max(1e-6);
                                let out = out_row + xb;
                                band[out] = (sr * inv).clamp(0.0, 255.0) as u8;
                                band[out + 1] = (sg * inv).clamp(0.0, 255.0) as u8;
                                band[out + 2] = (sb * inv).clamp(0.0, 255.0) as u8;
                            }
                            // Border columns on interior rows
                            for x in (0..step).chain((w - step)..w) {
                                atrous_pixel_clamped(src_ref, band, lut_ref, w, h, step, inv_step, x, y, out_row);
                            }
                        } else {
                            for x in 0..w {
                                atrous_pixel_clamped(src_ref, band, lut_ref, w, h, step, inv_step, x, y, out_row);
                            }
                        }
                    }
                });
            }
        });
        rgb.copy_from_slice(&tmp);
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn atrous_pixel_clamped(
    src_ref: &[u8],
    band: &mut [u8],
    lut_ref: &[f32; 512],
    w: usize,
    h: usize,
    step: usize,
    inv_step: f32,
    x: usize,
    y: usize,
    out_row: usize,
) {
    let idx = (y * w + x) * 3;
    let cr = src_ref[idx] as i32;
    let cg = src_ref[idx + 1] as i32;
    let cb = src_ref[idx + 2] as i32;
    let (mut sr, mut sg, mut sb, mut sw) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for dy in -1isize..=1 {
        let ny = (y as isize + dy * step as isize).clamp(0, h as isize - 1) as usize;
        let row_off = ny * w;
        for dx in -1isize..=1 {
            let nx = (x as isize + dx * step as isize).clamp(0, w as isize - 1) as usize;
            let ni = (row_off + nx) * 3;
            let nr = src_ref[ni] as i32;
            let ng = src_ref[ni + 1] as i32;
            let nb = src_ref[ni + 2] as i32;
            let dr = nr - cr;
            let dg = ng - cg;
            let db = nb - cb;
            let dc = (dr * dr + dg * dg + db * db) as f32;
            let li = ((dc * inv_step) as usize).min(511);
            let sp = if dx == 0 && dy == 0 { 1.0 } else if dx == 0 || dy == 0 { 0.65 } else { 0.42 };
            let wt = sp * lut_ref[li];
            sr += nr as f32 * wt;
            sg += ng as f32 * wt;
            sb += nb as f32 * wt;
            sw += wt;
        }
    }
    let inv = 1.0 / sw.max(1e-6);
    let out = out_row + x * 3;
    band[out] = (sr * inv).clamp(0.0, 255.0) as u8;
    band[out + 1] = (sg * inv).clamp(0.0, 255.0) as u8;
    band[out + 2] = (sb * inv).clamp(0.0, 255.0) as u8;
}

/// Multi-core soft highlight bloom pass for glowing bulbs, metallic glints, and bright skies.
pub fn apply_bloom(rgb: &mut [u8], w: usize, h: usize, strength: f32) {
    let max_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let n_threads = ((w * h) / 40_000).clamp(1, max_threads).min(h).max(1);
    let rows_per_chunk = h.div_ceil(n_threads);
    let mut glow = vec![0.0f32; w * h * 3];
    let src_ref: &[u8] = rgb;
    thread::scope(|scope| {
        for (ci, band) in glow.chunks_mut(rows_per_chunk * w * 3).enumerate() {
            let y_start = ci * rows_per_chunk;
            scope.spawn(move || {
                let rc = band.len() / (w * 3);
                for ly in 0..rc {
                    let row = (y_start + ly) * w * 3;
                    let dst = ly * w * 3;
                    for x in 0..w {
                        let i = row + x * 3;
                        let r = src_ref[i] as f32;
                        let g = src_ref[i + 1] as f32;
                        let b = src_ref[i + 2] as f32;
                        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                        if luma > 215.0 {
                            let k = ((luma - 215.0) / 40.0).clamp(0.0, 1.0);
                            let o = dst + x * 3;
                            band[o] = r * k;
                            band[o + 1] = g * k;
                            band[o + 2] = b * k;
                        }
                    }
                }
            });
        }
    });
    // Separable 2-pass box blur radius 3 (multi-core)
    let mut tmp = vec![0.0f32; w * h * 3];
    let glow_ref: &[f32] = &glow;
    let inv7 = 1.0f32 / 7.0;
    thread::scope(|scope| {
        for (ci, band) in tmp.chunks_mut(rows_per_chunk * w * 3).enumerate() {
            let y_start = ci * rows_per_chunk;
            scope.spawn(move || {
                let rc = band.len() / (w * 3);
                for ly in 0..rc {
                    let y = y_start + ly;
                    let row = y * w;
                    for x in 0..w {
                        let (mut sr, mut sg, mut sb) = (0.0f32, 0.0f32, 0.0f32);
                        for dx in -3isize..=3 {
                            let nx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                            let idx = (row + nx) * 3;
                            sr += glow_ref[idx];
                            sg += glow_ref[idx + 1];
                            sb += glow_ref[idx + 2];
                        }
                        let out = (ly * w + x) * 3;
                        band[out] = sr * inv7;
                        band[out + 1] = sg * inv7;
                        band[out + 2] = sb * inv7;
                    }
                }
            });
        }
    });
    let tmp_ref: &[f32] = &tmp;
    thread::scope(|scope| {
        for (ci, band) in rgb.chunks_mut(rows_per_chunk * w * 3).enumerate() {
            let y_start = ci * rows_per_chunk;
            scope.spawn(move || {
                let rc = band.len() / (w * 3);
                for ly in 0..rc {
                    let y = y_start + ly;
                    for x in 0..w {
                        let (mut sr, mut sg, mut sb) = (0.0f32, 0.0f32, 0.0f32);
                        for dy in -3isize..=3 {
                            let ny = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                            let idx = (ny * w + x) * 3;
                            sr += tmp_ref[idx];
                            sg += tmp_ref[idx + 1];
                            sb += tmp_ref[idx + 2];
                        }
                        let out = (ly * w + x) * 3;
                        band[out] = (band[out] as f32 + sr * inv7 * strength).clamp(0.0, 255.0) as u8;
                        band[out + 1] = (band[out + 1] as f32 + sg * inv7 * strength).clamp(0.0, 255.0) as u8;
                        band[out + 2] = (band[out + 2] as f32 + sb * inv7 * strength).clamp(0.0, 255.0) as u8;
                    }
                }
            });
        }
    });
}

/// Pipe rendered frames directly into `ffmpeg` to produce an H.264 YUV420p `.mp4`,
/// optionally muxing an audio track (`.mp3`, `.wav`, `.m4a`).
pub fn write_mp4_ffmpeg(frames: &[FrameBuffer], fps: u32, path: &Path) -> io::Result<()> {
    write_mp4_ffmpeg_audio(frames, fps, path, None)
}

pub fn write_mp4_ffmpeg_audio(
    frames: &[FrameBuffer],
    fps: u32,
    path: &Path,
    audio_path: Option<&Path>,
) -> io::Result<()> {
    use std::process::{Command, Stdio};
    if frames.is_empty() {
        return Ok(());
    }
    let w = frames[0].width;
    let h = frames[0].height;
    let mut cmd = Command::new("ffmpeg");
    cmd.args([
        "-y", "-f", "rawvideo", "-pix_fmt", "rgb24",
        "-s", &format!("{}x{}", w, h),
        "-r", &fps.max(1).to_string(),
        "-i", "-",
    ]);
    if let Some(ap) = audio_path {
        cmd.arg("-i").arg(ap).args(["-c:a", "aac", "-b:a", "192k", "-shortest"]);
    }
    cmd.args(["-c:v", "libx264", "-pix_fmt", "yuv420p", "-movflags", "+faststart"])
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = cmd.spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        for fb in frames {
            stdin.write_all(&fb.rgb)?;
        }
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other("ffmpeg exited with non-zero status"));
    }
    Ok(())
}

/// Average multiple sub-frame renders for smooth temporal motion blur.
pub fn blend_frames(subframes: &[FrameBuffer]) -> FrameBuffer {
    if subframes.is_empty() {
        return FrameBuffer { width: 0, height: 0, rgb: Vec::new() };
    }
    if subframes.len() == 1 {
        return FrameBuffer {
            width: subframes[0].width,
            height: subframes[0].height,
            rgb: subframes[0].rgb.clone(),
        };
    }
    let n = subframes[0].rgb.len();
    let inv = 1.0 / subframes.len() as f32;
    let mut rgb = vec![0u8; n];
    for (i, slot) in rgb.iter_mut().enumerate().take(n) {
        let mut s = 0.0f32;
        for sf in subframes {
            s += sf.rgb[i] as f32;
        }
        *slot = (s * inv).clamp(0.0, 255.0) as u8;
    }
    FrameBuffer { width: subframes[0].width, height: subframes[0].height, rgb }
}

// --- Pure-Rust PNG Writer (zlib stored blocks, zero dependencies) ---

fn crc32(data: &[u8]) -> u32 {
    let mut c: u32 = 0xFFFFFFFF;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if (c & 1) != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn write_png_chunk(w: &mut impl Write, kind: &[u8; 4], data: &[u8]) -> io::Result<()> {
    w.write_all(&(data.len() as u32).to_be_bytes())?;
    w.write_all(kind)?;
    w.write_all(data)?;
    let mut crc_buf = Vec::with_capacity(4 + data.len());
    crc_buf.extend_from_slice(kind);
    crc_buf.extend_from_slice(data);
    w.write_all(&crc32(&crc_buf).to_be_bytes())
}

pub fn write_png(fb: &FrameBuffer, path: &Path) -> io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(b"\x89PNG\r\n\x1a\n")?;
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&fb.width.to_be_bytes());
    ihdr.extend_from_slice(&fb.height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(2); // RGB
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace
    write_png_chunk(&mut f, b"IHDR", &ihdr)?;

    let stride = fb.width as usize * 3;
    let mut raw = Vec::with_capacity(fb.height as usize * (1 + stride));
    for y in 0..fb.height as usize {
        raw.push(0); // filter = None
        raw.extend_from_slice(&fb.rgb[y * stride..(y + 1) * stride]);
    }

    // Wrap raw scanlines in valid zlib stored stream
    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.push(0x78);
    zlib.push(0x01);
    let mut pos = 0;
    while pos < raw.len() {
        let len = (raw.len() - pos).min(65535);
        let is_last = pos + len == raw.len();
        zlib.push(if is_last { 0x01 } else { 0x00 });
        let l16 = len as u16;
        zlib.extend_from_slice(&l16.to_le_bytes());
        zlib.extend_from_slice(&(!l16).to_le_bytes());
        zlib.extend_from_slice(&raw[pos..pos + len]);
        pos += len;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());
    write_png_chunk(&mut f, b"IDAT", &zlib)?;
    write_png_chunk(&mut f, b"IEND", &[])?;
    Ok(())
}

/// Write a sequence of frames to a lossless Y4M (YUV4MPEG2 4:4:4) video file for `ffmpeg`.
pub fn write_y4m(frames: &[FrameBuffer], fps: u32, path: &Path) -> io::Result<()> {
    if frames.is_empty() {
        return Ok(());
    }
    let w = frames[0].width;
    let h = frames[0].height;
    let mut f = File::create(path)?;
    writeln!(f, "YUV4MPEG2 W{} H{} F{}:1 Ip A1:1 C444", w, h, fps.max(1))?;
    let n = (w * h) as usize;
    let mut y_plane = vec![0u8; n];
    let mut u_plane = vec![0u8; n];
    let mut v_plane = vec![0u8; n];
    for fb in frames {
        f.write_all(b"FRAME\n")?;
        for i in 0..n {
            let r = fb.rgb[i * 3] as f64;
            let g = fb.rgb[i * 3 + 1] as f64;
            let b = fb.rgb[i * 3 + 2] as f64;
            y_plane[i] = (16.0 + 0.257 * r + 0.504 * g + 0.098 * b).clamp(0.0, 255.0) as u8;
            u_plane[i] = (128.0 - 0.148 * r - 0.291 * g + 0.439 * b).clamp(0.0, 255.0) as u8;
            v_plane[i] = (128.0 + 0.439 * r - 0.368 * g - 0.071 * b).clamp(0.0, 255.0) as u8;
        }
        f.write_all(&y_plane)?;
        f.write_all(&u_plane)?;
        f.write_all(&v_plane)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pocket3d_lang::{eval_script, EvalContext};

    #[test]
    fn renders_small_png_frame() {
        let scene = eval_script(
            "floor = plane(10) | mat(\"matte\")\nball = sphere(0.5) | on(floor) | mat(\"brass\")\n",
            &EvalContext::default(),
        )
        .unwrap();
        let fb = render_scene(&scene, 64, 36, 2);
        assert_eq!(fb.rgb.len(), 64 * 36 * 3);
        let tmp = std::env::temp_dir().join("pocket3d_test.png");
        write_png(&fb, &tmp).unwrap();
        let bytes = std::fs::read(&tmp).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let _ = std::fs::remove_file(&tmp);
    }
}
