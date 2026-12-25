# outlet-origins

[![crates.io](https://img.shields.io/crates/v/outlet-origins.svg)](https://crates.io/crates/outlet-origins)
[![docs.rs](https://img.shields.io/docsrs/outlet-origins)](https://docs.rs/outlet-origins)
[![CI](https://github.com/alexandre-k/outlet-origins/actions/workflows/validate.yml/badge.svg)](https://github.com/alexandre-k/outlet-origins/actions/workflows/validate.yml)
[![Data: CC BY 4.0](https://img.shields.io/badge/data-CC%20BY%204.0-blue.svg)](LICENSE-DATA)

**Your AI cited five sources. How many countries is that?**

An open list of 1,535 news outlets, in 65 languages, with the country each one is from. It covers 171 countries, and it is a plain text file: no account, no key, no API.

```sh
curl -s https://raw.githubusercontent.com/alexandre-k/outlet-origins/master/data/outlets.tsv |
  awk -F'\t' '$3 == "KE" { print $1 "\t" $2 "\t" $5 }'
```

```text
businessdailyafrica.com   Business Daily Africa   en
capitalfm.co.ke           Capital FM News         en
citizen.digital           Citizen Digital         en
kenyans.co.ke             Kenyans.co.ke           en
nation.africa             Daily Nation            en
standardmedia.co.ke       The Standard (Kenya)    en
taifaleo.nation.co.ke     Taifa Leo               sw
the-star.co.ke            The Star (Kenya)        en
theeastafrican.co.ke      The EastAfrican         en
```

## What people can build with it

- **Check an answer's sources.** Five links from one country are one point of view, however many logos there are.
- **Balance a feed or a search.** Ask for a story from Kenya, Japan and Brazil, not only from the outlets that rank first.
- **Hear the other side.** Pick outlets from a country that disagrees, with the optional tension scores.
- **Study coverage.** Group any set of article links by country and language.

## In Rust

A crate with both files built in and no dependencies: `cargo add outlet-origins`.

```rust
use outlet_origins::country_of;
use std::collections::BTreeSet;

let cited = ["apnews.com", "www.nytimes.com", "edition.cnn.com", "www.washingtonpost.com", "www.theguardian.com"];
let countries: BTreeSet<_> = cited.iter().filter_map(|site| country_of(site)).collect();
assert_eq!(countries, BTreeSet::from(["GB", "US"])); // Five sources, two countries.

// It also knows a parent domain and a country's own ending.
assert_eq!(country_of("m.sohu.com"), Some("CN"));
assert_eq!(country_of("example.co.jp"), Some("JP"));
// Unknown stays unknown: no country is better than a wrong one.
assert_eq!(country_of("someblog.com"), None);
```

And the other side of a story:

```console
$ cargo run --example compare -- www.lemonde.fr
www.lemonde.fr is from FR
Most tense with RU on geopolitics (3/3: Africa, Ukraine)
- Activatica (activatica.org)
- RT en Español (actualidad.rt.com)
- Agentstvo (agents.media)
```

`Origins::parse` and `parse_tensions` read your own edited copies in the same format.

## In anything else

```python
import csv, urllib.request

url = "https://raw.githubusercontent.com/alexandre-k/outlet-origins/master/data/outlets.tsv"
lines = urllib.request.urlopen(url).read().decode().splitlines()
country = {row["domain"]: row["country"] for row in csv.DictReader(lines, delimiter="\t")}
print(country["dawn.com"])  # PK
```

With pandas: `pandas.read_csv(url, sep="\t", keep_default_na=False)`. Keep that last argument, or Namibia's code `NA` is read as "no value". A few domains have several rows, one for each language service, such as `bbc.com`.

## Two files, kept apart on purpose

| File | Rows | What it is |
| :--- | :--- | :--- |
| [`data/outlets.tsv`](data/outlets.tsv) | 1,535 | Where an outlet is from, by [written rules](METHODOLOGY.md). |
| [`data/country_tensions.tsv`](data/country_tensions.tsv) | 127 | How tense a pair of countries is on geopolitics, economy, society and culture, from 0 to 3. **This is a judgment**, with a date and a reason on each row. |

You can use the first without agreeing with the second.

## The columns

`outlets.tsv`, sorted by domain:

| Column | Meaning |
| :--- | :--- |
| `domain` | Host name without `www.`. Several outlets can share one, such as the language services of `bbc.com`. |
| `name` | Name of the outlet. |
| `country` | ISO 3166-1 alpha-2 code. Empty when `scope` is set. |
| `scope` | `global`, `africa`, `latin america` or `pacific`, for the outlets that have not been given one country yet. |
| `language` | ISO 639-1 code of the outlet's language. |
| `home` | Home page. Empty for a site that is known by its domain alone. |
| `notes` | Why, when the label is not obvious. |

`country_tensions.tsv`, each pair once, with the two codes in alphabetical order:

| Column | Meaning |
| :--- | :--- |
| `country_a`, `country_b` | ISO 3166-1 alpha-2 codes, or `EU` for the European Union as a whole. |
| `geopolitics`, `economy`, `society`, `culture` | From 0 (no tension) to 3 (open conflict or rivalry). |
| `reviewed` | When the row was last looked at, `YYYY-MM-DD`. |
| `why` | The reason in a few words. |

## Think a label is wrong?

Good, that is how the list gets better. A country says where a newsroom is from, not whether it is right, free or honest, and some cases are hard: who counts as the home of an exile newspaper, or of BBC Hindi?

- [METHODOLOGY.md](METHODOLOGY.md) has the rules.
- [LABELS-TO-REVIEW.md](LABELS-TO-REVIEW.md) lists the labels already known to need a decision. 113 outlets have no country yet, mostly those that cover the whole world or a region.
- Open an issue with the **Outlet Label Dispute** template, or send a pull request. An outlet is one line of text, and [CONTRIBUTING.md](CONTRIBUTING.md) says how.

Missing your country's newspapers? Those lines are the most welcome.

## Who uses it

[Agent News](https://github.com/alexandre-k/agent-news) uses it to check each story against media from countries that disagree.

## License

The data (`data/*.tsv`) is under [CC BY 4.0](LICENSE-DATA): use it for anything, and credit it. The code is under [Apache-2.0](LICENSE-CODE).
