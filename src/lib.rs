#![recursion_limit = "512"]

mod address;
pub mod app;
mod client;
#[cfg(any(feature = "hydrate", test))]
mod dossier;
mod guide;
pub mod i18n;
mod ladder;
mod mentions;
mod mixer;
#[cfg(any(feature = "hydrate", test))]
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
mod motion;
mod pages;
mod papers;
mod plan;
#[cfg(feature = "hydrate")]
mod shared;
pub mod sheet;
mod sorter;
#[cfg(feature = "hydrate")]
mod stage;
mod story;
mod versus;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_islands();
}
