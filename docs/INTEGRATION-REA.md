# REA Engine Integration

## Decision

ForensiX integrates the upstream `rea-engine` Rust library from
`mytechnotalent/rea`, pinned to commit
`a9015811dcdc0ebdbc8ca843b646a8523094bb03` (REA 7.1.0).

Upstream: https://github.com/mytechnotalent/rea

The integration is a library dependency, not a wholesale replacement of
ForensiX. ForensiX retains ownership of evidence intake, immutable storage,
custody, artifact identity, provenance, confidence policy, cross-platform
correlation, examiner workflow and reporting.

## Selected reuse scope

The initial adapter uses REA's deterministic in-memory analysis entry point,
its file-format identification, cryptographic fingerprints, string and
indicator extraction, and SQLite inventory parser. REA's public engine also
contains analysis modules for executable formats, firmware, Android package
components, Apple property lists, network captures, WebAssembly and related
binary artefacts. Each additional module must be individually mapped, tested
and marked supported before ForensiX exposes it as a validated capability.

## Deliberately excluded

ForensiX does not depend on REA's CLI, autonomous analyst, external provider,
or report-generation crates in this integration. In particular, the REA
agent/provider route is not included, and no model API key is accepted or
needed by this adapter. ForensiX analysis remains offline and local by default.

## Evidence and safety boundary

- The adapter accepts an existing byte buffer; it does not acquire or modify
  the source evidence.
- The caller must acquire evidence read-only, retain the original, and verify
  the source digest against the ForensiX evidence manifest.
- Input is capped at 256 MiB for this initial in-memory adapter. Larger
  evidence requires a future streaming interface rather than bypassing the cap.
- Extracted strings preserve their source byte offsets. REA's current indicator offset identifies the containing extracted string, not necessarily the exact start byte of the indicator token; ForensiX preserves that limitation rather than fabricating a more precise offset.
- The adapter's confidence values are conservative ForensiX triage policy
  values. They are not calibrated probabilities or confidence scores supplied
  by REA and must not be presented as scientific certainty.
- REA's SQLite inventory is not deleted-record recovery. WAL, rollback journal,
  freelist, unallocated-page and fragment recovery require separate validated
  recovery implementations.
- REA analysis output is an investigative lead. It is not independently
  validated court evidence until the relevant parser has passed ForensiX
  golden, negative, malformed-input, differential and reproducibility tests.

## Pinning and updates

The exact upstream commit is pinned in `crates/forensix-core/Cargo.toml` and
recorded in each adapter result. Upgrades require review of the upstream diff,
dependency and licence changes, parser behaviour, resource limits and the
ForensiX regression corpus. Never track upstream `main` implicitly.

## Validation status

This integration is an initial adapter implementation. Its merge is gated on
successful GitHub Actions formatting, Clippy, tests and cross-platform build.
The adapter must not be described as production-validated until those checks
complete and parser-specific golden fixtures are added.
