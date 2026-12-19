//! Triangle mesh, watertight primitives, modeling transforms, and PBR materials.

use std::f64::consts::PI;

use crate::math::{Aabb, Mat4, Vec3};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shader {
    #[default]
    Solid,
    Wood,
    Marble,
    Checker,
    Brushed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub name: String,
    pub color: Vec3,
    pub metallic: f64,
    pub roughness: f64,
    pub emission: Vec3,
    pub transmission: f64,
    pub ior: f64,
    pub shader: Shader,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            color: Vec3::new(0.78, 0.78, 0.80),
            metallic: 0.0,
            roughness: 0.45,
            emission: Vec3::ZERO,
            transmission: 0.0,
            ior: 1.5,
            shader: Shader::Solid,
        }
    }
}

impl Material {
    pub fn preset(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "brass" | "gold" => Self {
                name: name.to_string(),
                color: Vec3::new(0.88, 0.68, 0.28),
                metallic: 0.95,
                roughness: 0.22,
                ..Default::default()
            },
            "steel" | "chrome" => Self {
                name: name.to_string(),
                color: Vec3::new(0.74, 0.76, 0.80),
                metallic: 0.96,
                roughness: 0.26,
                ..Default::default()
            },
            "copper" => Self {
                name: name.to_string(),
                color: Vec3::new(0.92, 0.52, 0.38),
                metallic: 0.95,
                roughness: 0.24,
                ..Default::default()
            },
            "ceramic" | "porcelain" => Self {
                name: name.to_string(),
                color: Vec3::new(0.93, 0.92, 0.89),
                metallic: 0.0,
                roughness: 0.16,
                ..Default::default()
            },
            "wood" | "walnut" => Self {
                name: name.to_string(),
                color: Vec3::new(0.42, 0.25, 0.14),
                metallic: 0.0,
                roughness: 0.56,
                shader: Shader::Wood,
                ..Default::default()
            },
            "marble" => Self {
                name: name.to_string(),
                color: Vec3::new(0.92, 0.90, 0.87),
                metallic: 0.0,
                roughness: 0.18,
                shader: Shader::Marble,
                ..Default::default()
            },
            "checker" | "tile" => Self {
                name: name.to_string(),
                color: Vec3::new(0.85, 0.83, 0.80),
                metallic: 0.0,
                roughness: 0.35,
                shader: Shader::Checker,
                ..Default::default()
            },
            "brushed_steel" => Self {
                name: name.to_string(),
                color: Vec3::new(0.74, 0.76, 0.80),
                metallic: 0.96,
                roughness: 0.24,
                shader: Shader::Brushed,
                ..Default::default()
            },
            "glass" => Self {
                name: name.to_string(),
                color: Vec3::new(0.94, 0.97, 1.0),
                metallic: 0.0,
                roughness: 0.04,
                transmission: 0.92,
                ior: 1.5,
                ..Default::default()
            },
            "matte" | "clay" => Self {
                name: name.to_string(),
                color: Vec3::new(0.72, 0.70, 0.67),
                metallic: 0.0,
                roughness: 0.85,
                ..Default::default()
            },
            "light" | "glow" | "emissive" => Self {
                name: name.to_string(),
                color: Vec3::new(1.0, 0.94, 0.82),
                metallic: 0.0,
                roughness: 0.3,
                emission: Vec3::new(6.0, 5.2, 3.8),
                ..Default::default()
            },
            _ => Self {
                name: name.to_string(),
                ..Default::default()
            },
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[usize; 3]>,
}

#[derive(Debug, Clone)]
pub struct Part {
    pub name: String,
    pub mesh: Mesh,
    pub material: Material,
    pub smooth: bool,
    /// Crease angle in degrees (default 180 = full smooth when `smooth == true`;
    /// e.g. 45 keeps beveled/CSG corners crisp while rounding curved faces).
    pub crease_deg: f64,
}

impl Part {
    pub fn new(name: impl Into<String>, mesh: Mesh) -> Self {
        Self {
            name: name.into(),
            mesh,
            material: Material::default(),
            smooth: false,
            crease_deg: 180.0,
        }
    }
}

impl Mesh {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bbox(&self) -> Aabb {
        let mut b = Aabb::empty();
        for &v in &self.vertices {
            b.include(v);
        }
        b
    }

    pub fn transform(&mut self, mat: &Mat4) {
        for v in &mut self.vertices {
            *v = mat.transform_point(*v);
        }
    }

    pub fn translate(&mut self, d: Vec3) {
        for v in &mut self.vertices {
            *v = v.add(d);
        }
    }

    pub fn rotate_euler_deg(&mut self, rx: f64, ry: f64, rz: f64, origin: Vec3) {
        let m = Mat4::translate(origin)
            .mul(&Mat4::rotate_z(rz))
            .mul(&Mat4::rotate_y(ry))
            .mul(&Mat4::rotate_x(rx))
            .mul(&Mat4::translate(origin.mul(-1.0)));
        self.transform(&m);
    }

    pub fn scale(&mut self, s: Vec3, origin: Vec3) {
        let m = Mat4::translate(origin)
            .mul(&Mat4::scale(s))
            .mul(&Mat4::translate(origin.mul(-1.0)));
        self.transform(&m);
        if s.x * s.y * s.z < 0.0 {
            self.flip_winding();
        }
    }

    pub fn flip_winding(&mut self) {
        for f in &mut self.faces {
            f.swap(1, 2);
        }
    }

    pub fn mirror(&mut self, axis: char) {
        let mut copy = self.clone();
        match axis.to_ascii_lowercase() {
            'x' => copy.scale(Vec3::new(-1.0, 1.0, 1.0), Vec3::ZERO),
            'y' => copy.scale(Vec3::new(1.0, -1.0, 1.0), Vec3::ZERO),
            'z' => copy.scale(Vec3::new(1.0, 1.0, -1.0), Vec3::ZERO),
            _ => return,
        }
        self.append(&copy);
    }

    pub fn append(&mut self, other: &Mesh) {
        let base = self.vertices.len();
        self.vertices.extend_from_slice(&other.vertices);
        for f in &other.faces {
            self.faces.push([f[0] + base, f[1] + base, f[2] + base]);
        }
    }

    pub fn joined(a: &Mesh, b: &Mesh) -> Mesh {
        let mut m = a.clone();
        m.append(b);
        m
    }

    /// Ground this mesh so its minimum Z rests on `target_z`.
    pub fn ground_to(&mut self, target_z: f64) {
        let b = self.bbox();
        if !b.is_empty() {
            self.translate(Vec3::new(0.0, 0.0, target_z - b.min.z));
        }
    }

    /// Place this mesh directly on top of `other`.
    pub fn place_on(&mut self, other: &Mesh) {
        let ob = other.bbox();
        if !ob.is_empty() {
            self.ground_to(ob.max.z);
        }
    }

    /// Create a closed box centered in X/Y with bottom at `z = 0`.
    pub fn cuboid(w: f64, d: f64, h: f64) -> Self {
        let (hx, hy) = (w * 0.5, d * 0.5);
        let vertices = vec![
            Vec3::new(-hx, -hy, 0.0),
            Vec3::new(hx, -hy, 0.0),
            Vec3::new(hx, hy, 0.0),
            Vec3::new(-hx, hy, 0.0),
            Vec3::new(-hx, -hy, h),
            Vec3::new(hx, -hy, h),
            Vec3::new(hx, hy, h),
            Vec3::new(-hx, hy, h),
        ];
        // Outward CCW winding
        let faces = vec![
            [0, 2, 1], [0, 3, 2], // bottom
            [4, 5, 6], [4, 6, 7], // top
            [0, 1, 5], [0, 5, 4], // -y
            [1, 2, 6], [1, 6, 5], // +x
            [2, 3, 7], [2, 7, 6], // +y
            [3, 0, 4], [3, 4, 7], // -x
        ];
        Self { vertices, faces }
    }

    /// Create a large horizontal floor plane centered at origin with Z=0.
    pub fn plane(size: f64) -> Self {
        let h = size * 0.5;
        Self {
            vertices: vec![
                Vec3::new(-h, -h, 0.0),
                Vec3::new(h, -h, 0.0),
                Vec3::new(h, h, 0.0),
                Vec3::new(-h, h, 0.0),
            ],
            faces: vec![[0, 1, 2], [0, 2, 3]],
        }
    }

    /// Closed UV sphere centered at origin.
    pub fn sphere(r: f64, segs: usize) -> Self {
        let segs = segs.max(8);
        let rings = (segs / 2).max(6);
        let mut vertices = Vec::new();
        let mut faces = Vec::new();

        vertices.push(Vec3::new(0.0, 0.0, -r)); // south pole: 0
        for ring in 1..rings {
            let phi = -PI * 0.5 + PI * (ring as f64 / rings as f64);
            let z = r * phi.sin();
            let rr = r * phi.cos();
            for s in 0..segs {
                let th = 2.0 * PI * (s as f64 / segs as f64);
                vertices.push(Vec3::new(rr * th.cos(), rr * th.sin(), z));
            }
        }
        let north = vertices.len();
        vertices.push(Vec3::new(0.0, 0.0, r));

        // South cap
        for s in 0..segs {
            let next = (s + 1) % segs;
            faces.push([0, 1 + next, 1 + s]);
        }
        // Middle bands
        for ring in 0..(rings - 2) {
            let row0 = 1 + ring * segs;
            let row1 = row0 + segs;
            for s in 0..segs {
                let next = (s + 1) % segs;
                faces.push([row0 + s, row0 + next, row1 + next]);
                faces.push([row0 + s, row1 + next, row1 + s]);
            }
        }
        // North cap
        let last_row = 1 + (rings - 2) * segs;
        for s in 0..segs {
            let next = (s + 1) % segs;
            faces.push([last_row + s, last_row + next, north]);
        }

        Self { vertices, faces }
    }

    /// Closed cylinder (or frustum when `r_top != r_bot`) with bottom at `z = 0`.
    pub fn cylinder(r_bot: f64, r_top: f64, h: f64, segs: usize) -> Self {
        let segs = segs.max(6);
        let mut vertices = Vec::new();
        let mut faces = Vec::new();

        if r_top <= 1e-9 {
            // Pure cone
            let bot_center = 0;
            vertices.push(Vec3::new(0.0, 0.0, 0.0));
            for s in 0..segs {
                let th = 2.0 * PI * (s as f64 / segs as f64);
                vertices.push(Vec3::new(r_bot * th.cos(), r_bot * th.sin(), 0.0));
            }
            let apex = vertices.len();
            vertices.push(Vec3::new(0.0, 0.0, h));
            for s in 0..segs {
                let next = (s + 1) % segs;
                faces.push([bot_center, 1 + next, 1 + s]);
                faces.push([1 + s, 1 + next, apex]);
            }
            return Self { vertices, faces };
        }

        let bot_center = 0;
        let top_center = 1;
        vertices.push(Vec3::new(0.0, 0.0, 0.0));
        vertices.push(Vec3::new(0.0, 0.0, h));
        for s in 0..segs {
            let th = 2.0 * PI * (s as f64 / segs as f64);
            vertices.push(Vec3::new(r_bot * th.cos(), r_bot * th.sin(), 0.0));
        }
        for s in 0..segs {
            let th = 2.0 * PI * (s as f64 / segs as f64);
            vertices.push(Vec3::new(r_top * th.cos(), r_top * th.sin(), h));
        }
        let b0 = 2;
        let t0 = 2 + segs;
        for s in 0..segs {
            let next = (s + 1) % segs;
            faces.push([bot_center, b0 + next, b0 + s]);
            faces.push([top_center, t0 + s, t0 + next]);
            faces.push([b0 + s, b0 + next, t0 + next]);
            faces.push([b0 + s, t0 + next, t0 + s]);
        }
        Self { vertices, faces }
    }

    /// Closed watertight hollow cylinder / mug cup (outer wall + inner cavity + rim + base).
    pub fn hollow_cylinder(r_outer: f64, wall: f64, h: f64, segs: usize) -> Self {
        let segs = segs.max(8);
        let r_inner = (r_outer - wall).max(0.01);
        let z_floor = wall.min(h * 0.5);
        let mut vertices = Vec::new();
        let mut faces = Vec::new();

        let ob = 0; // outer bottom ring
        for s in 0..segs {
            let th = 2.0 * PI * (s as f64 / segs as f64);
            vertices.push(Vec3::new(r_outer * th.cos(), r_outer * th.sin(), 0.0));
        }
        let ot = segs; // outer top ring
        for s in 0..segs {
            let th = 2.0 * PI * (s as f64 / segs as f64);
            vertices.push(Vec3::new(r_outer * th.cos(), r_outer * th.sin(), h));
        }
        let it = 2 * segs; // inner top ring
        for s in 0..segs {
            let th = 2.0 * PI * (s as f64 / segs as f64);
            vertices.push(Vec3::new(r_inner * th.cos(), r_inner * th.sin(), h));
        }
        let ib = 3 * segs; // inner bottom ring
        for s in 0..segs {
            let th = 2.0 * PI * (s as f64 / segs as f64);
            vertices.push(Vec3::new(r_inner * th.cos(), r_inner * th.sin(), z_floor));
        }
        let c_ob = vertices.len();
        vertices.push(Vec3::new(0.0, 0.0, 0.0));
        let c_ib = vertices.len();
        vertices.push(Vec3::new(0.0, 0.0, z_floor));

        for s in 0..segs {
            let n = (s + 1) % segs;
            // outer wall
            faces.push([ob + s, ob + n, ot + n]);
            faces.push([ob + s, ot + n, ot + s]);
            // top rim
            faces.push([ot + s, ot + n, it + n]);
            faces.push([ot + s, it + n, it + s]);
            // inner wall (facing inward)
            faces.push([it + s, it + n, ib + n]);
            faces.push([it + s, ib + n, ib + s]);
            // outer bottom (facing -Z)
            faces.push([c_ob, ob + n, ob + s]);
            // inner floor (facing +Z)
            faces.push([c_ib, ib + s, ib + n]);
        }
        Self { vertices, faces }
    }

    /// Closed torus (major radius `major`, minor tube radius `minor`) centered at origin.
    pub fn torus(major: f64, minor: f64, major_segs: usize, minor_segs: usize) -> Self {
        let u_n = major_segs.max(8);
        let v_n = minor_segs.max(6);
        let mut vertices = Vec::with_capacity(u_n * v_n);
        let mut faces = Vec::with_capacity(u_n * v_n * 2);

        for u in 0..u_n {
            let th = 2.0 * PI * (u as f64 / u_n as f64);
            let (st, ct) = th.sin_cos();
            for v in 0..v_n {
                let ph = 2.0 * PI * (v as f64 / v_n as f64);
                let (sp, cp) = ph.sin_cos();
                let r = major + minor * cp;
                vertices.push(Vec3::new(r * ct, r * st, minor * sp));
            }
        }
        for u in 0..u_n {
            let un = (u + 1) % u_n;
            for v in 0..v_n {
                let vn = (v + 1) % v_n;
                let a = u * v_n + v;
                let b = un * v_n + v;
                let c = un * v_n + vn;
                let d = u * v_n + vn;
                faces.push([a, b, c]);
                faces.push([a, c, d]);
            }
        }
        Self { vertices, faces }
    }

    /// Compute flat triangle normal (unnormalized cross product length = 2 * area).
    #[inline]
    pub fn tri_cross(&self, f: [usize; 3]) -> Vec3 {
        let a = self.vertices[f[0]];
        let b = self.vertices[f[1]];
        let c = self.vertices[f[2]];
        b.sub(a).cross(c.sub(a))
    }

    /// Compute smooth area-weighted vertex normals for organic/curved surfaces.
    pub fn smooth_vertex_normals(&self) -> Vec<Vec3> {
        let mut norms = vec![Vec3::ZERO; self.vertices.len()];
        for &f in &self.faces {
            let c = self.tri_cross(f);
            norms[f[0]] = norms[f[0]].add(c);
            norms[f[1]] = norms[f[1]].add(c);
            norms[f[2]] = norms[f[2]].add(c);
        }
        for n in &mut norms {
            let nn = n.normalize();
            *n = if nn.len_sq() > 1e-8 { nn } else { Vec3::Z };
        }
        norms
    }

    /// Compute per-face-corner normals respecting a sharp crease angle in degrees.
    /// Edges sharper than `crease_deg` stay crisp; gentler curves blend smoothly.
    pub fn compute_crease_normals(&self, crease_deg: f64) -> Vec<[Vec3; 3]> {
        let cos_thresh = crease_deg.clamp(0.0, 180.0).to_radians().cos();
        let face_cross: Vec<Vec3> = self.faces.iter().map(|&f| self.tri_cross(f)).collect();
        let face_unit: Vec<Vec3> = face_cross.iter().map(|c| c.normalize()).collect();

        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); self.vertices.len()];
        for (fi, f) in self.faces.iter().enumerate() {
            for &vi in f {
                adj[vi].push(fi);
            }
        }

        let mut out = Vec::with_capacity(self.faces.len());
        for (fi, f) in self.faces.iter().enumerate() {
            let fn_u = face_unit[fi];
            let mut corner_n = [fn_u; 3];
            for (ci, &vi) in f.iter().enumerate() {
                let mut sum = Vec3::ZERO;
                for &afi in &adj[vi] {
                    if fn_u.dot(face_unit[afi]) >= cos_thresh - 1e-6 {
                        sum = sum.add(face_cross[afi]);
                    }
                }
                let nn = sum.normalize();
                if nn.len_sq() > 1e-8 {
                    corner_n[ci] = nn;
                }
            }
            out.push(corner_n);
        }
        out
    }

    /// Revolve a 2D `(radius, z)` profile around the Z axis into a closed solid.
    pub fn lathe(profile: &[(f64, f64)], segs: usize) -> Self {
        let segs = segs.max(8);
        if profile.len() < 2 {
            return Self::new();
        }
        let mut vertices = Vec::new();
        let mut faces = Vec::new();
        let rings = profile.len();
        for &(r, z) in profile {
            let rr = r.max(0.0005);
            for s in 0..segs {
                let th = 2.0 * PI * (s as f64 / segs as f64);
                vertices.push(Vec3::new(rr * th.cos(), rr * th.sin(), z));
            }
        }
        let c_bot = vertices.len();
        vertices.push(Vec3::new(0.0, 0.0, profile[0].1));
        let c_top = vertices.len();
        vertices.push(Vec3::new(0.0, 0.0, profile[rings - 1].1));
        for r in 0..(rings - 1) {
            let r0 = r * segs;
            let r1 = (r + 1) * segs;
            for s in 0..segs {
                let n = (s + 1) % segs;
                faces.push([r0 + s, r0 + n, r1 + n]);
                faces.push([r0 + s, r1 + n, r1 + s]);
            }
        }
        let last = (rings - 1) * segs;
        for s in 0..segs {
            let n = (s + 1) % segs;
            faces.push([c_bot, n, s]);
            faces.push([c_top, last + s, last + n]);
        }
        Self { vertices, faces }
    }

    /// Chamfered/beveled box solid (closed, watertight, bottom at `z = 0`).
    pub fn bevel_box(w: f64, d: f64, h: f64, r: f64) -> Self {
        let b = r.min(w * 0.4).min(d * 0.4).min(h * 0.4).max(0.0);
        if b <= 1e-6 {
            return Self::cuboid(w, d, h);
        }
        // Build an 8-corner chamfered octagonal profile extruded across 3 Z slices.
        let (hx, hy) = (w * 0.5, d * 0.5);
        let ring = |ox: f64, oy: f64, cb: f64| -> Vec<(f64, f64)> {
            vec![
                (-ox + cb, -oy), (ox - cb, -oy),
                (ox, -oy + cb), (ox, oy - cb),
                (ox - cb, oy), (-ox + cb, oy),
                (-ox, oy - cb), (-ox, -oy + cb),
            ]
        };
        let slices = [
            (0.0, ring(hx - b, hy - b, b * 0.5)),
            (b, ring(hx, hy, b)),
            (h - b, ring(hx, hy, b)),
            (h, ring(hx - b, hy - b, b * 0.5)),
        ];
        let segs = 8usize;
        let mut vertices = Vec::new();
        let mut faces = Vec::new();
        for (z, pts) in &slices {
            for &(x, y) in pts {
                vertices.push(Vec3::new(x, y, *z));
            }
        }
        let c_bot = vertices.len();
        vertices.push(Vec3::new(0.0, 0.0, 0.0));
        let c_top = vertices.len();
        vertices.push(Vec3::new(0.0, 0.0, h));
        for si in 0..(slices.len() - 1) {
            let r0 = si * segs;
            let r1 = (si + 1) * segs;
            for s in 0..segs {
                let n = (s + 1) % segs;
                faces.push([r0 + s, r0 + n, r1 + n]);
                faces.push([r0 + s, r1 + n, r1 + s]);
            }
        }
        let last = (slices.len() - 1) * segs;
        for s in 0..segs {
            let n = (s + 1) % segs;
            faces.push([c_bot, n, s]);
            faces.push([c_top, last + s, last + n]);
        }
        Self { vertices, faces }
    }

    /// Extrude a convex/star-shaped 2D polygon along +Z by `height`.
    pub fn extrude(pts: &[(f64, f64)], height: f64) -> Self {
        let n = pts.len();
        if n < 3 {
            return Self::new();
        }
        let mut vertices = Vec::with_capacity(n * 2 + 2);
        let mut cx = 0.0;
        let mut cy = 0.0;
        for &(x, y) in pts {
            cx += x;
            cy += y;
            vertices.push(Vec3::new(x, y, 0.0));
        }
        cx /= n as f64;
        cy /= n as f64;
        for &(x, y) in pts {
            vertices.push(Vec3::new(x, y, height));
        }
        let c_bot = vertices.len();
        vertices.push(Vec3::new(cx, cy, 0.0));
        let c_top = vertices.len();
        vertices.push(Vec3::new(cx, cy, height));
        let mut faces = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            faces.push([i, j, n + j]);
            faces.push([i, n + j, n + i]);
            faces.push([c_bot, j, i]);
            faces.push([c_top, n + i, n + j]);
        }
        Self { vertices, faces }
    }

    /// Solidify/shell a closed mesh by adding an inset inner cavity wall.
    pub fn shell(&self, thickness: f64) -> Self {
        let b = self.bbox();
        if b.is_empty() || thickness <= 1e-6 {
            return self.clone();
        }
        let center = b.center();
        let size = b.size();
        let sx = ((size.x - 2.0 * thickness) / size.x.max(1e-6)).max(0.1);
        let sy = ((size.y - 2.0 * thickness) / size.y.max(1e-6)).max(0.1);
        let sz = ((size.z - 2.0 * thickness) / size.z.max(1e-6)).max(0.1);
        let mut inner = self.clone();
        inner.scale(Vec3::new(sx, sy, sz), center);
        inner.flip_winding();
        let mut out = self.clone();
        out.append(&inner);
        out
    }
}
