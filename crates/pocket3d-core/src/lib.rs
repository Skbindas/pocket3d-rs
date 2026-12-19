//! Zero-dependency pure-Rust 3D geometry kernel for `pocket3d-rs`.
//!
//! Coordinates follow a right-handed Z-up convention internally (matching CAD
//! and Bob/Sculta-Pipe scripts), and convert cleanly to glTF 2.0 Y-up on GLB export.

pub mod csg;
pub mod export;
pub mod math;
pub mod mesh;
pub mod verify;

pub use csg::{csg_intersect, csg_subtract, csg_union, weld_vertices};
pub use export::{
    export_animated_glb, export_glb, export_obj, export_step, export_stl, export_three_manifest,
    SceneCamera, SceneLight,
};
pub use math::{aabb_hit4_simd, dot4_simd, simd_backend, Aabb, Mat4, Vec3};
pub use mesh::{Material, Mesh, Part, Shader};
pub use verify::{check_near_misses, inspect_part, NearMiss, PartReport};
