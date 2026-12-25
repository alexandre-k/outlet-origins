//! Outlets and the country of a site.

use crate::codes::static_code;
use std::collections::HashMap;
use std::sync::OnceLock;

const HEADER: &[&str] = &[
    "domain", "name", "country", "scope", "language", "home", "notes",
];

/// Country-code endings that sites anywhere buy as generic ones (example.io), so a
/// name right under one says nothing of where the outlet is. Under com, org or the
/// like (example.com.co) it still names the country.
const GENERIC_ENDINGS: &[&str] = &[
    "io", "ai", "co", "tv", "me", "fm", "ly", "gg", "cc", "ws", "to", "sh", "la", "nu", "tk", "ac",
    "so", "cx", "im", "gd", "vc",
];
const SECOND_LEVEL: &[&str] = &[
    "com", "org", "net", "gov", "edu", "co", "ac", "gob", "go", "or", "ne", "info", "news",
];

/// One row of `data/outlets.tsv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outlet {
    /// Host name without `www.`. Several outlets can share one (`bbc.com`).
    pub domain: String,
    pub name: String,
    /// ISO 3166-1 alpha-2 code; `None` exactly when `scope` is set.
    pub country: Option<String>,
    /// `global`, `africa`, `latin america` or `pacific`, for an outlet that has not
    /// been given one country.
    pub scope: Option<String>,
    /// ISO 639-1 code of the outlet's language.
    pub language: Option<String>,
    /// Home page. `None` for a site known by its domain alone.
    pub home: Option<String>,
    pub notes: Option<String>,
}

/// A list of outlets with a lookup by host.
#[derive(Debug, Clone, Default)]
pub struct Origins {
    outlets: Vec<Outlet>,
    by_domain: HashMap<String, Listed>,
}

/// What the outlets of one domain say together.
#[derive(Debug, Clone, Default)]
struct Listed {
    country: Option<String>,
    /// Set when none of them has a country.
    scope: Option<String>,
}

impl Origins {
    /// Read a file in the format of `data/outlets.tsv`, for example your own edited copy.
    ///
    /// # Errors
    ///
    /// One message for each line that could not be read.
    pub fn parse(text: &str) -> Result<Origins, Vec<String>> {
        let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
        let mut out = vec![];
        let mut problems = vec![];
        for (n, f) in crate::rows(text, HEADER)? {
            let o = Outlet {
                domain: f[0].to_string(),
                name: f[1].to_string(),
                country: some(f[2]),
                scope: some(f[3]),
                language: some(f[4]),
                home: some(f[5]),
                notes: some(f[6]),
            };
            if o.domain.is_empty() || o.name.is_empty() {
                problems.push(format!("line {n}: needs a domain and a name"));
            } else if o.country.is_some() == o.scope.is_some() {
                problems.push(format!(
                    "line {n}: needs a country or a scope, and not both"
                ));
            } else if o
                .country
                .as_deref()
                .is_some_and(|c| static_code(c).is_none())
            {
                problems.push(format!(
                    "line {n}: {} is not an ISO 3166-1 alpha-2 code",
                    f[2]
                ));
            } else {
                out.push(o);
            }
        }
        if problems.is_empty() {
            Ok(Origins::new(out))
        } else {
            Err(problems)
        }
    }

    /// Build the lookup from outlets you already have.
    pub fn new(outlets: impl IntoIterator<Item = Outlet>) -> Origins {
        let outlets: Vec<Outlet> = outlets.into_iter().collect();
        // An outlet at a host's root (infobae.com/) names it over those under a path
        // (infobae.com/mexico/). Otherwise it is the country more than half of the
        // host's outlets give, and none when they disagree.
        let mut hosts: HashMap<&str, Vec<&Outlet>> = HashMap::new();
        for o in &outlets {
            hosts.entry(&o.domain).or_default().push(o);
        }
        let by_domain = hosts
            .into_iter()
            .map(|(domain, all)| {
                let root = all
                    .iter()
                    .filter(|o| o.home.as_deref().is_none_or(at_root))
                    .find_map(|o| o.country.clone());
                let given: Vec<&str> = all.iter().filter_map(|o| o.country.as_deref()).collect();
                let most = || {
                    given
                        .iter()
                        .find(|c| given.iter().filter(|x| x == c).count() * 2 > given.len())
                        .map(|c| c.to_string())
                };
                let scope = if given.is_empty() {
                    all[0].scope.clone()
                } else {
                    None
                };
                (
                    domain.to_string(),
                    Listed {
                        country: root.or_else(most),
                        scope,
                    },
                )
            })
            .collect();
        Origins { outlets, by_domain }
    }

    pub fn outlets(&self) -> &[Outlet] {
        &self.outlets
    }

    /// What the list has for a host, or for the nearest of its parent domains.
    fn listed(&self, host: &str) -> Option<&Listed> {
        let host = clean(host);
        let mut h = host.as_str();
        loop {
            if let Some(l) = self.by_domain.get(h) {
                return Some(l);
            }
            match h.split_once('.') {
                Some((_, rest)) if rest.contains('.') => h = rest,
                _ => return None,
            }
        }
    }

    /// The country the list gives for a host or one of its parent domains
    /// (`m.sohu.com` finds `sohu.com`). `None` when the list doesn't have the host,
    /// has no country for it, or has outlets there from different countries with no
    /// clear majority.
    pub fn listed_country(&self, host: &str) -> Option<&str> {
        self.listed(host)?.country.as_deref()
    }

    /// The scope of a listed host that has no country, such as `africa`.
    pub fn scope_of(&self, host: &str) -> Option<&str> {
        self.listed(host)?.scope.as_deref()
    }

    /// The country the list gives for a host, else the one its ending names (`.jp`).
    pub fn country_of(&self, host: &str) -> Option<&str> {
        self.listed_country(host)
            .or_else(|| country_from_ending(host))
    }
}

/// The path of a home page is empty or `/`.
fn at_root(home: &str) -> bool {
    let rest = home.split_once("://").map_or(home, |(_, r)| r);
    rest.split_once('/').is_none_or(|(_, path)| path.is_empty())
}

fn clean(host: &str) -> String {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    h.trim_start_matches("www.").to_string()
}

/// The country a host's ending names, such as `asahi.co.jp`. Endings that sites
/// anywhere buy (`.io`, `.tv`, `.ai`) name none.
pub fn country_from_ending(host: &str) -> Option<&'static str> {
    let host = clean(host);
    let labels: Vec<&str> = host.split('.').collect();
    let (&ending, before) = labels.split_last()?;
    let under_generic = before.len() >= 2 && SECOND_LEVEL.contains(&before[before.len() - 1]);
    if before.is_empty() || (GENERIC_ENDINGS.contains(&ending) && !under_generic) {
        return None;
    }
    if ending == "uk" {
        return Some("GB");
    }
    static_code(&ending.to_ascii_uppercase())
}

/// The built-in list with its lookup.
pub fn origins() -> &'static Origins {
    static O: OnceLock<Origins> = OnceLock::new();
    O.get_or_init(|| {
        Origins::parse(crate::OUTLETS_TSV).expect("the built-in list is checked by the tests")
    })
}

/// The built-in outlets, in the order of the file.
pub fn outlets() -> &'static [Outlet] {
    origins().outlets()
}

/// The country of a site from the built-in list, else from its ending (`.jp`).
/// Takes a host name, not a whole address.
pub fn country_of(host: &str) -> Option<&'static str> {
    origins().country_of(host)
}
