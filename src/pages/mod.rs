//! Pages of the atlas. Everything here is written into HTML when the site is built.

pub mod central_asia;
pub mod compare;
pub mod country;
pub mod data;
pub mod lane;
pub mod lost;
pub mod region;
pub mod weights;
pub mod world;

use atlas_core::{REGIONS, countries};
use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};

pub const SITE: &str = "AI Readiness Atlas";
pub const SITE_URL: &str = "https://ai-atlas-one-silk.vercel.app";
pub const REPORT: &str = "https://oxfordinsights.com/ai-readiness/government-ai-readiness-index-2026/";
pub const LICENCE: &str = "https://creativecommons.org/licenses/by-sa/4.0/";

/// Pillars in the order of the tables, each with the question it answers.
pub const PILLARS: [(&str, &str); 6] = [
    ("Policy capacity", "Is there a plan, with money and people behind it?"),
    ("AI infrastructure", "Are there computers, networks and good data?"),
    ("Governance", "Are there clear rules that protect people?"),
    ("Public sector adoption", "Does the government use digital tools and AI itself?"),
    ("Development & diffusion", "Are there AI companies, skills and users?"),
    ("Resilience", "Can society handle the shocks and the risks?"),
];

pub use crate::i18n::ordinal;

pub fn count_word(n: usize) -> &'static str {
    ["none", "one", "two", "three", "four", "five", "six"][n.min(6)]
}

/// The name of a pillar inside a sentence.
pub fn low(name: &str) -> String {
    if name.starts_with("AI") { name.to_string() } else { name[..1].to_lowercase() + &name[1..] }
}

/// Countries that take an article inside a sentence.
const ARTICLE: [&str; 17] = [
    "United States",
    "United Kingdom",
    "United Arab Emirates",
    "Netherlands",
    "Philippines",
    "Bahamas",
    "Gambia",
    "Maldives",
    "Marshall Islands",
    "Solomon Islands",
    "Comoros",
    "Seychelles",
    "Central African Republic",
    "Dominican Republic",
    "DR Congo",
    "Congo",
    "State of Palestine",
];

pub fn the(name: &str) -> String {
    if ARTICLE.contains(&name) { format!("the {name}") } else { name.to_string() }
}

/// Six signs for the six pillars, the same on every page.
#[component]
pub fn Sign(k: usize) -> impl IntoView {
    const DRAWN: [&str; 6] = [
        // a paper with a tick, a chip, scales, a house with columns, a sprout, a shield
        "M7 4h12l6 6v18H7zM19 4v6h6M11.5 18l3.5 3.5 6-7",
        "M9 9h14v14H9zM13.5 13.5h5v5h-5zM12 9V4M20 9V4M12 28v-5M20 28v-5M9 12H4M9 20H4M28 12h-5M28 20h-5",
        "M16 4v23M10 27.5h12M7 9h18M7 9l-4 9.5h8zM25 9l-4 9.5h8z",
        "M4 12.5L16 5l12 7.5zM8 13v10M13.3 13v10M18.7 13v10M24 13v10M4 27h24M6 23h20",
        "M16 28V15M16 19c0-6-4.5-8-11-8 0 6 4.5 8 11 8zM16 15c0-6 4.5-10 11-10 0 6-4.5 10-11 10z",
        "M16 4l11 4v8c0 7-5 10.5-11 12.5C10 26.5 5 23 5 16V8zM11 16l3.7 3.7L21.5 12",
    ];
    view! { <svg class="sign" viewBox="0 0 32 32" aria-hidden="true"><path d=DRAWN[k]></path></svg> }
}

/// Head of a page in the look of the atlas.
#[component]
pub fn Head(#[prop(into)] title: String, #[prop(into)] about: String) -> impl IntoView {
    view! {
        <Title text=title/>
        <Meta name="description" content=about/>
        <Link rel="preload" href="/fonts/commissioner-latin.woff2" as_="font" type_="font/woff2" crossorigin="anonymous"/>
        <Link rel="preload" href="/fonts/piazzolla-latin.woff2" as_="font" type_="font/woff2" crossorigin="anonymous"/>
        <Link rel="stylesheet" href="/pkg/atlas.css"/>
    }
}

/// The first line of a page. `here` is the address of the page itself, if it stands in the line.
#[component]
pub fn Top(#[prop(optional)] here: &'static str) -> impl IntoView {
    let links =
        [("/", "World"), ("/regions", "Regions"), ("/compare", "Compare"), ("/data", "Data"), ("/weights", "Weights")];
    view! {
        <a class="skip" href="#main">"Skip to the content"</a>
        <header class="top">
            <a class="name" href="/">{SITE}</a>
            <nav aria-label="Main">
                {links.map(|(to, name)| view! { <a href=to aria-current=(to == here).then_some("page")>{name}</a> }).collect_view()}
            </nav>
        </header>
    }
}

#[component]
pub fn Foot() -> impl IntoView {
    view! {
        <footer class="foot">
            <p>
                "Data: Oxford Insights, " <a href=REPORT>"Government AI Readiness Index 2026"</a> ", "
                <a href=LICENCE>"CC BY-SA 4.0"</a>
                ", transformed by us. Weights: Framework and Methodology Report 2026, PDF page 19. Oxford Insights has not endorsed this site."
            </p>
            <p>
                "Overall scores, averages and ranges are our calculation from the published pillar scores. It repeats 192 of 196 published ranks, the other four differ by one place."
            </p>
        </footer>
    }
}

/// Names for the search field, in the order of the alphabet.
#[component]
pub fn Names() -> impl IntoView {
    let mut names: Vec<&str> = countries().iter().map(|c| c.name).collect();
    names.sort_unstable();
    view! { <datalist id="names">{names.into_iter().map(|n| view! { <option value=n></option> }).collect_view()}</datalist> }
}

/// "policy capacity, governance and resilience"
pub fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// Paint of each region and the colour that reads on it. The stylesheet has the same.
#[cfg_attr(not(any(feature = "hydrate", test)), allow(dead_code))]
pub const PAINTS: [[u32; 2]; REGIONS.len()] = [
    [0xd9a02b, 0x141414],
    [0x2c3f94, 0xffffff],
    [0xdb93a8, 0x141414],
    [0xb24a2e, 0xffffff],
    [0xcfc4ae, 0x141414],
    [0x5ba9db, 0x141414],
    [0x2f6e4c, 0xffffff],
    [0x5a2f63, 0xffffff],
    [0xa7ac3e, 0x141414],
];

/// Short names of the regions for narrow screens.
pub const SHORT: [&str; REGIONS.len()] = [
    "North America",
    "Western Europe",
    "Eastern Europe",
    "East Asia",
    "Middle East, N. Africa",
    "South and Central Asia",
    "Latin America, Caribbean",
    "Sub-Saharan Africa",
    "Pacific",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paints_are_those_of_the_stylesheet() {
        let css = include_str!("../../style/main.css");
        for (r, [paint, text]) in PAINTS.iter().enumerate() {
            let text = if *text == 0xffffff { "#fff".to_string() } else { format!("#{text:06x}") };
            let line = format!("[data-region=\"{r}\"] {{ --paint: #{paint:06x}; --text: {text}; }}");
            assert!(css.contains(&line), "{line}");
        }
    }

    #[test]
    fn articles_belong_to_countries_of_the_table() {
        assert!(ARTICLE.iter().all(|n| atlas_core::find(n).is_some()));
        assert_eq!(the("Netherlands"), "the Netherlands");
        assert_eq!(the("Kenya"), "Kenya");
        assert_eq!(low("Policy capacity"), "policy capacity");
        assert_eq!(low("AI infrastructure"), "AI infrastructure");
    }
}
