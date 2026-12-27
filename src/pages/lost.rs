//! `404.html`: an address that leads nowhere. The search helps on.

use super::{Foot, Head, Names, Top};
use crate::guide::Guide;
use leptos::prelude::*;

#[component]
pub fn Lost() -> impl IntoView {
    view! {
        <Head title="No such room. AI Readiness Atlas" about="This address leads nowhere. The atlas has a room for each of 196 governments and nine regions."/>
        <div class="room" data-region="4">
            <Top/>
            <main id="main">
                <header class="entry">
                    <div>
                        <p class="where">"Page not found"</p>
                        <h1 class="long" style="--word:5">"There is no such room"</h1>
                        <p class="big">"The address may have a typing mistake. The atlas has a room for each of 196 governments and nine regions."</p>
                        <div class="take">
                            <a href="/">"To the first hall"</a>
                            <a href="/regions">"Nine regions"</a>
                            <a href="/data">"All governments"</a>
                        </div>
                    </div>
                    <Guide museum=false/>
                </header>
            </main>
            <Foot/>
            <Names/>
        </div>
    }
}
