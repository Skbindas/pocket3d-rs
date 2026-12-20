//! Pure-Rust BSP-tree CSG Boolean engine (`union`, `subtract`, `intersect`).
//!
//! Zero external dependencies, right-handed Z-up. Handles arbitrary closed
//! convex and concave triangle meshes (boxes, cylinders, spheres, lathes, etc.).

use crate::math::Vec3;
use crate::mesh::Mesh;

const EPS: f64 = 1e-5;

#[derive(Clone, Debug)]
struct Plane {
    normal: Vec3,
    w: f64,
}

impl Plane {
    fn from_points(a: Vec3, b: Vec3, c: Vec3) -> Option<Self> {
        let n = b.sub(a).cross(c.sub(a));
        let len = n.len();
        if len < 1e-10 {
            return None;
        }
        let normal = n.mul(1.0 / len);
        Some(Self { normal, w: normal.dot(a) })
    }

    fn flip(&mut self) {
        self.normal = self.normal.mul(-1.0);
        self.w = -self.w;
    }

    fn split_polygon_owned(
        &self,
        poly: Polygon,
        coplanar: Option<&mut Vec<Polygon>>,
        front: &mut Vec<Polygon>,
        back: &mut Vec<Polygon>,
    ) {
        const COPLANAR: u8 = 0;
        const FRONT: u8 = 1;
        const BACK: u8 = 2;
        const SPANNING: u8 = 3;

        let n = poly.verts.len();
        let mut stack_types = [0u8; 16];
        let mut heap_types: Vec<u8>;
        let types: &mut [u8] = if n <= 16 {
            &mut stack_types[..n]
        } else {
            heap_types = vec![0u8; n];
            &mut heap_types[..]
        };

        let mut poly_type = 0u8;
        for (i, &v) in poly.verts.iter().enumerate() {
            let t = self.normal.dot(v) - self.w;
            let vt = if t < -EPS {
                BACK
            } else if t > EPS {
                FRONT
            } else {
                COPLANAR
            };
            poly_type |= vt;
            types[i] = vt;
        }

        match poly_type {
            COPLANAR => {
                if let Some(co) = coplanar {
                    co.push(poly);
                } else if self.normal.dot(poly.plane.normal) > 0.0 {
                    front.push(poly);
                } else {
                    back.push(poly);
                }
            }
            FRONT => front.push(poly),
            BACK => back.push(poly),
            SPANNING => {
                let mut f = Vec::with_capacity(n + 1);
                let mut b = Vec::with_capacity(n + 1);
                for i in 0..n {
                    let j = if i + 1 == n { 0 } else { i + 1 };
                    let ti = types[i];
                    let tj = types[j];
                    let vi = poly.verts[i];
                    let vj = poly.verts[j];
                    if ti != BACK {
                        f.push(vi);
                    }
                    if ti != FRONT {
                        b.push(vi);
                    }
                    if (ti | tj) == SPANNING {
                        let denom = self.normal.dot(vj.sub(vi));
                        if denom.abs() > 1e-12 {
                            let t = ((self.w - self.normal.dot(vi)) / denom).clamp(0.0, 1.0);
                            let mid = vi.add(vj.sub(vi).mul(t));
                            f.push(mid);
                            b.push(mid);
                        }
                    }
                }
                if f.len() >= 3 {
                    if let Some(p) = Polygon::new(f) {
                        front.push(p);
                    }
                }
                if b.len() >= 3 {
                    if let Some(p) = Polygon::new(b) {
                        back.push(p);
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone, Debug)]
struct Polygon {
    verts: Vec<Vec3>,
    plane: Plane,
}

impl Polygon {
    fn new(verts: Vec<Vec3>) -> Option<Self> {
        if verts.len() < 3 {
            return None;
        }
        // Pick first non-degenerate triple for stable plane normal
        for i in 1..(verts.len() - 1) {
            if let Some(plane) = Plane::from_points(verts[0], verts[i], verts[i + 1]) {
                return Some(Self { verts, plane });
            }
        }
        None
    }

    fn flip(&mut self) {
        self.verts.reverse();
        self.plane.flip();
    }
}

struct BspNode {
    plane: Option<Plane>,
    front: Option<Box<BspNode>>,
    back: Option<Box<BspNode>>,
    polygons: Vec<Polygon>,
}

impl BspNode {
    fn new() -> Self {
        Self {
            plane: None,
            front: None,
            back: None,
            polygons: Vec::new(),
        }
    }

    fn from_polygons(polygons: Vec<Polygon>) -> Self {
        let mut node = Self::new();
        node.build(polygons);
        node
    }

    fn invert(&mut self) {
        for p in &mut self.polygons {
            p.flip();
        }
        if let Some(ref mut pl) = self.plane {
            pl.flip();
        }
        if let Some(ref mut f) = self.front {
            f.invert();
        }
        if let Some(ref mut b) = self.back {
            b.invert();
        }
        std::mem::swap(&mut self.front, &mut self.back);
    }

    fn clip_polygons(&self, polygons: Vec<Polygon>) -> Vec<Polygon> {
        let Some(ref plane) = self.plane else {
            return polygons;
        };
        let mut front = Vec::new();
        let mut back = Vec::new();
        for p in polygons {
            plane.split_polygon_owned(p, None, &mut front, &mut back);
        }
        if let Some(ref f) = self.front {
            front = f.clip_polygons(front);
        }
        if let Some(ref b) = self.back {
            back = b.clip_polygons(back);
        } else {
            back.clear();
        }
        front.extend(back);
        front
    }

    fn clip_to(&mut self, other: &BspNode) {
        self.polygons = other.clip_polygons(std::mem::take(&mut self.polygons));
        if let Some(ref mut f) = self.front {
            f.clip_to(other);
        }
        if let Some(ref mut b) = self.back {
            b.clip_to(other);
        }
    }

    fn into_all_polygons(self, out: &mut Vec<Polygon>) {
        out.extend(self.polygons);
        if let Some(f) = self.front {
            f.into_all_polygons(out);
        }
        if let Some(b) = self.back {
            b.into_all_polygons(out);
        }
    }

    fn build(&mut self, polygons: Vec<Polygon>) {
        if polygons.is_empty() {
            return;
        }
        // Choose a split plane near the middle of the slice for balanced trees.
        if self.plane.is_none() {
            let pick = polygons.len() / 2;
            self.plane = Some(polygons[pick].plane.clone());
        }
        let plane = self.plane.clone().unwrap();
        let mut front = Vec::new();
        let mut back = Vec::new();
        for p in polygons {
            plane.split_polygon_owned(p, Some(&mut self.polygons), &mut front, &mut back);
        }
        if !front.is_empty() {
            if self.front.is_none() {
                self.front = Some(Box::new(BspNode::new()));
            }
            self.front.as_mut().unwrap().build(front);
        }
        if !back.is_empty() {
            if self.back.is_none() {
                self.back = Some(Box::new(BspNode::new()));
            }
            self.back.as_mut().unwrap().build(back);
        }
    }
}

fn mesh_to_polygons(m: &Mesh) -> Vec<Polygon> {
    let mut polys = Vec::with_capacity(m.faces.len());
    for &f in &m.faces {
        if let Some(p) = Polygon::new(vec![m.vertices[f[0]], m.vertices[f[1]], m.vertices[f[2]]]) {
            polys.push(p);
        }
    }
    polys
}

fn polygons_to_mesh(polys: Vec<Polygon>) -> Mesh {
    let mut m = Mesh::new();
    for p in polys {
        if p.verts.len() < 3 {
            continue;
        }
        let base = m.vertices.len();
        m.vertices.extend_from_slice(&p.verts);
        for i in 1..(p.verts.len() - 1) {
            m.faces.push([base, base + i, base + i + 1]);
        }
    }
    weld_vertices(&m, 1e-4)
}

/// Fast deterministic non-cryptographic hasher for integer vertex welding keys.
struct FxHasher(u64);

impl std::hash::Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ b as u64).wrapping_mul(0x517cc1b727220a95);
        }
    }
    #[inline]
    fn write_i64(&mut self, i: i64) {
        self.0 = (self.0.rotate_left(5) ^ i as u64).wrapping_mul(0x517cc1b727220a95);
    }
}

type FxBuildHasher = std::hash::BuildHasherDefault<FxHasher>;

impl Default for FxHasher {
    #[inline]
    fn default() -> Self {
        Self(0)
    }
}

fn meshes_overlap(a: &Mesh, b: &Mesh) -> bool {
    let ba = a.bbox();
    let bb = b.bbox();
    ba.min.x <= bb.max.x + EPS
        && ba.max.x >= bb.min.x - EPS
        && ba.min.y <= bb.max.y + EPS
        && ba.max.y >= bb.min.y - EPS
        && ba.min.z <= bb.max.z + EPS
        && ba.max.z >= bb.min.z - EPS
}

/// Weld near-identical vertex positions within `eps` and drop degenerate triangles.
/// Reduces memory footprint and cleans topology counts after BSP CSG splitting.
pub fn weld_vertices(mesh: &Mesh, eps: f64) -> Mesh {
    use std::collections::HashMap;
    let inv = 1.0 / eps.max(1e-9);
    let mut map: HashMap<(i64, i64, i64), usize, FxBuildHasher> =
        HashMap::with_capacity_and_hasher(mesh.vertices.len(), FxBuildHasher::default());
    let mut remap: Vec<usize> = Vec::with_capacity(mesh.vertices.len());
    let mut vertices: Vec<Vec3> = Vec::with_capacity(mesh.vertices.len());

    for &v in &mesh.vertices {
        let key = (
            (v.x * inv).round() as i64,
            (v.y * inv).round() as i64,
            (v.z * inv).round() as i64,
        );
        let idx = if let Some(&existing) = map.get(&key) {
            existing
        } else {
            let id = vertices.len();
            vertices.push(v);
            map.insert(key, id);
            id
        };
        remap.push(idx);
    }

    let mut faces: Vec<[usize; 3]> = Vec::with_capacity(mesh.faces.len());
    for &f in &mesh.faces {
        let a = remap[f[0]];
        let b = remap[f[1]];
        let c = remap[f[2]];
        if a != b && b != c && c != a {
            let area2 = vertices[b].sub(vertices[a]).cross(vertices[c].sub(vertices[a])).len_sq();
            if area2 > 1e-14 {
                faces.push([a, b, c]);
            }
        }
    }
    Mesh { vertices, faces }
}

/// Exact CSG union (`A ∪ B`).
pub fn csg_union(a: &Mesh, b: &Mesh) -> Mesh {
    let mut node_a = BspNode::from_polygons(mesh_to_polygons(a));
    let mut node_b = BspNode::from_polygons(mesh_to_polygons(b));
    node_a.clip_to(&node_b);
    node_b.clip_to(&node_a);
    node_b.invert();
    node_b.clip_to(&node_a);
    node_b.invert();
    let mut polys = Vec::new();
    node_a.into_all_polygons(&mut polys);
    node_b.into_all_polygons(&mut polys);
    polygons_to_mesh(polys)
}

/// Exact CSG difference (`A \ B`).
pub fn csg_subtract(a: &Mesh, b: &Mesh) -> Mesh {
    if !meshes_overlap(a, b) {
        return weld_vertices(a, 1e-4);
    }
    let mut node_a = BspNode::from_polygons(mesh_to_polygons(a));
    let mut node_b = BspNode::from_polygons(mesh_to_polygons(b));
    node_a.invert();
    node_a.clip_to(&node_b);
    node_b.clip_to(&node_a);
    node_b.invert();
    node_b.clip_to(&node_a);
    node_b.invert();
    let mut polys = Vec::new();
    node_a.into_all_polygons(&mut polys);
    node_b.into_all_polygons(&mut polys);
    // Flip polygons directly in O(n) instead of rebuilding a redundant BSP tree.
    for p in &mut polys {
        p.flip();
    }
    polygons_to_mesh(polys)
}

/// Exact CSG intersection (`A ∩ B`).
pub fn csg_intersect(a: &Mesh, b: &Mesh) -> Mesh {
    if !meshes_overlap(a, b) {
        return Mesh::new();
    }
    let mut node_a = BspNode::from_polygons(mesh_to_polygons(a));
    let mut node_b = BspNode::from_polygons(mesh_to_polygons(b));
    node_a.invert();
    node_b.clip_to(&node_a);
    node_b.invert();
    node_a.clip_to(&node_b);
    node_b.clip_to(&node_a);
    let mut polys = Vec::new();
    node_a.into_all_polygons(&mut polys);
    node_b.into_all_polygons(&mut polys);
    for p in &mut polys {
        p.flip();
    }
    polygons_to_mesh(polys)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Part;
    use crate::verify::inspect_part;

    #[test]
    fn csg_subtract_carves_real_volume() {
        let a = Mesh::cuboid(2.0, 2.0, 2.0); // vol = 8.0
        let mut b = Mesh::cuboid(1.0, 1.0, 3.0);
        b.translate(Vec3::new(0.0, 0.0, -0.5)); // cuts 1x1x2 = 2.0 hole through center
        let diff = csg_subtract(&a, &b);
        let r = inspect_part(&Part::new("diff", diff));
        assert!((r.volume - 6.0).abs() < 0.05, "expected ~6.0, got {}", r.volume);
    }

    #[test]
    fn csg_union_merges_overlapping_boxes() {
        let a = Mesh::cuboid(2.0, 2.0, 2.0); // vol = 8
        let mut b = Mesh::cuboid(2.0, 2.0, 2.0);
        b.translate(Vec3::new(1.0, 0.0, 0.0)); // overlap = 1x2x2 = 4 => union = 12
        let u = csg_union(&a, &b);
        let r = inspect_part(&Part::new("union", u));
        assert!((r.volume - 12.0).abs() < 0.05, "expected ~12.0, got {}", r.volume);
    }

    #[test]
    fn csg_intersect_keeps_overlap() {
        let a = Mesh::cuboid(2.0, 2.0, 2.0);
        let mut b = Mesh::cuboid(2.0, 2.0, 2.0);
        b.translate(Vec3::new(1.0, 0.0, 0.0)); // overlap = 4.0
        let inter = csg_intersect(&a, &b);
        let r = inspect_part(&Part::new("inter", inter));
        assert!((r.volume - 4.0).abs() < 0.05, "expected ~4.0, got {}", r.volume);
    }
}
