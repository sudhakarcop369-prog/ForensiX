//! ForensiX adapter for the pinned REA binary-analysis engine.
//!
//! REA is used as a deterministic, in-process parser/triage library. This
//! adapter deliberately does not depend on REA's CLI, report, provider, or
//! autonomous-agent crates, so this integration cannot invoke its remote AI
//! provider. All analysis is performed against caller-supplied bytes.
//!
//! Confidence values below are ForensiX triage policy labels, not calibrated
//! probabilities supplied by REA. They must not be represented as scientific
//! certainty or as a substitute for parser-specific validation.

use crate::{ArtifactRecord, Confidence, EvidenceDigest, Provenance};
use serde_json::json;
use thiserror::Error;

/// Exact upstream REA commit used by this adapter.
pub const REA_REVISION: &str = "a9015811dcdc0ebdbc8ca843b646a8523094bb03";

/// Version label recorded in every adapted result.
pub const REA_VERSION: &str = "7.1.0";

/// Maximum input size accepted by the ForensiX adapter (256 MiB).
pub const MAX_REA_INPUT_BYTES: usize = 256 * 1024 * 1024;

/// Maximum number of individual strings exported as artifacts.
pub const MAX_EXPORTED_STRINGS: usize = 10_000;

/// Maximum number of individual indicators exported as artifacts.
pub const MAX_EXPORTED_INDICATORS: usize = 5_000;

/// Errors returned by the REA adapter.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReaAdapterError {
    /// The supplied buffer exceeds the adapter's resource policy.
    #[error("REA input is too large: {actual} bytes (maximum {maximum} bytes)")]
    InputTooLarge {
        /// Actual input length.
        actual: usize,
        /// Configured maximum input length.
        maximum: usize,
    },
}

/// Runs REA's deterministic binary triage over an existing evidence buffer.
///
/// The function does not open, modify, or transmit a source file. The caller
/// remains responsible for acquiring the evidence read-only and verifying its
/// digest against the evidence manifest. Offsets emitted by REA are retained
/// as source-file offsets wherever REA supplies them.
pub fn analyze_bytes(
    source_platform: impl Into<String>,
    source_file: impl Into<String>,
    bytes: &[u8],
) -> Result<Vec<ArtifactRecord>, ReaAdapterError> {
    validate_input_size(bytes.len())?;

    let source_platform = source_platform.into();
    let source_file = source_file.into();
    let analysis = rea_engine::analyze(&source_file, bytes);
    let digest = EvidenceDigest::from_bytes(bytes);
    let mut records = Vec::new();

    let format_confidence = if analysis.format == rea_engine::Format::Unknown {
        0
    } else {
        9_500
    };
    records.push(ArtifactRecord::new(
        "binary_triage_summary",
        json!({
            "engine": "REA",
            "engine_version": REA_VERSION,
            "engine_revision": REA_REVISION,
            "format": analysis.format.label(),
            "size_bytes": analysis.size,
            "entropy_bits_per_byte": analysis.entropy,
            "md5": analysis.hashes.md5,
            "sha1": analysis.hashes.sha1,
            "sha256": digest.sha256,
            "sha512": digest.sha512,
            "extracted_string_count": analysis.strings.len(),
            "indicator_count": analysis.indicators.len(),
            "binary_load_error": analysis.load_error,
            "export_limits": {
                "strings": MAX_EXPORTED_STRINGS,
                "indicators": MAX_EXPORTED_INDICATORS
            }
        }),
        confidence(format_confidence),
        provenance(
            &source_platform,
            &source_file,
            None,
            "rea_binary_triage",
        ),
    ));

    for found in analysis.strings.iter().take(MAX_EXPORTED_STRINGS) {
        let encoding = match found.encoding {
            rea_engine::strings::Encoding::Ascii => "ASCII",
            rea_engine::strings::Encoding::Utf16Le => "UTF-16LE",
        };
        records.push(ArtifactRecord::new(
            "extracted_string",
            json!({
                "text": found.text,
                "encoding": encoding,
                "offset": found.offset
            }),
            confidence(6_000),
            provenance(
                &source_platform,
                &source_file,
                Some(found.offset),
                "rea_string_extraction",
            ),
        ));
    }

    for indicator in analysis.indicators.iter().take(MAX_EXPORTED_INDICATORS) {
        records.push(ArtifactRecord::new(
            "potential_indicator",
            json!({
                "kind": indicator.kind,
                "value": indicator.value,
                "offset": indicator.offset
            }),
            confidence(6_500),
            provenance(
                &source_platform,
                &source_file,
                Some(indicator.offset),
                "rea_indicator_extraction",
            ),
        ));
    }

    if let Some(database) = rea_engine::parse_sqlite(bytes) {
        records.push(ArtifactRecord::new(
            "sqlite_database_inventory",
            json!({
                "header": {
                    "page_size": database.header.page_size,
                    "page_count": database.header.page_count,
                    "encoding": database.header.encoding,
                    "schema_version": database.header.schema_version,
                    "user_version": database.header.user_version,
                    "freelist_first_page": database.header.freelist
                },
                "objects": database.objects.iter().map(|object| json!({
                    "kind": object.kind,
                    "name": object.name,
                    "table": object.table,
                    "root_page": object.root,
                    "sql": object.sql
                })).collect::<Vec<_>>(),
                "columns": database.columns.iter().map(|column| json!({
                    "name": column.name,
                    "declared_type": column.kind
                })).collect::<Vec<_>>(),
                "sampled_rows": database.rows,
                "warnings": database.warnings
            }),
            confidence(6_000),
            provenance(
                &source_platform,
                &source_file,
                None,
                "rea_sqlite_inventory",
            ),
        ));
    }

    Ok(records)
}

fn validate_input_size(actual: usize) -> Result<(), ReaAdapterError> {
    if actual > MAX_REA_INPUT_BYTES {
        return Err(ReaAdapterError::InputTooLarge {
            actual,
            maximum: MAX_REA_INPUT_BYTES,
        });
    }
    Ok(())
}

fn confidence(basis_points: u16) -> Confidence {
    Confidence::from_basis_points(basis_points)
        .expect("adapter confidence constants are within the 0-10000 range")
}

fn provenance(
    source_platform: &str,
    source_file: &str,
    byte_offset: Option<u64>,
    extraction_layer: &str,
) -> Provenance {
    Provenance {
        source_platform: source_platform.to_owned(),
        source_file: source_file.to_owned(),
        byte_offset,
        parser_name: "REA".to_owned(),
        parser_version: format!("{REA_VERSION}+{}", &REA_REVISION[..7]),
        extraction_layer: extraction_layer.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_source_offsets_for_indicators() {
        let bytes = b"prefix https://example.org/path suffix";
        let records = analyze_bytes("linux", "fixture.bin", bytes).unwrap();
        let indicator = records
            .iter()
            .find(|record| record.artifact_type == "potential_indicator")
            .expect("URL indicator should be extracted");

        assert_eq!(indicator.provenance.source_platform, "linux");
        assert_eq!(indicator.provenance.source_file, "fixture.bin");
        assert_eq!(indicator.provenance.byte_offset, Some(0));
        assert_eq!(indicator.provenance.parser_name, "REA");
        assert_eq!(indicator.provenance.parser_version, "7.1.0+a901581");
    }

    #[test]
    fn emits_a_hash_bound_triage_summary() {
        let bytes = b"ForensiX synthetic binary triage fixture";
        let records = analyze_bytes("test", "sample.bin", bytes).unwrap();
        let summary = records
            .iter()
            .find(|record| record.artifact_type == "binary_triage_summary")
            .expect("triage summary should be emitted");

        assert_eq!(summary.provenance.extraction_layer, "rea_binary_triage");
        assert_eq!(
            summary.value["sha256"],
            EvidenceDigest::from_bytes(bytes).sha256
        );
        assert_eq!(summary.value["engine_revision"], REA_REVISION);
    }

    #[test]
    fn rejects_inputs_over_the_resource_limit() {
        assert_eq!(
            validate_input_size(MAX_REA_INPUT_BYTES + 1),
            Err(ReaAdapterError::InputTooLarge {
                actual: MAX_REA_INPUT_BYTES + 1,
                maximum: MAX_REA_INPUT_BYTES,
            })
        );
    }
}
