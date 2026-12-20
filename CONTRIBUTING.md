# Contributing

Thank you for helping build ForensiX.

## Ground rules
- Never commit real case data, personal information, credentials or proprietary evidence.
- Use synthetic fixtures that are safe to redistribute.
- Preserve read-only handling of source evidence.
- Every parser result must include provenance and an explicit confidence rationale.
- Keep observations separate from correlation hypotheses and AI-generated interpretations.
- Review upstream licenses before adding tools, parsers, models or datasets.

## Development checks
Run before submitting a change:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

## Pull requests
Describe the forensic use case, supported input scope, provenance behavior, limitations, tests and license implications. Include negative tests and corrupted-input handling for parsers.
