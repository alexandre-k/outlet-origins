//! Which country a news outlet is from, and how tense two countries are on a topic.
//!
//! The data is two TSV files, built into the crate:
//!
//! - [`OUTLETS_TSV`]: about 1,500 outlets with their country of origin.
//! - [`TENSIONS_TSV`]: tension scores for pairs of countries. These are a judgment,
//!   not a measurement, so nothing in the outlet lookups uses them.
//!
//! Countries are ISO 3166-1 alpha-2 codes. METHODOLOGY.md says how they are chosen.
//!
//! ```
//! assert_eq!(outlet_origins::country_of("www.lemonde.fr"), Some("FR"));
//! assert_eq!(outlet_origins::country_of("news.tvb.com"), Some("HK"));
//! assert_eq!(outlet_origins::country_of("someblog.com"), None);
//! ```

mod codes;
mod origins;
mod tensions;

pub use codes::is_country_code;
pub use origins::{Origins, Outlet, country_from_ending, country_of, origins, outlets};
pub use tensions::{Tension, parse_tensions, tension, tensions, tensions_of};

/// `data/outlets.tsv`, as published.
pub const OUTLETS_TSV: &str = include_str!("../data/outlets.tsv");
/// `data/country_tensions.tsv`, as published.
pub const TENSIONS_TSV: &str = include_str!("../data/country_tensions.tsv");

/// The data rows of a TSV text with their line numbers, once the header is the
/// expected one and every row has as many columns.
fn rows<'a>(text: &'a str, header: &[&str]) -> Result<Vec<(usize, Vec<&'a str>)>, Vec<String>> {
    let mut lines = text.lines().enumerate();
    let first: Vec<&str> = lines
        .next()
        .map(|(_, l)| l.split('\t').collect())
        .unwrap_or_default();
    if first != header {
        return Err(vec![format!(
            "line 1: the header must be {}",
            header.join(", ")
        )]);
    }
    let mut out = vec![];
    let mut problems = vec![];
    for (i, line) in lines {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() == header.len() {
            out.push((i + 1, f));
        } else {
            problems.push(format!(
                "line {}: expected {} columns, got {}",
                i + 1,
                header.len(),
                f.len()
            ));
        }
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
