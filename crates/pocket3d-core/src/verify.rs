//! Machine-readable topological checks for AI agents (watertight, genus, volume, near-misses).

use std::collections::{HashMap, HashSet};

use crate::math::Aabb;
use crate::mesh::{Mesh, Part};

#[derive(Debug, Clone)]
pub struct PartReport {
    pub name: String,
    pub vertices: usize,
    pub faces: usize,
    pub watertight: bool,
    pub non_manifold_edges: usize,
    pub boundary_edges: usize,
    pub shells: usize,
    pub genus: i64,
    pub volume: f64,
    pub area: f64,
    pub bbox: Aabb,
}

impl PartReport {
    pub fn summary_line(&self) -> String {
        let wt = if self.watertight { "ok" } else { "open" };
        format!(
            "- {}: V={} F={} WT={} NM={} B={} S={} g={} vol={:.4} area={:.4} bbox=[{:.2},{:.2},{:.2}]..[{:.2},{:.2},{:.2}]",
            self.name,
            self.vertices,
            self.faces,
            wt,
            self.non_manifold_edges,
            self.boundary_edges,
            self.shells,
            self.genus,
            self.volume,
            self.area,
            self.bbox.min.x,
            self.bbox.min.y,
            self.bbox.min.z,
            self.bbox.max.x,
            self.bbox.max.y,
            self.bbox.max.z,
        )
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"name\":\"{}\",\"V\":{},\"F\":{},\"WT\":{},\"NM\":{},\"B\":{},\"S\":{},\"g\":{},\"vol\":{:.6},\"area\":{:.6},\"bbox\":[[{:.4},{:.4},{:.4}],[{:.4},{:.4},{:.4}]]}}",
            self.name.replace('"', "\\\""),
            self.vertices,
            self.faces,
            self.watertight,
            self.non_manifold_edges,
            self.boundary_edges,
            self.shells,
            self.genus,
            self.volume,
            self.area,
            self.bbox.min.x,
            self.bbox.min.y,
            self.bbox.min.z,
            self.bbox.max.x,
            self.bbox.max.y,
            self.bbox.max.z,
        )
    }
}

#[derive(Debug, Clone)]
pub struct NearMiss {
    pub a: String,
    pub b: String,
    pub gap: f64,
}

impl NearMiss {
    pub fn warning_line(&self) -> String {
        format!(
            "warning: parts \"{}\" and \"{}\" almost touch (gap {:.4}); join or move one",
            self.a, self.b, self.gap
        )
    }
}

fn count_shells(mesh: &Mesh) -> usize {
    let n = mesh.vertices.len();
    if n == 0 {
        return 0;
    }
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    fn union(p: &mut [usize], a: usize, b: usize) {
        let ra = find(p, a);
        let rb = find(p, b);
        if ra != rb {
            p[ra] = rb;
        }
    }
    for f in &mesh.faces {
        union(&mut parent, f[0], f[1]);
        union(&mut parent, f[1], f[2]);
    }
    let mut roots = HashSet::new();
    for f in &mesh.faces {
        roots.insert(find(&mut parent, f[0]));
    }
    roots.len()
}

pub fn inspect_part(part: &Part) -> PartReport {
    let m = &part.mesh;
    let mut edges: HashMap<(usize, usize), usize> = HashMap::new();
    let mut area = 0.0;
    let mut vol6 = 0.0;

    for &f in &m.faces {
        let c = m.tri_cross(f);
        area += 0.5 * c.len();
        let v0 = m.vertices[f[0]];
        let v1 = m.vertices[f[1]];
        let v2 = m.vertices[f[2]];
        vol6 += v0.dot(v1.cross(v2));

        for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
            let key = if a < b { (a, b) } else { (b, a) };
            *edges.entry(key).or_insert(0) += 1;
        }
    }

    let mut boundary_edges = 0;
    let mut non_manifold_edges = 0;
    for &cnt in edges.values() {
        if cnt == 1 {
            boundary_edges += 1;
        } else if cnt > 2 {
            non_manifold_edges += 1;
        }
    }
    let watertight = boundary_edges == 0 && non_manifold_edges == 0 && !m.faces.is_empty();
    let shells = count_shells(m);
    let e_count = edges.len() as i64;
    let euler = m.vertices.len() as i64 - e_count + m.faces.len() as i64;
    // For closed orientable surface with S shells: chi = 2S - 2g => g = S - chi/2
    let genus = if watertight {
        shells as i64 - euler / 2
    } else {
        0
    };

    PartReport {
        name: part.name.clone(),
        vertices: m.vertices.len(),
        faces: m.faces.len(),
        watertight,
        non_manifold_edges,
        boundary_edges,
        shells,
        genus,
        volume: (vol6 / 6.0).abs(),
        area,
        bbox: m.bbox(),
    }
}

/// Flag pairs of parts whose bounding boxes nearly touch without overlapping.
pub fn check_near_misses(parts: &[Part], threshold: f64) -> Vec<NearMiss> {
    let mut out = Vec::new();
    for i in 0..parts.len() {
        let ba = parts[i].mesh.bbox();
        if ba.is_empty() {
            continue;
        }
        for j in (i + 1)..parts.len() {
            let bb = parts[j].mesh.bbox();
            if bb.is_empty() {
                continue;
            }
            let gap = ba.gap(&bb);
            if gap > 1e-4 && gap <= threshold {
                out.push(NearMiss {
                    a: parts[i].name.clone(),
                    b: parts[j].name.clone(),
                    gap,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;

    #[test]
    fn primitives_are_watertight() {
        let b = Part::new("box", Mesh::cuboid(1.0, 2.0, 3.0));
        let rb = inspect_part(&b);
        assert!(rb.watertight);
        assert_eq!(rb.genus, 0);
        assert!((rb.volume - 6.0).abs() < 1e-6);

        let s = Part::new("sphere", Mesh::sphere(1.0, 24));
        let rs = inspect_part(&s);
        assert!(rs.watertight);
        assert_eq!(rs.genus, 0);

        let c = Part::new("cyl", Mesh::cylinder(0.5, 0.5, 2.0, 24));
        let rc = inspect_part(&c);
        assert!(rc.watertight);
        assert_eq!(rc.genus, 0);

        let cup = Part::new("cup", Mesh::hollow_cylinder(0.4, 0.05, 0.9, 24));
        let rcup = inspect_part(&cup);
        assert!(rcup.watertight);
        assert_eq!(rcup.genus, 0);

        let t = Part::new("torus", Mesh::torus(1.0, 0.2, 24, 12));
        let rt = inspect_part(&t);
        assert!(rt.watertight);
        assert_eq!(rt.genus, 1);
    }
}
