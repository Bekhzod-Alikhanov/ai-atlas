use glam::camera::rh::{proj::directx, view::look_at_mat4};
use glam::{Mat4, Vec2, Vec3, Vec4Swizzles};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: Vec3,
    /// Moves the picture on screen, in half widths, so panels do not cover it.
    pub shift: Vec2,
    /// 1 is the normal lens. Small values stand far away with a long lens, almost without perspective.
    pub lens: f32,
}

pub const FOV: f32 = 0.46;

impl Camera {
    pub fn eye(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        self.target + self.dist / self.lens * Vec3::new(sy * cp, sp, cy * cp)
    }

    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        // Up is derived from the angles, so looking straight down is not a special case.
        let up = Vec3::new(-sy * sp, cp, -cy * sp);
        let view = look_at_mat4(self.eye(), self.target, up);
        let far = self.dist / self.lens;
        let fov = 2.0 * ((FOV / 2.0).tan() * self.lens).atan();
        Mat4::from_translation(self.shift.extend(0.0))
            * directx::perspective(fov, aspect, (far - 5.0).max(0.1), far + 12.0)
            * view
    }

    /// Straight down, with the map exactly where a flat drawing of it stands.
    /// `unit`: size of one ground unit as a share of the screen height at level `y`.
    pub fn over(centre: Vec2, unit: f32, y: f32, z: f32) -> Camera {
        Camera {
            yaw: 0.0,
            pitch: std::f32::consts::FRAC_PI_2,
            dist: 1.0 / (2.0 * (FOV / 2.0).tan() * unit),
            target: Vec3::new(0.0, y, z),
            shift: Vec2::new(centre.x * 2.0 - 1.0, 1.0 - centre.y * 2.0),
            lens: 0.06,
        }
    }

    pub fn approach(&mut self, to: &Camera, k: f32) {
        self.yaw += (to.yaw - self.yaw) * k;
        self.pitch += (to.pitch - self.pitch) * k;
        self.dist += (to.dist - self.dist) * k;
        self.target += (to.target - self.target) * k;
        self.shift += (to.shift - self.shift) * k;
        self.lens += (to.lens - self.lens) * k;
    }

    pub fn near(&self, to: &Camera) -> bool {
        (self.yaw - to.yaw).abs()
            + (self.pitch - to.pitch).abs()
            + (self.dist - to.dist).abs()
            + (self.lens - to.lens).abs()
            < 8e-4
            && self.target.distance(to.target) + self.shift.distance(to.shift) < 6e-4
    }
}

/// Position on screen, 0 to 1 from the top left. `None` behind the camera.
pub fn project(vp: &Mat4, p: Vec3) -> Option<Vec2> {
    let c = *vp * p.extend(1.0);
    (c.w > 0.0).then(|| {
        let n = c.xyz() / c.w;
        Vec2::new(n.x * 0.5 + 0.5, 0.5 - n.y * 0.5)
    })
}

/// First point where the ray under a screen position meets the surface `y(x, z)`.
pub fn pick(vp: &Mat4, screen: Vec2, top: f32, y: impl Fn(Vec2) -> Option<f32>) -> Option<Vec2> {
    let inv = vp.inverse();
    let ndc = Vec2::new(screen.x * 2.0 - 1.0, 1.0 - screen.y * 2.0);
    let a = inv.project_point3(ndc.extend(0.0));
    let b = inv.project_point3(ndc.extend(1.0));
    let d = (b - a).normalize();
    if d.y >= -1e-4 {
        return None;
    }
    let (from, to) = ((top + 1e-4 - a.y) / d.y, -a.y / d.y);
    let at = |t: f32| {
        let p = a + d * t;
        (Vec2::new(p.x, p.z), p.y)
    };
    const N: usize = 420;
    let step = (to - from) / N as f32;
    for i in 0..=N {
        let t = from + step * i as f32;
        let (g, h) = at(t);
        if y(g).is_some_and(|s| h <= s) {
            return Some(g);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same picture by hand, without the matrices of glam: right, up and depth from 0 near to 1 far, as wgpu wants it.
    #[test]
    fn the_matrix_is_the_one_wgpu_wants() {
        let cam = Camera {
            yaw: 0.5,
            pitch: 0.6,
            dist: 6.0,
            target: Vec3::new(0.0, 0.8, 0.0),
            shift: Vec2::new(0.1, -0.05),
            lens: 0.7,
        };
        let vp = cam.view_proj(1.6);
        let far = 6.0 / 0.7;
        let (n, f) = (far - 5.0, far + 12.0);
        let ahead = (cam.target - cam.eye()).normalize();
        let right = Vec3::new(0.5f32.cos(), 0.0, -0.5f32.sin());
        let up = right.cross(ahead);
        let scale = 1.0 / ((FOV / 2.0).tan() * 0.7);
        for p in [Vec3::ZERO, Vec3::new(1.0, 0.9, 0.3), Vec3::new(-1.2, 0.1, -0.8)] {
            let d = p - cam.eye();
            let z = d.dot(ahead);
            let want = Vec3::new(
                d.dot(right) * scale / 1.6 / z + 0.1,
                d.dot(up) * scale / z - 0.05,
                f * (z - n) / (f - n) / z,
            );
            let c = vp * p.extend(1.0);
            assert!((c.w - z).abs() < 1e-4, "{c:?} {z}");
            assert!((c.xyz() / c.w).distance(want) < 1e-4, "{:?} {want:?}", c.xyz() / c.w);
        }
    }

    #[test]
    fn pick_inverts_project() {
        let cam = Camera {
            yaw: 0.5,
            pitch: 0.6,
            dist: 6.0,
            target: Vec3::new(0.0, 0.8, 0.0),
            shift: Vec2::new(0.1, 0.0),
            lens: 1.0,
        };
        let vp = cam.view_proj(1.6);
        let p = Vec3::new(0.2, 1.0, 0.1);
        let s = project(&vp, p).unwrap();
        let g = pick(&vp, s, 1.5, |_| Some(1.0)).unwrap();
        assert!(g.distance(Vec2::new(0.2, 0.1)) < 0.02, "{g:?}");
    }

    #[test]
    fn over_matches_the_drawing() {
        let cam = Camera::over(Vec2::new(0.6, 0.45), 0.4, 0.9, 0.3);
        let vp = cam.view_proj(1.6);
        let a = project(&vp, Vec3::new(0.0, 0.9, 0.3)).unwrap();
        let b = project(&vp, Vec3::new(1.0, 0.9, 0.3)).unwrap();
        assert!(a.distance(Vec2::new(0.6, 0.45)) < 1e-4, "{a:?}");
        assert!(((b.x - a.x) * 1.6 - 0.4).abs() < 1e-4, "{b:?}");
        // Height hardly moves a point, so the map reads like paper.
        let low = project(&vp, Vec3::new(1.0, 0.2, 0.3)).unwrap();
        assert!(low.distance(b) < 0.004, "{low:?} {b:?}");
    }

    #[test]
    fn straight_down_has_state_at_the_bottom() {
        let cam = Camera {
            yaw: 0.0,
            pitch: std::f32::consts::FRAC_PI_2,
            dist: 6.0,
            target: Vec3::ZERO,
            shift: Vec2::ZERO,
            lens: 1.0,
        };
        let vp = cam.view_proj(1.6);
        let state = project(&vp, Vec3::new(0.0, 0.0, 1.0)).unwrap();
        let engine = project(&vp, Vec3::new(-1.0, 0.0, -0.5)).unwrap();
        assert!(state.y > 0.5 && engine.y < 0.5 && engine.x < 0.5);
    }
}
