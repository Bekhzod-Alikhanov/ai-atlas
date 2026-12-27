//! For the curious: what other weights would do, and the relief of ranks over all of them.

use super::{Foot, Head, Names, Top, count_word, ordinal};
use crate::i18n::percent;
use crate::mixer::Mixer;
use crate::plan;
use atlas_core::{countries, region_of, slug};
use leptos::prelude::*;

#[component]
pub fn Weights() -> impl IntoView {
    let all = countries();
    let firsts = plan::first_places(all);
    let count = count_word(firsts.len());
    let title = count[..1].to_uppercase() + &count[1..];
    view! {
        <Head
            title="What if the weights were different? AI Readiness Atlas"
            about="Change the weights of the Government AI Readiness Index 2026 and see how the rank of any government moves."
        />
        <div class="room" data-region=region_of(0)>
            <Top here="/weights"/>
            <main id="main">
                <Mixer/>
                <section id="first">
                    <h2>{format!("{title} governments could ever be first")}</h2>
                    <p class="lead">"The same triangle, coloured by who would lead. Nobody else reaches the top under any mix."</p>
                    <div class="first">
                        <svg viewBox=plan::VIEW_BOX role="img" aria-label="Who is first under which mix">
                            {firsts
                                .iter()
                                .enumerate()
                                .map(|(n, (i, d, (x, y), _))| {
                                    view! {
                                        <path class=format!("part{n}") d=d.clone()/>
                                        <text x=*x y=*y>{all[*i].name}</text>
                                    }
                                })
                                .collect_view()}
                        </svg>
                        <ul class="like">
                            {firsts
                                .iter()
                                .map(|(i, _, _, share)| {
                                    let c = &all[*i];
                                    view! {
                                        <li>
                                            <a href=format!("/country/{}", slug(c.name))>{c.name}</a>
                                            <span>{format!("First on {} of the triangle. Published rank: {}.", percent(*share), ordinal(c.published_rank))}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>
                    <div class="plaque">
                        <small>"Our calculation. A share of the triangle is not a probability: nobody draws weights by lot."</small>
                    </div>
                </section>
                <section id="limits">
                    <h2>"What this is not"</h2>
                    <ul class="facts">
                        <li>"It is an experiment with weights, not a forecast and not a position of Oxford Insights."</li>
                        <li>"\u{201c}As in 2025\u{201d} moves only the weights between the groups. The scores stay those of 2026, so it does not give the ranks of 2025."</li>
                        <li>"The scores are printed with two digits. Governments that stand very close can change places by rounding alone."</li>
                    </ul>
                </section>
            </main>
            <Foot/>
            <Names/>
        </div>
    }
}
