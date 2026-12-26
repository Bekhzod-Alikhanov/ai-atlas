//! What the page tells the 3D stage. The stage lives in its own lazy chunk,
//! so nothing here may mention the renderer.

use std::cell::{Cell, RefCell};
use terraces_core::Weights;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Relief,
    Above,
    Leaders,
}

impl View {
    pub const ALL: [View; 3] = [View::Relief, View::Above, View::Leaders];

    pub fn name(self) -> &'static str {
        match self {
            View::Relief => "relief",
            View::Above => "above",
            View::Leaders => "leaders",
        }
    }
}

/// What a story step shows on every relief.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tale {
    pub weights: Weights,
    pub corner: Option<usize>,
    pub raise: bool,
}

#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub who: usize,
    pub rim: Weights,
    pub t: f64,
    pub view: View,
    /// Scores of the three poles after a reform. `None` for the published country.
    pub reform: Option<[f64; 3]>,
    /// The pole that is being raised; the camera turns to it.
    pub focus: Option<usize>,
    /// The country to catch up with. Its relief stands over this one as glass.
    pub goal: Option<usize>,
    /// Show the walk over the weights.
    pub walk: bool,
    /// A story step with several countries instead of one.
    pub tale: Option<Tale>,
    /// Jump instead of moving.
    pub still: bool,
}

/// Called with the weights under the pointer.
pub type OnPick = Box<dyn Fn(Weights)>;

#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
#[derive(Default)]
pub struct Shared {
    target: Cell<Option<Target>>,
    pub wake: RefCell<Option<Box<dyn Fn()>>>,
    pub picked: RefCell<Option<OnPick>>,
    /// The reader has laid a hand on the relief.
    pub touched: RefCell<Option<Box<dyn Fn()>>>,
}

#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
impl Shared {
    pub fn set(&self, t: Target) {
        self.target.set(Some(t));
        if let Some(f) = &*self.wake.borrow() {
            f();
        }
    }

    pub fn target(&self) -> Option<Target> {
        self.target.get()
    }

    pub fn touch(&self) {
        if let Some(f) = &*self.touched.borrow() {
            f();
        }
    }

    pub fn pick(&self, w: Weights) {
        if let Some(f) = &*self.picked.borrow() {
            f(w);
        }
    }
}
