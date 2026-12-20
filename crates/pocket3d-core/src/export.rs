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

        let crease_norms = if part.smooth {
            Some(part.mesh.compute_crease_normals(part.crease_deg))
        } else {
            None
        };
        let mut normals_buf: Vec<[f32; 3]> = Vec::with_capacity(part.mesh.faces.len() * 3);
        for (fi, &f) in part.mesh.faces.iter().enumerate() {
            let flat_n = part.mesh.tri_cross(f).normalize().to_gltf_yup();
            for (ci, &vi) in f.iter().enumerate() {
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
                let n = if let Some(ref cn) = crease_norms {
                    cn[fi][ci].to_gltf_yup()
                } else {
                    flat_n
                };
                normals_buf.push(n);
                vert_count += 1;
            }
        }
        let pos_len = bin.len() - pos_offset;
        while !bin.len().is_multiple_of(4) {
            bin.push(0);
        }

        let norm_offset = bin.len();
        for n in &normals_buf {
            push_f32(&mut bin, n[0]);
            push_f32(&mut bin, n[1]);
            push_f32(&mut bin, n[2]);
        }
        let norm_len = bin.len() - norm_offset;
        while !bin.len().is_multiple_of(4) {
            bin.push(0);
        }

        let idx_offset = bin.len();
        for i in 0..vert_count {
            push_u32(&mut bin, i as u32);
        }
        let idx_len = bin.len() - idx_offset;
        while !bin.len().is_multiple_of(4) {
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
    writeln!(f, "# Exported by pocket3d-rs 0.3.0")?;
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

/// Export planar-faceted B-Rep ISO 10303-21 `.step` (AP214) CAD file.
/// Opens cleanly in FreeCAD, Fusion 360, SolidWorks, and OpenCASCADE.
pub fn export_step(parts: &[Part], path: &Path) -> io::Result<()> {
    let mut f = File::create(path)?;
    let mut next_id: usize = 1;
    let mut alloc = |lines: &mut Vec<String>, body: String| -> usize {
        let id = next_id;
        next_id += 1;
        lines.push(format!("#{} = {};", id, body));
        id
    };
    let mut data: Vec<String> = Vec::new();
    let app_ctx = alloc(&mut data, "APPLICATION_CONTEXT('automotive_design')".to_string());
    let _proto = alloc(&mut data, format!("APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#{})", app_ctx));
    let origin = alloc(&mut data, "CARTESIAN_POINT('',(0.,0.,0.))".to_string());
    let dir_z = alloc(&mut data, "DIRECTION('',(0.,0.,1.))".to_string());
    let dir_x = alloc(&mut data, "DIRECTION('',(1.,0.,0.))".to_string());
    let axis = alloc(&mut data, format!("AXIS2_PLACEMENT_3D('',#{},#{},#{})", origin, dir_z, dir_x));

    let mut shell_ids = Vec::new();
    for part in parts {
        if part.mesh.faces.is_empty() {
            continue;
        }
        let mut vert_ids = Vec::with_capacity(part.mesh.vertices.len());
        for v in &part.mesh.vertices {
            let pt = alloc(&mut data, format!("CARTESIAN_POINT('',({:.6},{:.6},{:.6}))", v.x, v.y, v.z));
            let vp = alloc(&mut data, format!("VERTEX_POINT('',#{})", pt));
            vert_ids.push(vp);
        }
        let mut face_ids = Vec::with_capacity(part.mesh.faces.len());
        for &tri in &part.mesh.faces {
            let n = part.mesh.tri_cross(tri).normalize();
            let a = part.mesh.vertices[tri[0]];
            let pt0 = alloc(&mut data, format!("CARTESIAN_POINT('',({:.6},{:.6},{:.6}))", a.x, a.y, a.z));
            let dn = alloc(&mut data, format!("DIRECTION('',({:.6},{:.6},{:.6}))", n.x, n.y, n.z));
            let pl_ax = alloc(&mut data, format!("AXIS2_PLACEMENT_3D('',#{},#{},$)", pt0, dn));
            let plane = alloc(&mut data, format!("PLANE('',#{})", pl_ax));
            let mut oe_ids = [0usize; 3];
            for k in 0..3 {
                let p0 = tri[k];
                let p1 = tri[(k + 1) % 3];
                let d = part.mesh.vertices[p1].sub(part.mesh.vertices[p0]);
                let len = d.len().max(1e-9);
                let du = d.mul(1.0 / len);
                let dd = alloc(&mut data, format!("DIRECTION('',({:.6},{:.6},{:.6}))", du.x, du.y, du.z));
                let vec_id = alloc(&mut data, format!("VECTOR('',#{},{:.6})", dd, len));
                let c0 = alloc(&mut data, format!("CARTESIAN_POINT('',({:.6},{:.6},{:.6}))", part.mesh.vertices[p0].x, part.mesh.vertices[p0].y, part.mesh.vertices[p0].z));
                let line = alloc(&mut data, format!("LINE('',#{},#{})", c0, vec_id));
                let ec = alloc(&mut data, format!("EDGE_CURVE('',#{},#{},#{},.T.)", vert_ids[p0], vert_ids[p1], line));
                oe_ids[k] = alloc(&mut data, format!("ORIENTED_EDGE('',*,*,#{},.T.)", ec));
            }
            let eloop = alloc(&mut data, format!("EDGE_LOOP('',(#{},#{},#{}))", oe_ids[0], oe_ids[1], oe_ids[2]));
            let fbound = alloc(&mut data, format!("FACE_OUTER_BOUND('',#{},.T.)", eloop));
            let af = alloc(&mut data, format!("ADVANCED_FACE('',(#{}),#{},.T.)", fbound, plane));
            face_ids.push(format!("#{}", af));
        }
        let sh = alloc(&mut data, format!("CLOSED_SHELL('{}',({}))", part.name.replace('\'', ""), face_ids.join(",")));
        let solid = alloc(&mut data, format!("MANIFOLD_SOLID_BREP('{}',#{})", part.name.replace('\'', ""), sh));
        shell_ids.push(format!("#{}", solid));
    }

    let _shape = alloc(&mut data, format!("ADVANCED_BREP_SHAPE_REPRESENTATION('pocket3d',(#{},{}),$)", axis, shell_ids.join(",")));
    writeln!(f, "ISO-10303-21;")?;
    writeln!(f, "HEADER;")?;
    writeln!(f, "FILE_DESCRIPTION(('pocket3d-rs faceted AP214 STEP export'),'2;1');")?;
    writeln!(f, "FILE_NAME('{}','2026-12-19T00:00:00',('pocket3d-rs'),('MIT'),'pocket3d-rs 0.3.0','','');", path.file_name().and_then(|s| s.to_str()).unwrap_or("model.step"))?;
    writeln!(f, "FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));")?;
    writeln!(f, "ENDSEC;")?;
    writeln!(f, "DATA;")?;
    for line in data {
        writeln!(f, "{}", line)?;
    }
    writeln!(f, "ENDSEC;")?;
    writeln!(f, "END-ISO-10303-21;")?;
    Ok(())
}

/// Export a Three.js / Remotion scene manifest JSON referencing an accompanying `.glb` file.
pub fn export_three_manifest(
    parts: &[Part],
    cam: &SceneCamera,
    lights: &[SceneLight],
    glb_ref: &str,
    path: &Path,
) -> io::Result<()> {
    let mut f = File::create(path)?;
    let cp = cam.pos.to_gltf_yup();
    let ct = cam.target.to_gltf_yup();
    let lights_json: Vec<String> = lights
        .iter()
        .map(|l| {
            let lp = l.pos.to_gltf_yup();
            format!(
                "{{\"type\":\"point\",\"position\":[{:.4},{:.4},{:.4}],\"color\":[{:.4},{:.4},{:.4}],\"intensity\":{:.4}}}",
                lp[0], lp[1], lp[2], l.color.x, l.color.y, l.color.z, l.intensity
            )
        })
        .collect();
    let parts_json: Vec<String> = parts
        .iter()
        .map(|p| {
            let b = p.mesh.bbox();
            let c = b.center().to_gltf_yup();
            format!(
                "{{\"name\":\"{}\",\"material\":\"{}\",\"shader\":\"{:?}\",\"smooth\":{},\"center\":[{:.4},{:.4},{:.4}],\"faces\":{}}}",
                json_escape(&p.name),
                json_escape(&p.material.name),
                p.material.shader,
                p.smooth,
                c[0], c[1], c[2],
                p.mesh.faces.len()
            )
        })
        .collect();
    writeln!(
        f,
        "{{\"generator\":\"pocket3d-rs 0.4.1\",\"convention\":\"glTF Y-up\",\"glb\":\"{}\",\"camera\":{{\"position\":[{:.4},{:.4},{:.4}],\"target\":[{:.4},{:.4},{:.4}],\"fov\":{:.2}}},\"lights\":[{}],\"parts\":[{}]}}",
        json_escape(glb_ref),
        cp[0], cp[1], cp[2],
        ct[0], ct[1], ct[2],
        cam.fov_deg,
        lights_json.join(","),
        parts_json.join(",")
    )?;
    Ok(())
}

/// Export a glTF 2.0 `.glb` containing per-node translation animation tracks across frames.
/// Plays natively on timelines in Blender, Three.js, Unity, and Godot.
pub fn export_animated_glb(
    base_parts: &[Part],
    times: &[f32],
    node_translations_yup: &[Vec<[f32; 3]>],
    path: &Path,
) -> io::Result<()> {
    if times.len() < 2 || base_parts.is_empty() || node_translations_yup.len() != base_parts.len() {
        return export_glb(base_parts, path);
    }

    let mut bin: Vec<u8> = Vec::new();
    let mut buffer_views: Vec<String> = Vec::new();
    let mut accessors: Vec<String> = Vec::new();
    let mut materials: Vec<String> = Vec::new();
    let mut meshes: Vec<String> = Vec::new();
    let mut nodes: Vec<String> = Vec::new();

    for (idx, part) in base_parts.iter().enumerate() {
        if part.mesh.faces.is_empty() {
            continue;
        }
        let origin = part.mesh.bbox().center();
        let pos_offset = bin.len();
        let mut min_p = [f32::INFINITY; 3];
        let mut max_p = [f32::NEG_INFINITY; 3];
        let mut vert_count = 0usize;
        let crease_norms = if part.smooth {
            Some(part.mesh.compute_crease_normals(part.crease_deg))
        } else {
            None
        };
        let mut norms = Vec::with_capacity(part.mesh.faces.len() * 3);
        for (fi, &f) in part.mesh.faces.iter().enumerate() {
            let fn_y = part.mesh.tri_cross(f).normalize().to_gltf_yup();
            for (ci, &vi) in f.iter().enumerate() {
                let p = part.mesh.vertices[vi].sub(origin).to_gltf_yup();
                for k in 0..3 {
                    push_f32(&mut bin, p[k]);
                    min_p[k] = min_p[k].min(p[k]);
                    max_p[k] = max_p[k].max(p[k]);
                }
                let n = crease_norms.as_ref().map(|c| c[fi][ci].to_gltf_yup()).unwrap_or(fn_y);
                norms.push(n);
                vert_count += 1;
            }
        }
        let pos_len = bin.len() - pos_offset;
        while !bin.len().is_multiple_of(4) { bin.push(0); }

        let norm_offset = bin.len();
        for n in &norms {
            push_f32(&mut bin, n[0]);
            push_f32(&mut bin, n[1]);
            push_f32(&mut bin, n[2]);
        }
        let norm_len = bin.len() - norm_offset;
        while !bin.len().is_multiple_of(4) { bin.push(0); }

        let idx_offset = bin.len();
        for i in 0..vert_count { push_u32(&mut bin, i as u32); }
        let idx_len = bin.len() - idx_offset;
        while !bin.len().is_multiple_of(4) { bin.push(0); }

        let bv_p = buffer_views.len();
        buffer_views.push(format!("{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34962}}", pos_offset, pos_len));
        let bv_n = buffer_views.len();
        buffer_views.push(format!("{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34962}}", norm_offset, norm_len));
        let bv_i = buffer_views.len();
        buffer_views.push(format!("{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{},\"target\":34963}}", idx_offset, idx_len));

        let acc_p = accessors.len();
        accessors.push(format!("{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\",\"min\":[{},{},{}],\"max\":[{},{},{}]}}", bv_p, vert_count, min_p[0], min_p[1], min_p[2], max_p[0], max_p[1], max_p[2]));
        let acc_n = accessors.len();
        accessors.push(format!("{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\"}}", bv_n, vert_count));
        let acc_i = accessors.len();
        accessors.push(format!("{{\"bufferView\":{},\"componentType\":5125,\"count\":{},\"type\":\"SCALAR\"}}", bv_i, vert_count));

        let mat = &part.material;
        let mat_idx = materials.len();
        materials.push(format!(
            "{{\"name\":\"{}\",\"pbrMetallicRoughness\":{{\"baseColorFactor\":[{:.4},{:.4},{:.4},1.0],\"metallicFactor\":{:.4},\"roughnessFactor\":{:.4}}}}}",
            json_escape(&mat.name), mat.color.x.clamp(0.0, 1.0), mat.color.y.clamp(0.0, 1.0), mat.color.z.clamp(0.0, 1.0),
            mat.metallic.clamp(0.0, 1.0), mat.roughness.clamp(0.0, 1.0)
        ));
        let mesh_idx = meshes.len();
        meshes.push(format!(
            "{{\"name\":\"{}\",\"primitives\":[{{\"attributes\":{{\"POSITION\":{},\"NORMAL\":{}}},\"indices\":{},\"material\":{}}}]}}",
            json_escape(&part.name), acc_p, acc_n, acc_i, mat_idx
        ));
        let t0 = node_translations_yup[idx][0];
        nodes.push(format!(
            "{{\"name\":\"{}\",\"mesh\":{},\"translation\":[{:.5},{:.5},{:.5}]}}",
            json_escape(&part.name), mesh_idx, t0[0], t0[1], t0[2]
        ));
    }

    // Write shared time input accessor
    let t_offset = bin.len();
    for &t in times { push_f32(&mut bin, t); }
    let t_len = bin.len() - t_offset;
    while !bin.len().is_multiple_of(4) { bin.push(0); }
    let bv_t = buffer_views.len();
    buffer_views.push(format!("{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{}}}", t_offset, t_len));
    let acc_t = accessors.len();
    accessors.push(format!(
        "{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"SCALAR\",\"min\":[{:.5}],\"max\":[{:.5}]}}",
        bv_t, times.len(), times[0], times[times.len() - 1]
    ));

    let mut samplers: Vec<String> = Vec::new();
    let mut channels: Vec<String> = Vec::new();
    for (node_idx, track) in node_translations_yup.iter().enumerate() {
        let first = track[0];
        let moved = track.iter().any(|p| {
            (p[0] - first[0]).abs() > 1e-4 || (p[1] - first[1]).abs() > 1e-4 || (p[2] - first[2]).abs() > 1e-4
        });
        if !moved || node_idx >= nodes.len() {
            continue;
        }
        let v_off = bin.len();
        for p in track {
            push_f32(&mut bin, p[0]);
            push_f32(&mut bin, p[1]);
            push_f32(&mut bin, p[2]);
        }
        let v_len = bin.len() - v_off;
        while !bin.len().is_multiple_of(4) { bin.push(0); }
        let bv_v = buffer_views.len();
        buffer_views.push(format!("{{\"buffer\":0,\"byteOffset\":{},\"byteLength\":{}}}", v_off, v_len));
        let acc_v = accessors.len();
        accessors.push(format!("{{\"bufferView\":{},\"componentType\":5126,\"count\":{},\"type\":\"VEC3\"}}", bv_v, track.len()));
        let s_idx = samplers.len();
        samplers.push(format!("{{\"input\":{},\"interpolation\":\"LINEAR\",\"output\":{}}}", acc_t, acc_v));
        channels.push(format!("{{\"sampler\":{},\"target\":{{\"node\":{},\"path\":\"translation\"}}}}", s_idx, node_idx));
    }

    let anim_json = if channels.is_empty() {
        String::new()
    } else {
        format!(
            ",\"animations\":[{{\"name\":\"pocket3d_anim\",\"samplers\":[{}],\"channels\":[{}]}}]",
            samplers.join(","), channels.join(",")
        )
    };
    let node_indices: String = (0..nodes.len()).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    let mut json_bytes = format!(
        "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"pocket3d-rs 0.4.1\"}},\"scene\":0,\"scenes\":[{{\"nodes\":[{}]}}],\"nodes\":[{}],\"meshes\":[{}],\"materials\":[{}],\"accessors\":[{}],\"bufferViews\":[{}],\"buffers\":[{{\"byteLength\":{}}}]{}}}",
        node_indices, nodes.join(","), meshes.join(","), materials.join(","), accessors.join(","), buffer_views.join(","), bin.len(), anim_json
    ).into_bytes();
    while json_bytes.len() % 4 != 0 { json_bytes.push(b' '); }

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut f = File::create(path)?;
    f.write_all(b"glTF")?;
    f.write_all(&2u32.to_le_bytes())?;
    f.write_all(&(total_len as u32).to_le_bytes())?;
    f.write_all(&(json_bytes.len() as u32).to_le_bytes())?;
    f.write_all(&0x4E4F534Au32.to_le_bytes())?;
    f.write_all(&json_bytes)?;
    f.write_all(&(bin.len() as u32).to_le_bytes())?;
    f.write_all(&0x004E4942u32.to_le_bytes())?;
    f.write_all(&bin)?;
    Ok(())
}
