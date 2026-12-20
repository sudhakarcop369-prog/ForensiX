# Roadmap and acceptance gates

This roadmap distinguishes planned work from implemented and validated capabilities. Dates are not completion claims.

## Foundation — current
- [x] Rust workspace and core/CLI/MCP crate boundaries.
- [x] Artifact, confidence and provenance primitives.
- [x] SHA-256 and SHA-512 evidence digest primitives.
- [x] Hash-linked custody log with tamper detection.
- [ ] Verify CI on Linux, Windows and macOS in GitHub Actions.
- [ ] Establish signed, versioned evidence-manifest format.

## Stage 1 — evidence vault and contracts
- Read-only evidence-source abstraction and immutable acquisition manifest.
- Content-addressed evidence object store with atomic writes and verified reads.
- Versioned canonical event/artifact schema; parser and plugin manifests.
- JSON Lines plugin protocol with strict schema validation and resource limits.

## Stage 2 — high-value parsers and recovery
- SQLite database, WAL and rollback-journal parser interfaces and fixtures.
- Mobile parser adapters (ALEAPP/iLEAPP and selected acquisition exports), after license and output-schema review.
- Browser and operating-system artifact parsers.
- Parser confidence rationale, source offsets and deterministic fixtures.

## Stage 3 — cross-platform examination
- Windows, Linux, macOS, Android and iOS artifact normalization.
- Timeline normalization with timezone and clock uncertainty.
- Entity resolution with weighted, explainable links.
- Cross-platform correlation tests using synthetic known-answer cases.

## Stage 4 — IoT, firmware and cloud
- Firmware filesystem and configuration extraction.
- Authorized cloud export ingestion and provider audit records.
- Network access restricted to explicitly enabled acquisition/update operations.

## Stage 5 — intelligence and reporting
- Local-only optional AI with evidence citations and human review.
- YARA/Sigma/STIX-compatible indicator workflows.
- CASE/UCO-compatible export, timeline interchange and reproducible HTML/PDF reports.
- MCP adapter with read-only tools first and explicit policy gates.

## Stage 6 — desktop application and release
- Tauri + React desktop GUI.
- Resource-bounded, resumable workflow orchestration.
- Signed manifests, dependency/license audits and reproducible release artifacts.

## Release gate
A capability is supported only when implementation, license review, synthetic/known-answer fixtures, negative/adversarial tests, provenance, documentation and CI checks pass. Experimental integrations must be labeled as such. Do not use real case evidence in repository fixtures.
