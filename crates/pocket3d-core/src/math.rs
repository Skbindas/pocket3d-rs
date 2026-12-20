//! Double-precision 3D math primitives (`Vec3`, `Mat4`, `Aabb`).

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const X: Self = Self { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Self = Self { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Self = Self { x: 0.0, y: 0.0, z: 1.0 };

    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn mul_vec(self, o: Self) -> Self {
        Self::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline]
    pub fn len_sq(self) -> f64 {
        self.dot(self)
    }

    #[inline]
    pub fn len(self) -> f64 {
        self.len_sq().sqrt()
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let l = self.len();
        if l > 1e-12 {
            self.mul(1.0 / l)
        } else {
            Self::ZERO
        }
    }

    #[inline]
    pub fn min(self, o: Self) -> Self {
        Self::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }

    #[inline]
    pub fn max(self, o: Self) -> Self {
        Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }

    #[inline]
    pub fn clamp01(self) -> Self {
        Self::new(
            self.x.clamp(0.0, 1.0),
            self.y.clamp(0.0, 1.0),
            self.z.clamp(0.0, 1.0),
        )
    }

    #[inline]
    pub fn to_gltf_yup(self) -> [f32; 3] {
        // Right-handed Z-up -> glTF right-handed Y-up: (x, z, -y)
        [self.x as f32, self.z as f32, (-self.y) as f32]
    }
}

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn empty() -> Self {
        Self {
            min: Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
            max: Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y || self.min.z > self.max.z
    }

    pub fn include(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }

    pub fn merge(&self, o: &Self) -> Self {
        Self {
            min: self.min.min(o.min),
            max: self.max.max(o.max),
        }
    }

    pub fn center(&self) -> Vec3 {
        self.min.add(self.max).mul(0.5)
    }

    pub fn size(&self) -> Vec3 {
        self.max.sub(self.min)
    }

    /// Euclidean gap between two AABBs (0.0 if overlapping or touching).
    pub fn gap(&self, o: &Self) -> f64 {
        let dx = (self.min.x - o.max.x).max(o.min.x - self.max.x).max(0.0);
        let dy = (self.min.y - o.max.y).max(o.min.y - self.max.y).max(0.0);
        let dz = (self.min.z - o.max.z).max(o.min.z - self.max.z).max(0.0);
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// Row-major 4x4 affine matrix.
#[derive(Debug, Clone, Copy)]
pub struct Mat4 {
    pub m: [[f64; 4]; 4],
}

impl Mat4 {
    pub const IDENTITY: Self = Self {
        m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    pub fn translate(t: Vec3) -> Self {
        let mut r = Self::IDENTITY;
        r.m[0][3] = t.x;
        r.m[1][3] = t.y;
        r.m[2][3] = t.z;
        r
    }

    pub fn scale(s: Vec3) -> Self {
        let mut r = Self::IDENTITY;
        r.m[0][0] = s.x;
        r.m[1][1] = s.y;
        r.m[2][2] = s.z;
        r
    }

    pub fn rotate_x(deg: f64) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        let mut r = Self::IDENTITY;
        r.m[1][1] = c;
        r.m[1][2] = -s;
        r.m[2][1] = s;
        r.m[2][2] = c;
        r
    }

    pub fn rotate_y(deg: f64) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        let mut r = Self::IDENTITY;
        r.m[0][0] = c;
        r.m[0][2] = s;
        r.m[2][0] = -s;
        r.m[2][2] = c;
        r
    }

    pub fn rotate_z(deg: f64) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        let mut r = Self::IDENTITY;
        r.m[0][0] = c;
        r.m[0][1] = -s;
        r.m[1][0] = s;
        r.m[1][1] = c;
        r
    }

    pub fn mul(&self, o: &Self) -> Self {
        let mut out = Self { m: [[0.0; 4]; 4] };
        for i in 0..4 {
            for j in 0..4 {
                out.m[i][j] = (0..4).map(|k| self.m[i][k] * o.m[k][j]).sum();
            }
        }
        out
    }

    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        Vec3::new(
            self.m[0][0] * p.x + self.m[0][1] * p.y + self.m[0][2] * p.z + self.m[0][3],
            self.m[1][0] * p.x + self.m[1][1] * p.y + self.m[1][2] * p.z + self.m[1][3],
            self.m[2][0] * p.x + self.m[2][1] * p.y + self.m[2][2] * p.z + self.m[2][3],
        )
    }
}

/// Hardware-accelerated 4-wide dot product using ARM NEON on `aarch64`
/// (portable scalar fallback on x86_64 Linux/Windows/macOS).
#[inline]
pub fn dot4_simd(a: [f32; 4], b: [f32; 4]) -> f32 {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        use std::arch::aarch64::{vaddvq_f32, vld1q_f32, vmulq_f32};
        let va = vld1q_f32(a.as_ptr());
        let vb = vld1q_f32(b.as_ptr());
        vaddvq_f32(vmulq_f32(va, vb))
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
    }
}

/// 4-wide ray-AABB slab intersection packet test using ARM NEON on `aarch64`
/// or SSE2 on `x86_64` (returns bitmask of lanes 0..3 that hit within `[0.0005, t_max[i]]`).
#[inline]
pub fn aabb_hit4_simd(
    orig: [f32; 3],
    inv_dir: [f32; 3],
    min_x: [f32; 4],
    min_y: [f32; 4],
    min_z: [f32; 4],
    max_x: [f32; 4],
    max_y: [f32; 4],
    max_z: [f32; 4],
    t_max: [f32; 4],
) -> u8 {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        let mut mask = 0u8;
        use std::arch::aarch64::{
            vdupq_n_f32, vld1q_f32, vmaxq_f32, vminq_f32, vmulq_f32, vst1q_f32, vsubq_f32,
        };
        let ox = vdupq_n_f32(orig[0]);
        let oy = vdupq_n_f32(orig[1]);
        let oz = vdupq_n_f32(orig[2]);
        let ix = vdupq_n_f32(inv_dir[0]);
        let iy = vdupq_n_f32(inv_dir[1]);
        let iz = vdupq_n_f32(inv_dir[2]);

        let tx0 = vmulq_f32(vsubq_f32(vld1q_f32(min_x.as_ptr()), ox), ix);
        let tx1 = vmulq_f32(vsubq_f32(vld1q_f32(max_x.as_ptr()), ox), ix);
        let ty0 = vmulq_f32(vsubq_f32(vld1q_f32(min_y.as_ptr()), oy), iy);
        let ty1 = vmulq_f32(vsubq_f32(vld1q_f32(max_y.as_ptr()), oy), iy);
        let tz0 = vmulq_f32(vsubq_f32(vld1q_f32(min_z.as_ptr()), oz), iz);
        let tz1 = vmulq_f32(vsubq_f32(vld1q_f32(max_z.as_ptr()), oz), iz);

        let tmin = vmaxq_f32(
            vmaxq_f32(vminq_f32(tx0, tx1), vminq_f32(ty0, ty1)),
            vmaxq_f32(vminq_f32(tz0, tz1), vdupq_n_f32(0.0005)),
        );
        let tmax = vminq_f32(
            vminq_f32(vmaxq_f32(tx0, tx1), vmaxq_f32(ty0, ty1)),
            vminq_f32(vmaxq_f32(tz0, tz1), vld1q_f32(t_max.as_ptr())),
        );
        let mut lo = [0.0f32; 4];
        let mut hi = [0.0f32; 4];
        vst1q_f32(lo.as_mut_ptr(), tmin);
        vst1q_f32(hi.as_mut_ptr(), tmax);
        for i in 0..4 {
            if hi[i] >= lo[i] {
                mask |= 1 << i;
            }
        }
        mask
    }
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::{
            _mm_cmpge_ps, _mm_loadu_ps, _mm_max_ps, _mm_min_ps, _mm_movemask_ps, _mm_mul_ps,
            _mm_set1_ps, _mm_sub_ps,
        };
        let ox = _mm_set1_ps(orig[0]);
        let oy = _mm_set1_ps(orig[1]);
        let oz = _mm_set1_ps(orig[2]);
        let ix = _mm_set1_ps(inv_dir[0]);
        let iy = _mm_set1_ps(inv_dir[1]);
        let iz = _mm_set1_ps(inv_dir[2]);

        let tx0 = _mm_mul_ps(_mm_sub_ps(_mm_loadu_ps(min_x.as_ptr()), ox), ix);
        let tx1 = _mm_mul_ps(_mm_sub_ps(_mm_loadu_ps(max_x.as_ptr()), ox), ix);
        let ty0 = _mm_mul_ps(_mm_sub_ps(_mm_loadu_ps(min_y.as_ptr()), oy), iy);
        let ty1 = _mm_mul_ps(_mm_sub_ps(_mm_loadu_ps(max_y.as_ptr()), oy), iy);
        let tz0 = _mm_mul_ps(_mm_sub_ps(_mm_loadu_ps(min_z.as_ptr()), oz), iz);
        let tz1 = _mm_mul_ps(_mm_sub_ps(_mm_loadu_ps(max_z.as_ptr()), oz), iz);

        let tmin = _mm_max_ps(
            _mm_max_ps(_mm_min_ps(tx0, tx1), _mm_min_ps(ty0, ty1)),
            _mm_max_ps(_mm_min_ps(tz0, tz1), _mm_set1_ps(0.0005)),
        );
        let tmax = _mm_min_ps(
            _mm_min_ps(_mm_max_ps(tx0, tx1), _mm_max_ps(ty0, ty1)),
            _mm_min_ps(_mm_max_ps(tz0, tz1), _mm_loadu_ps(t_max.as_ptr())),
        );
        _mm_movemask_ps(_mm_cmpge_ps(tmax, tmin)) as u8
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        let mut mask = 0u8;
        for i in 0..4 {
            let (tx0, tx1) = ((min_x[i] - orig[0]) * inv_dir[0], (max_x[i] - orig[0]) * inv_dir[0]);
            let (ty0, ty1) = ((min_y[i] - orig[1]) * inv_dir[1], (max_y[i] - orig[1]) * inv_dir[1]);
            let (tz0, tz1) = ((min_z[i] - orig[2]) * inv_dir[2], (max_z[i] - orig[2]) * inv_dir[2]);
            let tmin = tx0.min(tx1).max(ty0.min(ty1)).max(tz0.min(tz1)).max(0.0005);
            let tmax = tx0.max(tx1).min(ty0.max(ty1)).min(tz0.max(tz1)).min(t_max[i]);
            if tmax >= tmin {
                mask |= 1 << i;
            }
        }
        mask
    }
}

/// Return the SIMD instruction set active in this build.
pub const fn simd_backend() -> &'static str {
    #[cfg(target_arch = "aarch64")]
    { "ARM NEON (aarch64)" }
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    { "x86_64 AVX2+SSE2" }
    #[cfg(all(target_arch = "x86_64", not(target_feature = "avx2")))]
    { "x86_64 SSE2" }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    { "portable scalar" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aabb_hit4_matches_scalar_reference() {
        let orig = [0.0f32, -3.0, 0.5];
        let inv_dir = [1000.0f32, 1.0, 1000.0];
        let min_x = [-1.0, 2.0, -0.5, 5.0];
        let min_y = [-1.0, -1.0, -1.0, -1.0];
        let min_z = [0.0, 0.0, 0.0, 0.0];
        let max_x = [1.0, 4.0, 0.5, 6.0];
        let max_y = [1.0, 1.0, 1.0, 1.0];
        let max_z = [2.0, 2.0, 2.0, 2.0];
        let t_max = [10.0, 10.0, 10.0, 10.0];
        let got = aabb_hit4_simd(orig, inv_dir, min_x, min_y, min_z, max_x, max_y, max_z, t_max);
        let mut expected = 0u8;
        for i in 0..4 {
            let (tx0, tx1) = ((min_x[i] - orig[0]) * inv_dir[0], (max_x[i] - orig[0]) * inv_dir[0]);
            let (ty0, ty1) = ((min_y[i] - orig[1]) * inv_dir[1], (max_y[i] - orig[1]) * inv_dir[1]);
            let (tz0, tz1) = ((min_z[i] - orig[2]) * inv_dir[2], (max_z[i] - orig[2]) * inv_dir[2]);
            let tmin = tx0.min(tx1).max(ty0.min(ty1)).max(tz0.min(tz1)).max(0.0005);
            let tmax = tx0.max(tx1).min(ty0.max(ty1)).min(tz0.max(tz1)).min(t_max[i]);
            if tmax >= tmin {
                expected |= 1 << i;
            }
        }
        assert_eq!(got, expected);
    }
}
