//! A line of a chart: a name, a scale with marks on it, a number. Regions, stories and comparisons are made of these.

use leptos::prelude::*;

/// Everything is a share of the scale from 0 to 100.
#[derive(Debug, Clone, Default)]
pub struct Lane {
    pub name: String,
    pub link: Option<String>,
    /// Class of the mark and its place. The stylesheet knows `own`, `was`, `world`, `near` and the four of a comparison.
    pub marks: Vec<(&'static str, f64)>,
    /// A thick line between two marks that belong together.
    pub bar: Option<(f64, f64)>,
    pub value: String,
    pub extra: String,
}

impl Lane {
    pub fn view(self) -> impl IntoView + use<> {
        let name = match self.link {
            Some(link) => view! { <a href=link>{self.name}</a> }.into_any(),
            None => view! { <span>{self.name}</span> }.into_any(),
        };
        view! {
            <li class="lane">
                {name}
                <div class="line" aria-hidden="true">
                    {self.bar.map(|(a, b)| view! { <i class="bar" style=format!("--lo:{:.2}%;--hi:{:.2}%", a.min(b), a.max(b))></i> })}
                    {self.marks.into_iter().map(|(class, at)| view! { <i class=class style=format!("--at:{at:.2}%")></i> }).collect_view()}
                </div>
                <b>{self.value}</b>
                <small>{self.extra}</small>
            </li>
        }
    }
}

/// A rank as a place on the scale: the last on the left, the first on the right, so further right is better everywhere.
pub fn rank_place(rank: u16) -> f64 {
    100.0 * f64::from(196 - rank.min(196)) / 195.0
}
