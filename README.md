# Treasury Curve RS

A small, dependency-free Rust CLI for examining daily US Treasury nominal par-yield CSV files. It validates the expected annual CSV schema, rejects invalid dates and missing yields, and calculates exact integer basis-point spreads (2s10s and 10y–3m). It reports the observation date and age separately from the analysis date, with no imputed changes across gaps.

## Build and test

```sh
rustc --edition=2021 main.rs -o treasury-pilot
rustc --edition=2021 --test main.rs -o tests
./tests
```

On Windows, use `treasury-pilot.exe` and `tests.exe`.

## Run

Obtain an annual CSV from the [US Treasury interest rate statistics](https://home.treasury.gov/resource-center/data-chart-center/interest-rates) and verify the source yourself. Supply the CSV path and matching source-market date:

```sh
./treasury-pilot treasury.csv 12/27/2026 downloaded_official_file
```

The source-kind argument is a caller-provided label, not independently verified provenance. No data is bundled, no live feed is provided, and no brokerage integration exists. The reader intentionally only accepts the exact supported schema and current analysis year, with a 256 KiB cap. Nine synthetic unit tests cover invalid dates, missing fields, ordering, spreads and gap handling.

## Status

New early-stage research project. It has no claimed users, downstream dependencies, or trading performance. Daily Treasury yields are indicative and are not executable quotes or investment advice. Contributions and reproducible tests are welcome.

## License

MIT. See [LICENSE](LICENSE).
