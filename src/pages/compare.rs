//! `/compare?c=uzbekistan,kazakhstan`: up to four governments side by side.

use super::{Foot, Head, Names, Top};
use crate::versus::{Versus, usual};
use atlas_core::region_of;
use leptos::prelude::*;

#[component]
pub fn Compare() -> impl IntoView {
    view! {
        <Head
            title="Compare governments. AI Readiness Atlas"
            about="Put up to four governments side by side: overall score and six pillars of the Government AI Readiness Index 2026."
        />
        <div class="room" data-region=region_of(usual()[0])>
            <Top here="/compare"/>
            <main id="main">
                <Versus/>
            </main>
            <Foot/>
            <Names/>
        </div>
    }
}
