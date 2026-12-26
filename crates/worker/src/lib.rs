//! Cuts the relief of a reformed country beside the page, in a Web Worker,
//! so that moving a scale never waits for geometry. `public/worker.js` calls these two functions.

use relief::mesh::{self, Vertex};
use std::cell::RefCell;
use terraces_core::{Subject, Terrain, countries};

thread_local! {
    /// The last relief. It stays here until the next call, so the page can copy it.
    static OUT: RefCell<Vec<Vertex>> = const { RefCell::new(Vec::new()) };
}

/// Relief of a country before and after a reform. `state`, `engine` and `resilience` are its new pole scores.
/// Returns the address of the vertices; `len` tells how many bytes there are.
#[unsafe(no_mangle)]
pub extern "C" fn build(country: u32, state: f64, engine: f64, resilience: f64) -> *const u8 {
    let all = countries();
    let id = country as usize;
    let out = if id < all.len() {
        let after = Subject { id, poles: [state, engine, resilience] };
        mesh::build(all, &Terrain::pair(all, id, after))
    } else {
        Vec::new()
    };
    OUT.with_borrow_mut(|o| {
        *o = out;
        o.as_ptr().cast()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn len() -> usize {
    OUT.with_borrow(|o| o.len() * size_of::<Vertex>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use relief::mesh;
    use terraces_core::{Reform, Terrain, countries, find};

    #[test]
    fn worker_cuts_the_same_relief() {
        let all = countries();
        let r = Reform::none(find("Uzbekistan").unwrap()).raise(1, 63.0);
        let [s, e, c] = r.subject().poles;
        let at = build(r.id as u32, s, e, c);
        let bytes = unsafe { std::slice::from_raw_parts(at, len()) };
        let want = mesh::build(all, &Terrain::pair(all, r.id, r.subject()));
        assert!(!want.is_empty());
        assert_eq!(bytes, bytemuck::cast_slice::<_, u8>(&want));
    }

    #[test]
    fn unknown_country_gives_nothing() {
        build(9999, 1.0, 1.0, 1.0);
        assert_eq!(len(), 0);
    }
}
