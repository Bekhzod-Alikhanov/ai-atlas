//! Files and the clipboard. On the server the same calls do nothing.

use leptos::prelude::*;

#[cfg(not(feature = "hydrate"))]
mod imp {
    use super::*;
    pub fn hand_over(_: usize, _: impl Fn(bool) + 'static) {}
    pub fn copy_text(_: &'static str, _: RwSignal<Option<bool>>) {}
}

#[cfg(feature = "hydrate")]
mod imp {
    use super::*;
    use crate::dossier::{self, Order};
    use std::time::Duration;
    use wasm_bindgen::JsCast;

    /// Writes the dossier of a country and hands it to the browser as a file.
    pub fn hand_over(who: usize, done: impl Fn(bool) + 'static) {
        let now = js_sys::Date::new_0();
        let date = (now.get_full_year() as u16, now.get_month() as u8 + 1, now.get_date() as u8);
        leptos::task::spawn_local(async move {
            let saved = match write_dossier(Order { who, date }).await {
                Ok(file) => save(&file, &dossier::file_name(who)).is_ok(),
                Err(_) => false,
            };
            done(saved);
        });
    }

    /// Puts the text of an element into the clipboard and says for a moment whether it worked.
    pub fn copy_text(from: &'static str, said: RwSignal<Option<bool>>) {
        let text = document().query_selector(from).ok().flatten().and_then(|e| e.text_content()).unwrap_or_default();
        let promise = window().navigator().clipboard().write_text(&text);
        leptos::task::spawn_local(async move {
            said.set(Some(wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()));
            let _ = set_timeout(move || said.set(None), Duration::from_secs(4));
        });
    }

    #[lazy(fallible)]
    async fn write_dossier(order: Order) -> Result<Vec<u8>, crate::stage::BootError> {
        Ok(dossier::make(&order))
    }

    fn save(file: &[u8], name: &str) -> Result<(), wasm_bindgen::JsValue> {
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(file));
        let kind = web_sys::BlobPropertyBag::new();
        kind.set_type("application/pdf");
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &kind)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        let link: web_sys::HtmlAnchorElement = document().create_element("a")?.unchecked_into();
        link.set_href(&url);
        link.set_download(name);
        link.click();
        // The browser needs the address a little longer than the click lasts.
        let _ = set_timeout(
            move || {
                let _ = web_sys::Url::revoke_object_url(&url);
            },
            Duration::from_secs(20),
        );
        Ok(())
    }
}

pub use imp::*;
