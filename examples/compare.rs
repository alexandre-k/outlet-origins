//! Where a site is from, and outlets from the country it is most at odds with on
//! geopolitics: `cargo run --example compare -- www.lemonde.fr`

fn main() {
    let host = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "www.lemonde.fr".into());
    let Some(country) = outlet_origins::country_of(&host) else {
        println!("{host}: no country known");
        return;
    };
    println!("{host} is from {country}");

    // Optional: the tension scores are a judgment, so using them is your choice.
    let Some(t) = outlet_origins::tensions_of(country).max_by_key(|t| t.geopolitics) else {
        return;
    };
    let other = t.other(country).unwrap_or_default();
    println!(
        "Most tense with {other} on geopolitics ({}/3: {})",
        t.geopolitics, t.why
    );
    for o in outlet_origins::outlets()
        .iter()
        .filter(|o| o.country.as_deref() == Some(other))
        .take(3)
    {
        println!("- {} ({})", o.name, o.domain);
    }
}
