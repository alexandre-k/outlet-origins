//! Tension scores between pairs of countries: a judgment, kept apart from the outlets.

use crate::codes::static_code;
use std::sync::OnceLock;

const HEADER: &[&str] = &[
    "country_a",
    "country_b",
    "geopolitics",
    "economy",
    "society",
    "culture",
    "reviewed",
    "why",
];

/// One row of `data/country_tensions.tsv`. Scores run from 0 (no tension) to 3
/// (open conflict or rivalry).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tension {
    /// ISO 3166-1 alpha-2 code, or `EU` for the European Union as a whole.
    pub country_a: String,
    pub country_b: String,
    pub geopolitics: u8,
    pub economy: u8,
    pub society: u8,
    pub culture: u8,
    /// When someone last looked at this row, as `YYYY-MM-DD`.
    pub reviewed: String,
    pub why: String,
}

impl Tension {
    /// The other country of the pair, when `country` is one of the two.
    pub fn other(&self, country: &str) -> Option<&str> {
        if self.country_a == country {
            Some(&self.country_b)
        } else if self.country_b == country {
            Some(&self.country_a)
        } else {
            None
        }
    }
}

/// Read a file in the format of `data/country_tensions.tsv`.
///
/// # Errors
///
/// One message for each line that could not be read.
pub fn parse_tensions(text: &str) -> Result<Vec<Tension>, Vec<String>> {
    let known = |c: &str| c == "EU" || static_code(c).is_some();
    let mut out = vec![];
    let mut problems = vec![];
    for (n, f) in crate::rows(text, HEADER)? {
        let scores: Vec<u8> = f[2..6]
            .iter()
            .filter_map(|s| s.parse().ok())
            .filter(|s| *s <= 3)
            .collect();
        if !known(f[0]) || !known(f[1]) || f[0] == f[1] {
            problems.push(format!("line {n}: needs two different country codes"));
        } else if let [geopolitics, economy, society, culture] = scores[..] {
            out.push(Tension {
                country_a: f[0].to_string(),
                country_b: f[1].to_string(),
                geopolitics,
                economy,
                society,
                culture,
                reviewed: f[6].to_string(),
                why: f[7].to_string(),
            });
        } else {
            problems.push(format!("line {n}: scores must be 0 to 3"));
        }
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}

/// The built-in scores, in the order of the file.
pub fn tensions() -> &'static [Tension] {
    static T: OnceLock<Vec<Tension>> = OnceLock::new();
    T.get_or_init(|| {
        parse_tensions(crate::TENSIONS_TSV).expect("the built-in scores are checked by the tests")
    })
}

/// Every pair that `country` is part of.
pub fn tensions_of(country: &str) -> impl Iterator<Item = &'static Tension> {
    tensions()
        .iter()
        .filter(move |t| t.other(country).is_some())
}

/// The scores for two countries, in either order.
pub fn tension(a: &str, b: &str) -> Option<&'static Tension> {
    tensions().iter().find(|t| t.other(a) == Some(b))
}
