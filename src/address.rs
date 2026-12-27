//! The address of the page of weights: a country and a mix. Unknown words are ignored, so a damaged link still opens.

use atlas_core::{OFFICIAL, Weights, countries, normalise, search, slug};

/// The same mix, as far as a person can tell.
pub fn same(a: Weights, b: Weights) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 5e-4)
}

/// Without zeros at the end.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
fn number(v: f64) -> String {
    let t = format!("{v:.1}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub fn to_query(who: usize, w: Weights) -> String {
    let mut out = Vec::new();
    if who != 0 {
        out.push(format!("c={}", slug(countries()[who].name)));
    }
    if !same(w, OFFICIAL) {
        out.push(format!("w={}", w.map(|v| number(v * 100.0)).join("-")));
    }
    if out.is_empty() { String::new() } else { format!("?{}", out.join("&")) }
}

#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub fn from_query(query: &str) -> (Option<usize>, Option<Weights>) {
    let get = |name: &str| {
        query
            .trim_start_matches('?')
            .split('&')
            .filter_map(|t| t.split_once('='))
            .find(|(k, _)| *k == name)
            .map(|t| t.1)
    };
    (get("c").and_then(|c| search(&c.replace('-', " "))), get("w").and_then(weights))
}

/// `65-27.5-7.5`, in percent.
fn weights(text: &str) -> Option<Weights> {
    let v: Vec<f64> = text.split('-').filter_map(|t| t.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
    let w: Weights = v.try_into().ok()?;
    ((w.iter().sum::<f64>() - 100.0).abs() < 1.0).then(|| normalise(w))
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::find;

    #[test]
    fn addresses_can_be_read_by_people() {
        let uz = find("Uzbekistan").unwrap();
        assert_eq!(to_query(0, OFFICIAL), "");
        assert_eq!(to_query(uz, OFFICIAL), "?c=uzbekistan");
        assert_eq!(to_query(uz, [0.65, 0.275, 0.075]), "?c=uzbekistan&w=65-27.5-7.5");
        assert_eq!(to_query(0, [1.0, 0.0, 0.0]), "?w=100-0-0");
    }

    #[test]
    fn every_address_leads_back() {
        for who in 0..countries().len() {
            let w = [0.2, 0.5, 0.3];
            let (c, m) = from_query(&to_query(who, w));
            assert_eq!(c, (who != 0).then_some(who));
            assert!(same(m.unwrap(), w));
        }
    }

    #[test]
    fn damaged_links_open_the_page() {
        assert_eq!(from_query("?fbclid=1&w=a-b-c"), (None, None));
        assert_eq!(from_query("?w=90-90-90&c="), (None, None));
        assert_eq!(from_query("?w=50-50"), (None, None));
    }
}
