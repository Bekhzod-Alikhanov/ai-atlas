//! What the page tells the 3D stage. The stage lives in its own lazy chunk,
//! so nothing here may mention the renderer.

use atlas_core::Weights;
use std::cell::{Cell, RefCell};

#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub who: usize,
    /// The way from the published weights to the chosen ones: its end on the rim and how far along it.
    pub rim: Weights,
    pub t: f64,
    /// Paint of the wall and the colour that reads on it.
    pub wall: [u32; 2],
    /// The relief stands. Otherwise the flat map of the page is shown.
    pub up: bool,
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

    pub fn pick(&self, w: Weights) {
        if let Some(f) = &*self.picked.borrow() {
            f(w);
        }
    }
}
