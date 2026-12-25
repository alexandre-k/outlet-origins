# outlet-origins

An open, tab-separated (TSV) dataset mapping ~1,500 news outlets to their country of origin, paired with a separate table of bilateral country tension scores by topic.

Extracted from [agent-news](https://github.com/alexandre-k/agent-news) (formerly altera-news) so that journalists, researchers, and other software projects can use and audit the data independently of any specific codebase.

## Files

| File | Rows | Description |
| :--- | :--- | :--- |
| `data/outlets.tsv` | ~1,500 | Maps news outlet domains/names to their primary country of origin (ISO 3166-1 alpha-2). |
| `data/country_tensions.tsv` | ~130 | Subjective bilateral tension scores between country pairs on specific topics. Kept separate from `outlets.tsv` so consumers can use factual origin data without adopting judgment-based scores. |

### Columns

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

## Usage

Because the files are plain TSV (UTF-8, Unix LF line endings, header row included), they can be loaded directly with standard tools:

- **Rust:** `include_str!("../data/outlets.tsv")` or the `csv` crate configured with `.delimiter(b'\t')`.
- **Python:** `pandas.read_csv("data/outlets.tsv", sep="\t")` or `csv.DictReader(..., delimiter="\t")`.
- **CLI:** `column -t -s $'\t' data/outlets.tsv | less`

### Rust crate

The repository is also a crate with no dependencies. It has both files built in, and looks a site up by its host name:

```rust
use outlet_origins::{country_of, outlets, tension};

// By the outlet list, a parent domain, or the site's ending.
assert_eq!(country_of("www.lemonde.fr"), Some("FR"));
assert_eq!(country_of("m.sohu.com"), Some("CN"));
assert_eq!(country_of("example.co.jp"), Some("JP"));
// Unknown stays unknown: no country is better than a wrong one.
assert_eq!(country_of("someblog.com"), None);

let japanese = outlets().iter().filter(|o| o.country.as_deref() == Some("JP")).count();
assert!(japanese > 20);

// Optional, and a judgment: how tense two countries are.
assert_eq!(tension("US", "CN").map(|t| t.geopolitics), Some(3));
```

`Origins::parse` and `parse_tensions` read your own edited copies in the same format. Try it on any site with `cargo run --example compare -- www.lemonde.fr`.

## Methodology

Country-of-origin labels and bilateral tension scores are documented in [METHODOLOGY.md](METHODOLOGY.md). Because ownership and editorial alignment can be complex (e.g., international conglomerates, state-funded foreign broadcasters, exile media), please read the labeling criteria before opening a dispute. Labels that are known to need a decision are listed in [LABELS-TO-REVIEW.md](LABELS-TO-REVIEW.md).

## Contributing & Disputes

Found an error, acquisition, or contested label? Open an issue using the **Outlet Label Dispute** template or submit a pull request—see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

- **Data (`data/*.tsv`):** Licensed under [CC-BY-4.0](LICENSE-DATA).
- **Code & configuration:** Licensed under [Apache-2.0](LICENSE-CODE).
