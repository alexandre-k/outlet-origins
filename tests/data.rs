//! The rules in CONTRIBUTING.md and METHODOLOGY.md, checked on the files themselves.

use outlet_origins::{
    OUTLETS_TSV, Origins, TENSIONS_TSV, country_from_ending, country_of, is_country_code, origins,
    outlets, parse_tensions, tension, tensions,
};
use std::collections::HashSet;

/// The rows below the header.
fn body(text: &str) -> Vec<&str> {
    text.lines().skip(1).collect()
}

#[test]
fn files_are_plain_tsv() {
    for text in [OUTLETS_TSV, TENSIONS_TSV] {
        assert!(
            !text.starts_with('\u{feff}') && !text.contains('\r'),
            "UTF-8 without BOM, LF line ends"
        );
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
        for (i, line) in text.lines().enumerate() {
            assert!(
                line.split('\t').all(|f| f == f.trim()),
                "line {}: spaces around a value",
                i + 1
            );
        }
    }
}

#[test]
fn rows_are_sorted() {
    let key = |l: &str| {
        let f: Vec<&str> = l.split('\t').collect();
        (f[0].to_string(), f[5].to_string())
    };
    for w in body(OUTLETS_TSV).windows(2) {
        assert!(
            key(w[0]) <= key(w[1]),
            "sort by domain, then home page: {}",
            w[1]
        );
    }
    let pair = |l: &str| {
        l.split('\t')
            .take(2)
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    for w in body(TENSIONS_TSV).windows(2) {
        assert!(
            pair(w[0]) < pair(w[1]),
            "sort by the two countries, each pair once: {}",
            w[1]
        );
    }
}

#[test]
fn outlets_read_cleanly() {
    let list = Origins::parse(OUTLETS_TSV).unwrap_or_else(|p| panic!("{}", p.join("\n")));
    assert!(list.outlets().len() > 1_500);
    let mut seen = HashSet::new();
    for o in outlets() {
        assert!(
            seen.insert((&o.domain, &o.home)),
            "{} is listed twice",
            o.domain
        );
        assert!(
            o.domain.contains('.')
                && o.domain == o.domain.to_lowercase()
                && !o.domain.starts_with("www."),
            "{}",
            o.domain
        );
        if let Some(home) = &o.home {
            let host = home
                .split("://")
                .nth(1)
                .and_then(|r| r.split('/').next())
                .unwrap_or("");
            assert_eq!(host.trim_start_matches("www."), o.domain, "{home}");
            assert!(
                o.language.as_ref().is_some_and(|l| l.len() == 2),
                "{home} needs a language"
            );
        }
        if let Some(s) = o.scope.as_deref() {
            assert!(
                ["global", "africa", "latin america", "pacific"].contains(&s),
                "{}: {s}",
                o.domain
            );
        }
    }
}

#[test]
fn tensions_read_cleanly() {
    parse_tensions(TENSIONS_TSV).unwrap_or_else(|p| panic!("{}", p.join("\n")));
    for t in tensions() {
        assert!(
            t.country_a < t.country_b,
            "{} {}: put the pair in alphabetical order",
            t.country_a,
            t.country_b
        );
        let d = t.reviewed.as_bytes();
        assert!(
            d.len() == 10 && d[4] == b'-' && d[7] == b'-',
            "{} {}: reviewed must be YYYY-MM-DD",
            t.country_a,
            t.country_b
        );
        assert!(
            !t.why.is_empty(),
            "{} {}: say why",
            t.country_a,
            t.country_b
        );
    }
    assert_eq!(tension("US", "CN"), tension("CN", "US"));
    assert_eq!(tension("US", "CN").unwrap().geopolitics, 3);
    assert_eq!(tension("US", "US"), None);
}

#[test]
fn a_host_finds_its_country() {
    for (host, country) in [
        ("www.pbs.org", "US"),
        ("reuters.com", "GB"),
        ("aljazeera.com", "QA"),
        ("WWW.France24.com.", "FR"),
        // A parent domain, and a site known by its domain alone.
        ("m.sohu.com", "CN"),
        // Funded by a state other than the one it broadcasts to.
        ("svoboda.org", "US"),
        // Most of the host's outlets, then the one at its root.
        ("bbc.com", "GB"),
        ("infobae.com", "AR"),
        // Not listed: the ending names the country.
        ("informat.ro", "RO"),
        ("example.co.uk", "GB"),
        ("example.com.co", "CO"),
        ("jp", "JP"),
    ] {
        assert_eq!(country_of(host), Some(country), "{host}");
    }
    for host in [
        "example.io",
        "example.tv",
        "someblog.com",
        "t.co",
        "news.un.org",
        "localhost",
        "",
    ] {
        assert_eq!(country_of(host), None, "{host}");
    }
    assert_eq!(country_from_ending("reuters.com"), None);
    // No country yet: the list says so, and the parent domain's is not borrowed.
    assert_eq!(country_of("cnnespanol.cnn.com"), None);
    assert_eq!(
        origins().scope_of("cnnespanol.cnn.com"),
        Some("latin america")
    );
    assert_eq!(origins().scope_of("reuters.com"), None);
}

#[test]
fn codes() {
    assert!(is_country_code("JP") && is_country_code("XK"));
    assert!(
        !is_country_code("jp")
            && !is_country_code("UK")
            && !is_country_code("EU")
            && !is_country_code("")
    );
}

#[test]
fn bad_lines_are_named() {
    let head = OUTLETS_TSV.lines().next().unwrap();
    let e = Origins::parse(&format!(
        "{head}\na.com\tA\tUK\t\t\t\t\nb.com\tB\tGB\tglobal\t\t\t\n"
    ))
    .unwrap_err();
    assert_eq!(
        e,
        [
            "line 2: UK is not an ISO 3166-1 alpha-2 code",
            "line 3: needs a country or a scope, and not both"
        ]
    );
    assert!(Origins::parse("").is_err());
    let head = TENSIONS_TSV.lines().next().unwrap();
    assert_eq!(
        parse_tensions(&format!("{head}\nUS\tCN\t9\t0\t0\t0\t\t\n")).unwrap_err(),
        ["line 2: scores must be 0 to 3"]
    );
}
