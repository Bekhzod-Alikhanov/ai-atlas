//! Numbers in words. The atlas speaks English; a new language starts here.

pub const LANG: &str = "en";

/// 1st, 2nd, 3rd, 4th, 11th.
pub fn ordinal(n: u16) -> String {
    let end = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

/// Shares below one percent stay visible, and only the whole is called 100%.
pub fn percent(v: f64) -> String {
    match v * 100.0 {
        p if p > 0.0 && p < 0.5 => "<1%".to_string(),
        p if (99.5..100.0 - 1e-9).contains(&p) => ">99%".to_string(),
        p => format!("{p:.0}%"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_ordinals() {
        let got = [1, 2, 3, 4, 11, 12, 13, 21, 52, 101, 111, 113].map(ordinal);
        assert_eq!(
            got,
            ["1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "52nd", "101st", "111th", "113th"]
        );
    }

    #[test]
    fn percent_never_overstates() {
        let got = [0.0, 0.001, 0.997, 1.0, 0.549].map(percent);
        assert_eq!(got, ["0%", "<1%", ">99%", "100%", "55%"]);
    }
}
