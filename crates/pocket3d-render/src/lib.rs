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
    t: f64,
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
fn hit_aabb(b: &Aabb, r: &Ray, t_max: f64) -> bool {
    let mut tmin = 0.0005f64;
    let mut tmax = t_max;
    for (o, inv, mn, mx) in [
        (r.orig.x, r.inv_dir.x, b.min.x, b.max.x),
        (r.orig.y, r.inv_dir.y, b.min.y, b.max.y),
        (r.orig.z, r.inv_dir.z, b.min.z, b.max.z),
    ] {
        let t0 = (mn - o) * inv;
        let t1 = (mx - o) * inv;
        let (t0, t1) = if t0 <= t1 { (t0, t1) } else { (t1, t0) };
        tmin = tmin.max(t0);
        tmax = tmax.min(t1);
        if tmax < tmin {
            return false;
        }
    }
    true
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
        let mut stack = [0usize; 64];
        let mut sp = 1usize;
        stack[0] = 0;
        let mut closest_t = f64::INFINITY;
        let mut best_uv = (0.0f64, 0.0f64);
        let mut best_tri: Option<&Tri> = None;

        while sp > 0 {
            sp -= 1;
            let node = &self.nodes[stack[sp]];
            if !hit_aabb(&node.bbox, r, closest_t) {
                continue;
            }
            if node.count > 0 {
                for t in &self.tris[node.start..node.start + node.count] {
                    if let Some((d, u, v)) = hit_tri(t, r, closest_t) {
                        closest_t = d;
                        best_uv = (u, v);
                        best_tri = Some(t);
                    }
                }
            } else if sp + 2 <= stack.len() {
                stack[sp] = node.left;
                stack[sp + 1] = node.right;
                sp += 2;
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
                t: closest_t,
                pos,
                normal,
                front_face,
                mat_idx: t.mat_idx,
            }
        })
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
                    let s_ray = Ray::new(hit.pos.add(hit.normal.mul(0.001)), l_dir);
                    let occluded = match bvh.intersect(&s_ray) {
                        Some(sh) => sh.t < dist - 0.01,
                        None => false,
                    };
                    if !occluded {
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
            ray = Ray::new(hit.pos.add(hit.normal.mul(0.001)), next_dir);
        } else {
            let diff_dir = hit.normal.add(random_in_unit_sphere(rng).normalize()).normalize();
            throughput = throughput.mul_vec(albedo).mul(0.88);
            ray = Ray::new(hit.pos.add(hit.normal.mul(0.001)), diff_dir);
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
fn to_srgb_u8(linear: f64) -> u8 {
    let mapped = aces_tonemap(linear.max(0.0));
    let srgb = if mapped <= 0.0031308 {
        12.92 * mapped
    } else {
        1.055 * mapped.powf(1.0 / 2.4) - 0.055
    };
    (srgb.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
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

    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(height as usize).max(1);
    let rows_per_chunk = (height as usize + n_threads - 1) / n_threads;
    let mut rgb = vec![0u8; (width * height * 3) as usize];
    let inv_spp = 1.0 / samples.max(1) as f64;

    thread::scope(|scope| {
        for (chunk_idx, band) in rgb.chunks_mut(rows_per_chunk * width as usize * 3).enumerate() {
            let y_start = chunk_idx * rows_per_chunk;
            let bvh_ref = &bvh;
            let mats_ref = &mats;
            let lights_ref = &scene.lights;
            let sky_ref = &scene.sky;
            scope.spawn(move || {
                let row_count = band.len() / (width as usize * 3);
                for local_y in 0..row_count {
                    let y = y_start + local_y;
                    let mut rng = Rng(((y as u64).wrapping_mul(0x9E3779B97F4A7C15)) ^ 0xD1B54A32D192ED03);
                    for x in 0..width as usize {
                        let mut sum = Vec3::ZERO;
                        for _s in 0..samples.max(1) {
                            let u = ((x as f64 + rng.next_f64()) / width as f64) * 2.0 - 1.0;
                            let v = 1.0 - ((y as f64 + rng.next_f64()) / height as f64) * 2.0;
                            let dir = forward.add(right.mul(u * half_w)).add(up.mul(v * half_h));
                            let ray = Ray::new(cam.pos, dir);
                            sum = sum.add(trace(ray, bvh_ref, mats_ref, lights_ref, sky_ref, &mut rng, 4));
                        }
                        let off = (local_y * width as usize + x) * 3;
                        band[off] = to_srgb_u8(sum.x * inv_spp);
                        band[off + 1] = to_srgb_u8(sum.y * inv_spp);
                        band[off + 2] = to_srgb_u8(sum.z * inv_spp);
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

/// Two-pass A-Trous edge-preserving wavelet denoiser (step 1 then step 2).
/// Removes both fine grain and broader Monte Carlo blotches without blurring edges.
pub fn atrous_denoise(rgb: &mut [u8], w: usize, h: usize) {
    let mut tmp = vec![0u8; rgb.len()];
    for &(step, sigma_c) in &[(1usize, 22.0f32), (2usize, 16.0f32)] {
        let inv_sc2 = 1.0 / (2.0 * sigma_c * sigma_c);
        for y in 0..h {
            for x in 0..w {
                let ci = (y * w + x) * 3;
                let (cr, cg, cb) = (rgb[ci] as f32, rgb[ci + 1] as f32, rgb[ci + 2] as f32);
                let (mut sr, mut sg, mut sb, mut sw) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                for dy in -1isize..=1 {
                    let ny = (y as isize + dy * step as isize).clamp(0, h as isize - 1) as usize;
                    for dx in -1isize..=1 {
                        let nx = (x as isize + dx * step as isize).clamp(0, w as isize - 1) as usize;
                        let ni = (ny * w + nx) * 3;
                        let (nr, ng, nb) = (rgb[ni] as f32, rgb[ni + 1] as f32, rgb[ni + 2] as f32);
                        let dc = (nr - cr) * (nr - cr) + (ng - cg) * (ng - cg) + (nb - cb) * (nb - cb);
                        let sp = if dx == 0 && dy == 0 { 1.0 } else if dx == 0 || dy == 0 { 0.65 } else { 0.42 };
                        let wt = sp * (-dc * inv_sc2).exp();
                        sr += nr * wt;
                        sg += ng * wt;
                        sb += nb * wt;
                        sw += wt;
                    }
                }
                let inv = 1.0 / sw.max(1e-6);
                tmp[ci] = (sr * inv).clamp(0.0, 255.0) as u8;
                tmp[ci + 1] = (sg * inv).clamp(0.0, 255.0) as u8;
                tmp[ci + 2] = (sb * inv).clamp(0.0, 255.0) as u8;
            }
        }
        rgb.copy_from_slice(&tmp);
    }
}

/// Soft highlight bloom pass for glowing bulbs, metallic glints, and bright skies.
pub fn apply_bloom(rgb: &mut [u8], w: usize, h: usize, strength: f32) {
    let n = w * h;
    let mut glow = vec![0.0f32; n * 3];
    for i in 0..n {
        let r = rgb[i * 3] as f32;
        let g = rgb[i * 3 + 1] as f32;
        let b = rgb[i * 3 + 2] as f32;
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        if luma > 215.0 {
            let k = ((luma - 215.0) / 40.0).clamp(0.0, 1.0);
            glow[i * 3] = r * k;
            glow[i * 3 + 1] = g * k;
            glow[i * 3 + 2] = b * k;
        }
    }
    // Separable 2-pass box blur radius 3 for fast soft halo
    let mut tmp = vec![0.0f32; n * 3];
    for y in 0..h {
        for x in 0..w {
            let (mut sr, mut sg, mut sb) = (0.0f32, 0.0f32, 0.0f32);
            for dx in -3isize..=3 {
                let nx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                let idx = (y * w + nx) * 3;
                sr += glow[idx]; sg += glow[idx + 1]; sb += glow[idx + 2];
            }
            let out = (y * w + x) * 3;
            tmp[out] = sr / 7.0; tmp[out + 1] = sg / 7.0; tmp[out + 2] = sb / 7.0;
        }
    }
    for y in 0..h {
        for x in 0..w {
            let (mut sr, mut sg, mut sb) = (0.0f32, 0.0f32, 0.0f32);
            for dy in -3isize..=3 {
                let ny = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                let idx = (ny * w + x) * 3;
                sr += tmp[idx]; sg += tmp[idx + 1]; sb += tmp[idx + 2];
            }
            let out = (y * w + x) * 3;
            rgb[out] = (rgb[out] as f32 + (sr / 7.0) * strength).clamp(0.0, 255.0) as u8;
            rgb[out + 1] = (rgb[out + 1] as f32 + (sg / 7.0) * strength).clamp(0.0, 255.0) as u8;
            rgb[out + 2] = (rgb[out + 2] as f32 + (sb / 7.0) * strength).clamp(0.0, 255.0) as u8;
        }
    }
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
        return Err(io::Error::new(io::ErrorKind::Other, "ffmpeg exited with non-zero status"));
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
    for i in 0..n {
        let mut s = 0.0f32;
        for sf in subframes {
            s += sf.rgb[i] as f32;
        }
        rgb[i] = (s * inv).clamp(0.0, 255.0) as u8;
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
