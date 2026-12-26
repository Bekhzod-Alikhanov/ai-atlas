#![recursion_limit = "512"]

#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
mod address;
pub mod app;
mod client;
#[cfg(any(feature = "hydrate", test))]
mod dossier;
pub mod i18n;
mod lab;
#[cfg(any(feature = "hydrate", test))]
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
mod motion;
mod plan;
mod shared;
#[cfg(feature = "hydrate")]
mod smith;
#[cfg(feature = "hydrate")]
mod stage;
mod story;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_islands();
}
