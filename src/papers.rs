//! Things to take along: the dossier and the citation.

use crate::client;
use leptos::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Pdf {
    Idle,
    Writing,
    Failed,
}

#[island(lazy)]
pub fn Papers(who: usize) -> impl IntoView {
    let pdf = RwSignal::new(Pdf::Idle);
    let write = move |_| {
        if pdf.get_untracked() != Pdf::Writing {
            pdf.set(Pdf::Writing);
            client::hand_over(who, move |ok| pdf.set(if ok { Pdf::Idle } else { Pdf::Failed }));
        }
    };
    view! {
        <button type="button" class="dossier" aria-busy=move || (pdf.get() == Pdf::Writing).to_string() on:click=write>
            {move || match pdf.get() {
                Pdf::Idle => "Dossier, PDF",
                Pdf::Writing => "Writing the dossier",
                Pdf::Failed => "The dossier did not load. Try again",
            }}
        </button>
    }
}

/// Copies the text of `#citation` on the same page.
#[island(lazy)]
pub fn Cite() -> impl IntoView {
    let copied = RwSignal::new(None::<bool>);
    view! {
        <button type="button" class="cite" on:click=move |_| client::copy_text("#citation", copied)>
            {move || match copied.get() {
                None => "Copy the citation",
                Some(true) => "Citation copied",
                Some(false) => "Select the text below and copy it",
            }}
        </button>
    }
}
