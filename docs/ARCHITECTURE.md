# Architecture principles

## Trust boundaries

ForensiX separates evidence acquisition, evidence storage, parsing, normalization, correlation, interpretation and reporting. A parser must not mutate its source. Plugins are treated as untrusted processes and their output is validated before entering the normalized event store.

## Core data flow

1. An examiner selects an authorized evidence source.
2. The acquisition layer records source identity, acquisition method, timestamps, operator action and cryptographic digests.
3. The evidence vault stores verified objects and exposes read-only handles.
4. Parsers emit raw observations with parser identity, version, source location and confidence rationale.
5. Normalizers map observations into a versioned canonical event schema without discarding raw fields.
6. Correlation links observations with explainable methods, weights and uncertainty; it does not silently merge identities.
7. Reports preserve links from every statement to the supporting observations and source locations.

## Confidence model

Parser confidence describes confidence that a parser correctly interpreted a source structure. Correlation strength describes support for a relationship between observations. Hypothesis probability describes an investigative interpretation. These are separate concepts and must never be collapsed into one score.

## Network policy

Evidence analysis and local AI inference are offline by default. Cloud acquisition, remote account access and threat-feed updates are distinct network operations. They require explicit examiner initiation, appropriate authorization, auditable configuration and visible data-flow disclosure.

## Integrity model

SHA-256 and SHA-512 digests identify evidence bytes. The custody log is hash-linked to make accidental or unsophisticated alteration detectable. A hash chain alone is not a digital signature and does not prove who created an entry; signed manifests and trusted timestamping are later release requirements.

## Plugin isolation

The planned plugin boundary uses versioned JSON Lines messages. Each plugin declares its version, license, supported inputs, output schema and resource limits. Plugin output is untrusted and must be validated. Network access is denied by default.

## Interoperability

The internal event model will be versioned and canonical. CASE/UCO, OCSF and timeline formats are adapters at the boundaries; external schemas should not dictate internal storage semantics.
