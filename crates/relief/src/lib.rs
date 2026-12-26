//! Relief renderer: exact terrace mesh, camera and wgpu pipelines.

pub mod camera;
pub mod mesh;
pub mod picture;
pub mod props;

#[cfg(all(target_arch = "wasm32", feature = "gpu"))]
mod gpu;
#[cfg(all(target_arch = "wasm32", feature = "gpu"))]
pub use gpu::{Relief, Scene};

pub use glam;
use glam::{Vec2, Vec3};
use terraces_core::Weights;

/// Thickness of one sheet, one rank. The same for every country.
pub const STEP: f32 = 0.0118;

/// Corners of the map on the ground plane: state in front, engine back left, resilience back right.
pub const CORNERS: [Vec2; 3] =
    [Vec2::new(0.0, 1.154_700_5), Vec2::new(-1.0, -0.577_350_26), Vec2::new(1.0, -0.577_350_26)];

/// Places for five reliefs: two behind, three in front. It is an arrangement, not geography.
pub const SEATS: [Vec2; 5] = [
    Vec2::new(-1.3, -1.55),
    Vec2::new(1.3, -1.55),
    Vec2::new(-2.55, 0.75),
    Vec2::new(0.0, 0.75),
    Vec2::new(2.55, 0.75),
];

pub fn to_ground(w: Weights) -> Vec2 {
    CORNERS[0] * w[0] as f32 + CORNERS[1] * w[1] as f32 + CORNERS[2] * w[2] as f32
}

/// Weights of a ground point. Outside the map at least one of them is negative.
pub fn to_weights(p: Vec2) -> Weights {
    let s = ((p.y - CORNERS[1].y) / (CORNERS[0].y - CORNERS[1].y)) as f64;
    let r = (p.x as f64 + (1.0 - s)) / 2.0;
    [s, 1.0 - s - r, r]
}

/// Top of the sheet that belongs to a rank, when the ground lies under sheet `floor`.
pub fn height(rank: f32, floor: f32) -> f32 {
    ((floor + 1.0 - rank) * STEP).max(0.0)
}

/// The melt runs outwards from a point, so the eye can follow it.
/// Must stay equal to `melt` in `relief.wgsl`.
pub fn melt(t: f32, p: Vec2, origin: Vec2) -> f32 {
    const SPREAD: f32 = 1.3;
    const REACH: f32 = 2.0;
    let d = (p.distance(origin) / REACH).min(1.0);
    let x = (t * (1.0 + SPREAD) - d * SPREAD).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn on_ground(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seats_do_not_overlap() {
        let inside = |p: Vec2| to_weights(p).iter().all(|w| *w >= 0.0);
        for (i, a) in SEATS.iter().enumerate() {
            for b in &SEATS[i + 1..] {
                for u in 0..=40 {
                    for v in 0..=40 - u {
                        let w = [f64::from(u) / 40.0, f64::from(v) / 40.0, f64::from(40 - u - v) / 40.0];
                        assert!(!inside(to_ground(w) + *a - *b), "{a} and {b}");
                    }
                }
            }
        }
    }
}
