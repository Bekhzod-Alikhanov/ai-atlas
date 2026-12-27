//! On which pages the 2026 report names a country. Made by `tools/mentions.py`.

const INDEX: &str = include_str!("../data/processed/mentions-2026.tsv");

pub fn pages(name: &str) -> Vec<u16> {
    INDEX
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .find(|(n, _)| *n == name)
        .map(|(_, pages)| pages.split(',').filter_map(|p| p.parse().ok()).collect())
        .unwrap_or_default()
}

/// `4, 14–16, 18`
pub fn ranges(pages: &[u16]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < pages.len() {
        let mut j = i;
        while j + 1 < pages.len() && pages[j + 1] == pages[j] + 1 {
            j += 1;
        }
        // Two pages in a row read better as two numbers.
        if j - i >= 2 {
            out.push(format!("{}\u{2013}{}", pages[i], pages[j]));
        } else {
            out.extend(pages[i..=j].iter().map(u16::to_string));
        }
        i = j + 1;
    }
    out.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::countries;

    #[test]
    fn pages_are_written_as_ranges() {
        assert_eq!(ranges(&[78, 79, 80]), "78\u{2013}80");
        assert_eq!(ranges(&[4, 14, 15, 16, 18]), "4, 14\u{2013}16, 18");
        assert_eq!(ranges(&[79, 80]), "79, 80");
        assert_eq!(pages("Uzbekistan"), [78, 79, 80]);
        assert!(pages("Italy").is_empty());
        assert!(countries().iter().all(|c| INDEX.contains(&format!("\n{}\t", c.name))), "every country has a line");
    }
}
