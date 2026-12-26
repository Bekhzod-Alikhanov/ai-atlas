//! Which country stands on the stage and how it changes into the next one. No browser, so it can be tested.

use terraces_core::{Country, Subject};

/// How long one country melts into another.
pub const MELT_MS: f64 = 2600.0;

/// What the page asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wish {
    pub who: usize,
    /// Scores of the three poles after a reform.
    pub reform: Option<[f64; 3]>,
    /// Jump instead of moving.
    pub still: bool,
}

/// What stands on the stage in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    pub old: Subject,
    pub new: Subject,
    pub melt: f32,
    /// The new sheets of a reform are painted.
    pub gain: bool,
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
    /// Scores of the country on screen right now, on their way to the reform.
    poles: [f64; 3],
    melt_from: Option<f64>,
}

impl Motion {
    /// Puts a country on the stage at once.
    pub fn jump(&mut self, all: &[Country], who: usize) {
        *self = Self { who: Some(who), next: None, poles: all[who].poles, melt_from: None };
    }

    pub fn melting(&self) -> bool {
        self.next.is_some()
    }

    /// The country as it stands now.
    pub fn subject(&self) -> Option<Subject> {
        self.who.map(|id| Subject { id, poles: self.poles })
    }

    pub fn step(&mut self, all: &[Country], ms: f64, dt: f64, wish: &Wish) -> Shot {
        if self.who.is_none() {
            self.jump(all, wish.who);
        }
        let who = self.who.unwrap_or(wish.who);
        // A reform moves the scores, and the terraces slide with them.
        let home = all[who].poles;
        let aim = if wish.who == who { wish.reform.unwrap_or(home) } else { home };
        let k = if wish.still { 1.0 } else { 1.0 - (-dt * 9.0).exp() };
        for (p, to) in self.poles.iter_mut().zip(aim) {
            *p += (to - *p) * k;
        }
        if self.poles.iter().zip(aim).all(|(p, to)| (p - to).abs() < 0.03) {
            self.poles = aim;
        }
        // Another country starts to rise only after the reform has sunk back.
        let mut begun = false;
        if wish.who != self.next.unwrap_or(who) && self.poles == home {
            if self.melt_from.is_some_and(|s| ms - s > MELT_MS * 0.5) {
                // A change of mind in the middle continues from the nearer country.
                self.who = self.next;
            }
            self.next = Some(wish.who);
            self.melt_from = Some(ms);
            begun = true;
        }
        let mut melt = self.melt_from.map_or(0.0, |s| ((ms - s) / MELT_MS).clamp(0.0, 1.0) as f32);
        if melt >= 1.0 || (wish.still && self.next.is_some()) {
            self.who = self.next.take();
            self.melt_from = None;
            self.poles = all[self.who.unwrap_or(who)].poles;
            melt = 0.0;
        }
        let who = self.who.unwrap_or(who);
        let old = Subject { id: who, poles: all[who].poles };
        let (new, gain) = match self.next {
            Some(n) => (Subject { id: n, poles: all[n].poles }, false),
            None if self.poles != old.poles => {
                melt = 1.0;
                (Subject { id: who, poles: self.poles }, true)
            }
            None => (old, false),
        };
        // At rest only when the stage shows exactly what was asked for.
        let asked = Subject { id: wish.who, poles: wish.reform.unwrap_or(all[wish.who].poles) };
        let moving = self.next.is_some() || new != asked;
        Shot { old, new, melt, gain, begun, moving }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraces_core::{Reform, countries, find};

    /// The loop of the stage: it draws while something moves and sleeps until the next wish.
    struct Loop {
        m: Motion,
        ms: f64,
        awake: bool,
        last: Option<Shot>,
    }

    impl Loop {
        fn new() -> Self {
            Self { m: Motion::default(), ms: 0.0, awake: true, last: None }
        }

        /// A wish wakes the loop, then time passes.
        fn ask(&mut self, wish: &Wish, time: f64) {
            self.awake = true;
            let end = self.ms + time;
            while self.ms < end {
                self.ms += 11.1;
                if self.awake {
                    let shot = self.m.step(countries(), self.ms, 0.0111, wish);
                    self.awake = shot.moving;
                    self.last = Some(shot);
                }
            }
        }

        fn rests_at(&self, wish: &Wish) {
            let shot = self.last.unwrap();
            let want = Subject { id: wish.who, poles: wish.reform.unwrap_or(countries()[wish.who].poles) };
            assert!(!self.awake, "the loop has come to rest");
            assert_eq!(shot.new, want, "the stage shows what the page says");
        }
    }

    fn raised(name: &str, k: usize, to: f64) -> Option<[f64; 3]> {
        Some(Reform::none(find(name).unwrap()).raise(k, to).subject().poles)
    }

    #[test]
    fn a_reform_asked_during_a_melt_is_not_lost() {
        let mut l = Loop::new();
        l.ask(&Wish { who: find("United States").unwrap(), reform: None, still: false }, 500.0);
        let who = find("Uzbekistan").unwrap();
        l.ask(&Wish { who, reform: None, still: false }, 150.0);
        let wish = Wish { who, reform: raised("Uzbekistan", 1, 60.0), still: false };
        l.ask(&wish, 9000.0);
        l.rests_at(&wish);
    }

    /// An impatient hand: any order of countries and reforms ends at the last wish.
    #[test]
    fn the_last_wish_wins() {
        let mut seed = 7u64;
        let mut random = |n: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % n
        };
        let names = ["United States", "France", "Uzbekistan", "Eritrea"];
        for _ in 0..400 {
            let mut l = Loop::new();
            let mut wish = Wish { who: 0, reform: None, still: false };
            for _ in 0..2 + random(6) {
                let name = names[random(4)];
                let reform = if random(2) == 0 { None } else { raised(name, random(6), 40.0 + random(61) as f64) };
                wish = Wish { who: find(name).unwrap(), reform, still: random(12) == 0 };
                l.ask(&wish, [5.0, 60.0, 400.0, 1500.0, 2700.0][random(5)]);
            }
            wish.still = false;
            l.ask(&wish, 12_000.0);
            l.rests_at(&wish);
        }
    }
}
