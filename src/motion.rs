//! Which country stands on the stage and how it melts into the next one. No browser, so it can be tested.

use atlas_core::{Country, Subject};

/// How long one country melts into another.
pub const MELT_MS: f64 = 2200.0;

/// What stands on the stage in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    pub old: Subject,
    pub new: Subject,
    pub melt: f32,
    /// A melt has begun in this frame.
    pub begun: bool,
    /// Something is still on its way.
    pub moving: bool,
}

#[derive(Debug, Default)]
pub struct Motion {
    /// Country on screen and, while one melts into another, the next one.
    who: Option<usize>,
    next: Option<usize>,
    from: Option<f64>,
}

impl Motion {
    /// `still`: jump instead of moving.
    pub fn step(&mut self, all: &[Country], ms: f64, wish: usize, still: bool) -> Shot {
        let who = *self.who.get_or_insert(wish);
        let mut begun = false;
        if wish != self.next.unwrap_or(who) {
            if self.from.is_some_and(|s| ms - s > MELT_MS * 0.5) {
                // A change of mind in the middle continues from the nearer country.
                self.who = self.next;
            }
            self.next = Some(wish);
            self.from = Some(ms);
            begun = true;
        }
        let mut melt = self.from.map_or(0.0, |s| ((ms - s) / MELT_MS).clamp(0.0, 1.0) as f32);
        if melt >= 1.0 || (still && self.next.is_some()) {
            self.who = self.next.take();
            self.from = None;
            melt = 0.0;
        }
        let who = self.who.unwrap_or(who);
        let subject = |id: usize| Subject { id, poles: all[id].poles };
        Shot { old: subject(who), new: subject(self.next.unwrap_or(who)), melt, begun, moving: self.next.is_some() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::countries;

    /// An impatient hand: any order of countries ends at the last wish, and the loop comes to rest.
    #[test]
    fn the_last_wish_wins() {
        let mut seed = 7u64;
        let mut random = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % n
        };
        for _ in 0..400 {
            let (mut m, mut ms, mut wish) = (Motion::default(), 0.0, 0);
            let mut last = None;
            for _ in 0..2 + random(6) {
                wish = random(196);
                let (end, still) = (ms + [5.0, 60.0, 400.0, 1500.0, 2700.0][random(5)], random(12) == 0);
                while ms < end {
                    ms += 11.1;
                    last = Some(m.step(countries(), ms, wish, still));
                }
            }
            for _ in 0..500 {
                ms += 11.1;
                last = Some(m.step(countries(), ms, wish, false));
            }
            let shot = last.unwrap();
            assert!(!shot.moving && shot.new.id == wish && shot.old == shot.new);
        }
    }
}
