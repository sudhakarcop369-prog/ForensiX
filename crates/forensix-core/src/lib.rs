//! ForensiX forensic core: evidence integrity, artifact and provenance primitives.

pub mod chain;
pub mod model;
pub mod rea_adapter;

pub use chain::{ChainError, CustodyChain, CustodyEntry, EvidenceDigest};
pub use model::{ArtifactRecord, Confidence, Provenance};
pub use rea_adapter::{
    analyze_bytes as analyze_with_rea, ReaAdapterError, MAX_EXPORTED_INDICATORS,
    MAX_EXPORTED_STRINGS, MAX_REA_INPUT_BYTES, REA_REVISION, REA_VERSION,
};
