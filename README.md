# outlet-origins

An open, tab-separated (TSV) dataset mapping ~1,500 news outlets to their country of origin, paired with a separate table of bilateral country tension scores by topic.

Extracted from [altera-news](https://github.com/alexandre-k/altera-news) so that journalists, researchers, and other software projects can use and audit the data independently of any specific codebase.

## Files

| File | Rows | Description |
| :--- | :--- | :--- |
| `data/outlets.tsv` | ~1,500 | Maps news outlet domains/names to their primary country of origin (ISO 3166-1 alpha-2). |
| `data/country_tensions.tsv` | ~140 | Subjective bilateral tension scores between country pairs on specific topics. Kept separate from `outlets.tsv` so consumers can use factual origin data without adopting judgment-based scores. |

## Usage

Because the files are plain TSV (UTF-8, Unix LF line endings, header row included), they can be loaded directly with standard tools:

- **Rust:** `include_str!("../data/outlets.tsv")` or the `csv` crate configured with `.delimiter(b'\t')`.
- **Python:** `pandas.read_csv("data/outlets.tsv", sep="\t")` or `csv.DictReader(..., delimiter="\t")`.
- **CLI:** `column -t -s $'\t' data/outlets.tsv | less`

## Methodology

Country-of-origin labels and bilateral tension scores are documented in [METHODOLOGY.md](METHODOLOGY.md). Because ownership and editorial alignment can be complex (e.g., international conglomerates, state-funded foreign broadcasters, exile media), please read the labeling criteria before opening a dispute.

## Contributing & Disputes

Found an error, acquisition, or contested label? Open an issue using the **Outlet Label Dispute** template or submit a pull request—see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

- **Data (`data/*.tsv`):** Licensed under [CC-BY-4.0](LICENSE-DATA).
- **Code & configuration:** Licensed under [Apache-2.0](LICENSE-CODE).
