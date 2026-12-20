# Python plugin boundary

Python adapters are planned behind a versioned JSON Lines protocol. PyO3 embedding is optional and must not make the core dependent on a system Python installation.

Each plugin must declare:
- plugin ID, version and protocol version;
- tool/parser name and exact upstream version;
- license and source URL;
- supported input formats and explicit limitations;
- output schema, provenance fields and confidence rationale;
- resource limits and fixture/test coverage.

Plugins must not receive unrestricted network access. Evidence is passed read-only. Plugin output is untrusted input and must be schema-validated.
