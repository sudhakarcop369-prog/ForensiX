use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Confidence is stored in basis points to avoid floating-point ambiguity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Confidence(u16);

impl Confidence {
    pub fn from_percent(percent: u8) -> Result<Self, &'static str> {
        if percent > 100 {
            return Err("confidence must be between 0 and 100");
        }
        Ok(Self(u16::from(percent) * 100))
    }

    pub const fn from_basis_points(value: u16) -> Result<Self, &'static str> {
        if value > 10_000 {
            return Err("confidence must be between 0 and 10000 basis points");
        }
        Ok(Self(value))
    }

    pub const fn basis_points(self) -> u16 {
        self.0
    }

    pub fn percent(self) -> f32 {
        f32::from(self.0) / 100.0
    }
}

/// Identifies exactly where a parsed observation came from.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Provenance {
    pub source_platform: String,
    pub source_file: String,
    pub byte_offset: Option<u64>,
    pub parser_name: String,
    pub parser_version: String,
    pub extraction_layer: String,
}

/// A normalized observation. It is not, by itself, an examiner conclusion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArtifactRecord {
    pub id: Uuid,
    pub artifact_type: String,
    pub value: serde_json::Value,
    pub confidence: Confidence,
    pub provenance: Provenance,
}

impl ArtifactRecord {
    pub fn new(
        artifact_type: impl Into<String>,
        value: serde_json::Value,
        confidence: Confidence,
        provenance: Provenance,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            artifact_type: artifact_type.into(),
            value,
            confidence,
            provenance,
        }
    }
}
