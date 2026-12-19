//! Pure-Rust exporters: binary glTF 2.0 (`.glb` with PBR materials), binary `.stl`, and `.obj`.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use crate::math::Vec3;
use crate::mesh::Part;

#[derive(Debug, Clone, Copy)]
pub struct SceneCamera {
    pub pos: Vec3,
    pub target: Vec3,
    pub fov_deg: f64,
}

impl Default for SceneCamera {
    fn default() -> Self {
        Self {
            pos: Vec3::new(3.2, -3.6, 2.2),
            target: Vec3::new(0.0, 0.0, 0.5),
            fov_deg: 42.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SceneLight {
    pub pos: Vec3,
    pub color: Vec3,
    pub intensity: f64,
    pub radius: f64,
}

fn push_f32(buf: &mut Vec<u8>, v: f32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Export parts as a binary glTF 2.0 (`.glb`) file with per-triangle flat normals and PBR factors.
pub fn export_glb(parts: &[Part], path: &Path) -> io::Result<()> {
    let mut bin: Vec<u8> = Vec::new();
    let mut buffer_views: Vec<String> = Vec::new();
    let mut accessors: Vec<String> = Vec::new();
    let mut materials: Vec<String> = Vec::new();
    let mut meshes: Vec<String> = Vec::new();
    let mut nodes: Vec<String> = Vec::new();

    for (idx, part) in parts.iter().enumerate() {
        if part.mesh.faces.is_empty() {
            continue;
        }
        // Unweld per triangle for crisp CAD/hard-surface flat normals.
        let pos_offset = bin.len();
        let mut min_p = [f32::INFINITY; 3];
        let mut max_p = [f32::NEG_INFINITY; 3];
        let mut vert_count: usize = 0;

        let smooth_norms = if part.smooth {
            Some(part.mesh.smooth_vertex_normals())
        } else {
            None
        };
        let mut normals_buf: Vec<[f32; 3]> = Vec::with_capacity(part.mesh.faces.len() * 3);
        for &f in &part.mesh.faces {
            let flat_n = part.mesh.tri_cross(f).normalize().to_gltf_yup();
            for &vi in &f {
                let p = part.mesh.vertices[vi].to_gltf_yup();
                for k in 0..3 {
                    push_f32(&mut bin, p[k]);
                    if p[k] < min_p[k] {
                        min_p[k] = p[k];
                    }
                    if p[k] > max_p[k] {
                        max_p[k] = p[k];
                    }
                }
                let n = if let Some(ref sn) = smooth_norms {
                    sn[vi].to_gltf_yup()
                } else {
                    flat_n
                };
                normals_buf.push(n);
                vert_count += 1;
            }
        }
        let pos_len = bin.len() - pos_offset;
        while bin.len() % 4 != 0 {
            bin.push(0);
        }

        let norm_offset = bin.len();
        for n in &normals_buf {
            push_f32(&mut bin, n[0]);
            push_f32(&mut bin, n[1]);
            push_f32(&mut bin, n[2]);
        }
        let norm_len = bin.len() - norm_offset;
        while bin.len() % 4 != 0 {
            bin.push(0);
        }

        let idx_offset = bin.len();
        for i in 0..vert_count {
            push_u32(&mut bin, i as u32);
        }
        let idx_len = bin.len() - idx_offset;
        while bin.len() % 4 != 0 {
            bin.push(0);
        }

        let bv_pos = buffer_views.len();
        buffer_views.push(format!(
            "{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34962}}",
            pos_offset, pos_len
        ));
        let bv_norm = buffer_views.len();
        buffer_views.push(format!(
            "{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34962}}",
            norm_offset, norm_len
        ));
        let bv_idx = buffer_views.len();
        buffer_views.push(format!(
            "{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34963}}",
            idx_offset, idx_len
        ));

        let acc_pos = accessors.len();
        accessors.push(format!(
            "{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\",\"min\":[{},{},{}],\"max\":[{},{},{}]}}",
            bv_pos, vert_count, min_p[0], min_p[1], min_p[2], max_p[0], max_p[1], max_p[2]
        ));
        let acc_norm = accessors.len();
        accessors.push(format!(
            "{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\"}}",
            bv_norm, vert_count
        ));
        let acc_idx = accessors.len();
        accessors.push(format!(
            "{{\"bufferView\":{},\"componentType\":5125,\"count\":{},\"type\":\"SCALAR\"}}",
            bv_idx, vert_count
        ));

        let mat = &part.material;
        let mat_idx = materials.len();
        let em = mat.emission;
        let em_json = if em.len_sq() > 1e-6 {
            let m = em.x.max(em.y).max(em.z).max(1.0);
            format!(
                ",\"emissiveFactor\":[{:.4},{:.4},{:.4}]",
                (em.x / m).clamp(0.0, 1.0),
                (em.y / m).clamp(0.0, 1.0),
                (em.z / m).clamp(0.0, 1.0)
            )
        } else {
            String::new()
        };
        let alpha = if mat.transmission > 0.05 { 1.0 - mat.transmission * 0.7 } else { 1.0 };
        let alpha_mode = if alpha < 0.99 { ",\"alphaMode\":\"BLEND\"" } else { "" };
        materials.push(format!(
            "{{\"name\":\"{}\",\"pbrMetallicRoughness\":{{\"baseColorFactor\":[{:.4},{:.4},{:.4},{:.4}],\"metallicFactor\":{:.4},\"roughnessFactor\":{:.4}}}{}{}}}",
            json_escape(&mat.name),
            mat.color.x.clamp(0.0, 1.0),
            mat.color.y.clamp(0.0, 1.0),
            mat.color.z.clamp(0.0, 1.0),
            alpha,
            mat.metallic.clamp(0.0, 1.0),
            mat.roughness.clamp(0.0, 1.0),
            em_json,
            alpha_mode
        ));

        let mesh_idx = meshes.len();
        meshes.push(format!(
            "{{\"name\":\"{}\",\"primitives\":[{{\"attributes\":{{\"POSITION\":{},\"NORMAL\":{}}},\"indices\":{},\"material\":{}}}]}}",
            json_escape(&part.name),
            acc_pos,
            acc_norm,
            acc_idx,
            mat_idx
        ));
        nodes.push(format!(
            "{{\"name\":\"{}_{}\",\"mesh\":{}}}",
            json_escape(&part.name),
            idx,
            mesh_idx
        ));
    }

    let node_indices: String = (0..nodes.len())
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",");

    let mut json_bytes = format!(
        "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"pocket3d-rs 0.2.0\"}},\"scene\":0,\"scenes\":[{{\"nodes\":[{}]}}],\"nodes\":[{}],\"meshes\":[{}],\"materials\":[{}],\"accessors\":[{}],\"bufferViews\":[{}],\"buffers\":[{{\"byteLength\":{}}}]}}",
        node_indices,
        nodes.join(","),
        meshes.join(","),
        materials.join(","),
        accessors.join(","),
        buffer_views.join(","),
        bin.len()
    )
    .into_bytes();
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut f = File::create(path)?;
    // Header
    f.write_all(b"glTF")?;
    f.write_all(&2u32.to_le_bytes())?;
    f.write_all(&(total_len as u32).to_le_bytes())?;
    // JSON chunk
    f.write_all(&(json_bytes.len() as u32).to_le_bytes())?;
    f.write_all(&0x4E4F534Au32.to_le_bytes())?; // "JSON"
    f.write_all(&json_bytes)?;
    // BIN chunk
    f.write_all(&(bin.len() as u32).to_le_bytes())?;
    f.write_all(&0x004E4942u32.to_le_bytes())?; // "BIN\0"
    f.write_all(&bin)?;
    Ok(())
}

/// Export parts as binary STL (Z-up, ideal for 3D printing slicers).
pub fn export_stl(parts: &[Part], path: &Path) -> io::Result<()> {
    let total_tris: u32 = parts.iter().map(|p| p.mesh.faces.len() as u32).sum();
    let mut f = File::create(path)?;
    let mut header = [0u8; 80];
    let label = b"pocket3d-rs binary STL";
    header[..label.len()].copy_from_slice(label);
    f.write_all(&header)?;
    f.write_all(&total_tris.to_le_bytes())?;

    for p in parts {
        for &tri in &p.mesh.faces {
            let n = p.mesh.tri_cross(tri).normalize();
            for v in [n, p.mesh.vertices[tri[0]], p.mesh.vertices[tri[1]], p.mesh.vertices[tri[2]]] {
                f.write_all(&(v.x as f32).to_le_bytes())?;
                f.write_all(&(v.y as f32).to_le_bytes())?;
                f.write_all(&(v.z as f32).to_le_bytes())?;
            }
            f.write_all(&0u16.to_le_bytes())?;
        }
    }
    Ok(())
}

/// Export parts as Wavefront OBJ (Z-up).
pub fn export_obj(parts: &[Part], path: &Path) -> io::Result<()> {
    let mut f = File::create(path)?;
    writeln!(f, "# Exported by pocket3d-rs 0.1.0")?;
    let mut offset = 1usize;
    for p in parts {
        writeln!(f, "o {}", p.name)?;
        for v in &p.mesh.vertices {
            writeln!(f, "v {:.6} {:.6} {:.6}", v.x, v.y, v.z)?;
        }
        for tri in &p.mesh.faces {
            writeln!(f, "f {} {} {}", tri[0] + offset, tri[1] + offset, tri[2] + offset)?;
        }
        offset += p.mesh.vertices.len();
    }
    Ok(())
}
