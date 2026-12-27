//! Numbers to take along: the table as CSV. One text serves the file of all governments and the links of single pages.

use crate::pages::PILLARS;
use atlas_core::{REGIONS, countries, overall, past, rank_range, region_of, slug};
use std::fmt::Write;

/// Where the whole table lies on the site.
pub const FILE: &str = "ai-readiness-2026.csv";

/// Excel takes the letters of Côte d'Ivoire and Türkiye for something else without this mark.
const MARK: &str = "\u{feff}";

pub fn csv(who: impl IntoIterator<Item = usize>) -> String {
    let mut out = format!("{MARK}government,region,rank_2026,rank_2025,score_2026_calculated");
    for (name, _) in PILLARS {
        let _ = write!(out, ",{}", slug(name).replace('-', "_"));
    }
    out.push_str(",best_rank_any_weights_calculated,worst_rank_any_weights_calculated,pdf_page,source,licence\r\n");
    for i in who {
        let c = &countries()[i];
        let (lo, hi) = rank_range(i);
        let was = past(i).map_or(String::new(), |p| p.rank.to_string());
        let _ =
            write!(out, "\"{}\",\"{}\",{},{was},{:.2}", c.name, REGIONS[region_of(i)], c.published_rank, overall(c));
        for p in c.pillars {
            let _ = write!(out, ",{p:.2}");
        }
        let _ = write!(
            out,
            ",{lo},{hi},{},\"Oxford Insights, Government AI Readiness Index 2026\",CC BY-SA 4.0\r\n",
            c.pdf_page
        );
    }
    out
}

/// A link that holds the file itself and needs no server.
pub fn as_link(file: &str) -> String {
    file.bytes().fold(String::from("data:text/csv;charset=utf-8,"), |mut url, b| {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            url.push(char::from(b));
        } else {
            let _ = write!(url, "%{b:02X}");
        }
        url
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_core::find;

    #[test]
    fn the_link_holds_one_row_that_any_program_can_read() {
        let url = as_link(&csv(find("Côte d'Ivoire")));
        assert!(url.starts_with("data:text/csv;charset=utf-8,%EF%BB%BFgovernment%2Cregion"));
        assert!(url.contains("%22C%C3%B4te%20d%27Ivoire%22"));
        assert!(url.ends_with("CC%20BY-SA%204.0%0D%0A"));
        assert_eq!(url.matches("%0D%0A").count(), 2);
    }

    #[test]
    fn the_whole_file_has_a_row_for_every_government() {
        let file = csv(0..countries().len());
        assert_eq!(file.lines().count(), 197);
        let row = file.lines().find(|l| l.starts_with("\"Uzbekistan\"")).unwrap();
        assert!(row.starts_with(
            "\"Uzbekistan\",\"South and Central Asia\",52,62,57.03,92.00,39.77,84.81,84.13,47.39,47.74,15,80,130,"
        ));
        assert!(file.lines().find(|l| l.starts_with("\"Kosovo\"")).unwrap().contains(",113,,35.4"), "no rank of 2025");
    }
}
