# ForensiX

**Offline-first, evidence-preserving, cross-platform digital forensics.**

ForensiX is an Apache-2.0 project intended to bring mobile, computer, IoT/firmware and authorized cloud-evidence examination into one provenance-aware workflow. The project is under active foundational development; the capability matrix below is deliberately conservative.

## Project status

**Current release line:** 0.1.0 foundation  
**Maturity:** early development — not yet suitable as the sole tool for a live case or court submission.

The initial foundation establishes a Rust workspace, artifact/provenance types, SHA-256/SHA-512 custody primitives, a CLI shell and cross-platform CI. These are building blocks, not claims that device parsers, deleted-data recovery, AI analysis or GUI workflows are complete.

## Design principles

1. **Preserve originals.** Evidence sources are read-only; analysis operates on verified working copies or read-only streams.
2. **Make every result traceable.** Parser outputs carry source, parser/version, extraction layer and byte offset where available.
3. **Separate observation from inference.** Parser confidence, correlation strength and AI hypotheses are distinct values.
4. **Keep analysis local.** Evidence examination and AI inference are offline by default. Any cloud acquisition or threat-feed update is a separate, explicit, authenticated action.
5. **Be reproducible.** Record tool versions, configuration, hashes, examiner actions and report inputs.
6. **Never overstate support.** A format is supported only after fixtures, negative tests, provenance and platform CI pass.

## Planned examination domains

- Mobile: Android, iOS backups and supported acquisition exports.
- Computers: Windows, Linux and macOS artifacts, browsers and memory images.
- IoT and firmware: filesystem extraction, configuration and persistence analysis.
- Cloud: authorized provider exports and audit records; acquisition is opt-in and network-dependent.
- Cross-platform: identity resolution, timeline normalization and evidence-linked event correlation.
- Intelligence: local models, YARA/Sigma/STIX-compatible indicators and examiner-reviewed findings.
- Outputs: searchable reports, CASE/UCO-compatible data, timeline exchange and MCP integration.

These are roadmap areas, not a declaration of current parser coverage.

## Repository layout

- `crates/forensix-core` — domain types, integrity and provenance primitives.
- `crates/forensix-cli` — command-line interface.
- `crates/forensix-mcp` — planned Model Context Protocol adapter.
- `plugins/` — planned isolated Python plugin protocol.
- `gui/` — planned Tauri + React desktop application.
- `docs/` — architecture, roadmap and validation policy.

## Build and test

Requires the current stable Rust toolchain and Cargo.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo build --workspace --release
cargo run -p forensix -- info
```

## Safety and legal use

Use only evidence you are legally authorized to acquire and examine. Do not use this software to access accounts, devices or data without permission. Cloud connectors must use explicit authorization and must not silently transmit evidence. AI-generated content is an investigative lead, never a substitute for examiner verification.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md) and [docs/ROADMAP.md](docs/ROADMAP.md). Synthetic fixtures only; do not commit personal, client or case evidence.

## License

Apache-2.0. See [LICENSE](LICENSE).

## Reused analysis engine

ForensiX pins the MIT-licensed REA 7.1.0 Rust analysis engine at an exact
upstream commit. The ForensiX adapter converts selected deterministic results
into ForensiX artifact and provenance records. The adapter uses caller-supplied
bytes, has an explicit 256 MiB input limit, and does not include REA's
autonomous-agent or external-provider crates. See
[`docs/INTEGRATION-REA.md`](docs/INTEGRATION-REA.md) and
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

The initial CLI triage command is:

```sh
forensix analyze ./evidence/sample.bin --platform linux --output ./sample-triage.json
```

The report path must not already exist. The command opens the evidence source
read-only. This is an early integration, not a declaration that all REA
formats or forensic parsers have passed ForensiX validation.
