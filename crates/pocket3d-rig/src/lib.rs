//! Clean MIT skeleton, forward kinematics, and keyframe animation module.
//!
//! Designed to integrate cleanly with optional MIT companion crates such as
//! `wrong-nebula/bonedry` in Phase 4 (see `ROADMAP.md`) without pulling in any
//! GPL dependencies.

use pocket3d_core::{Mat4, Vec3};

#[derive(Debug, Clone)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub local_offset: Vec3,
    pub local_rot_deg: Vec3,
}

#[derive(Debug, Clone, Default)]
pub struct Skeleton {
    pub bones: Vec<Bone>,
}

#[derive(Debug, Clone, Copy)]
pub struct Keyframe {
    pub time_sec: f64,
    pub rot_deg: Vec3,
}

#[derive(Debug, Clone)]
pub struct RotationTrack {
    pub bone_index: usize,
    pub keys: Vec<Keyframe>,
}

impl RotationTrack {
    pub fn sample(&self, t: f64) -> Vec3 {
        if self.keys.is_empty() {
            return Vec3::ZERO;
        }
        if t <= self.keys[0].time_sec {
            return self.keys[0].rot_deg;
        }
        for w in self.keys.windows(2) {
            let (a, b) = (w[0], w[1]);
            if t <= b.time_sec {
                let span = (b.time_sec - a.time_sec).max(1e-6);
                let u = ((t - a.time_sec) / span).clamp(0.0, 1.0);
                // Smoothstep easing for natural joint arcs
                let e = u * u * (3.0 - 2.0 * u);
                return a.rot_deg.mul(1.0 - e).add(b.rot_deg.mul(e));
            }
        }
        self.keys.last().unwrap().rot_deg
    }
}

impl Skeleton {
    pub fn add_bone(
        &mut self,
        name: impl Into<String>,
        parent: Option<usize>,
        local_offset: Vec3,
    ) -> usize {
        let idx = self.bones.len();
        self.bones.push(Bone {
            name: name.into(),
            parent,
            local_offset,
            local_rot_deg: Vec3::ZERO,
        });
        idx
    }

    pub fn apply_tracks(&mut self, tracks: &[RotationTrack], t: f64) {
        for tr in tracks {
            if let Some(bone) = self.bones.get_mut(tr.bone_index) {
                bone.local_rot_deg = tr.sample(t);
            }
        }
    }

    /// Solve a chain of 3D joint positions toward `target` using FABRIK IK.
    pub fn solve_fabrik(points: &mut [Vec3], target: Vec3, iterations: usize, tol: f64) {
        if points.len() < 2 {
            return;
        }
        let lengths: Vec<f64> = points
            .windows(2)
            .map(|w| w[1].sub(w[0]).len().max(1e-6))
            .collect();
        let root = points[0];
        let total_len: f64 = lengths.iter().sum();

        // Target out of reach: stretch straight toward target.
        let dist = target.sub(root).len();
        if dist >= total_len {
            let dir = target.sub(root).normalize();
            for i in 1..points.len() {
                points[i] = points[i - 1].add(dir.mul(lengths[i - 1]));
            }
            return;
        }

        let last = points.len() - 1;
        for _ in 0..iterations {
            if points[last].sub(target).len() <= tol {
                break;
            }
            // Backward pass
            points[last] = target;
            for i in (0..last).rev() {
                let d = points[i].sub(points[i + 1]).normalize();
                points[i] = points[i + 1].add(d.mul(lengths[i]));
            }
            // Forward pass
            points[0] = root;
            for i in 1..=last {
                let d = points[i].sub(points[i - 1]).normalize();
                points[i] = points[i - 1].add(d.mul(lengths[i - 1]));
            }
        }
    }

    /// Compute world-space transforms for every bone via forward kinematics.
    pub fn world_transforms(&self) -> Vec<Mat4> {
        let mut world = vec![Mat4::IDENTITY; self.bones.len()];
        for (i, b) in self.bones.iter().enumerate() {
            let local = Mat4::translate(b.local_offset)
                .mul(&Mat4::rotate_z(b.local_rot_deg.z))
                .mul(&Mat4::rotate_y(b.local_rot_deg.y))
                .mul(&Mat4::rotate_x(b.local_rot_deg.x));
            world[i] = match b.parent {
                Some(p) if p < i => world[p].mul(&local),
                _ => local,
            };
        }
        world
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_kinematics_chains_parent_and_child() {
        let mut sk = Skeleton::default();
        let root = sk.add_bone("root", None, Vec3::new(0.0, 0.0, 1.0));
        let arm = sk.add_bone("arm", Some(root), Vec3::new(0.0, 0.0, 1.0));
        sk.apply_tracks(
            &[RotationTrack {
                bone_index: root,
                keys: vec![
                    Keyframe { time_sec: 0.0, rot_deg: Vec3::new(0.0, 0.0, 0.0) },
                    Keyframe { time_sec: 1.0, rot_deg: Vec3::new(0.0, 90.0, 0.0) },
                ],
            }],
            1.0,
        );
        let ws = sk.world_transforms();
        let tip = ws[arm].transform_point(Vec3::ZERO);
        assert!((tip.x - 1.0).abs() < 1e-6);
        assert!((tip.z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn fabrik_ik_reaches_target_and_preserves_lengths() {
        let mut pts = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 2.0),
        ];
        let target = Vec3::new(1.2, 0.0, 0.8);
        Skeleton::solve_fabrik(&mut pts, target, 24, 1e-4);
        assert!(pts[2].sub(target).len() < 1e-3);
        assert!((pts[1].sub(pts[0]).len() - 1.0).abs() < 1e-4);
        assert!((pts[2].sub(pts[1]).len() - 1.0).abs() < 1e-4);
    }
}
