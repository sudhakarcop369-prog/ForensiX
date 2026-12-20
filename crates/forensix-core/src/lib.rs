//! ForensiX forensic core: evidence integrity, artifact and provenance primitives.

pub mod chain;
pub mod model;

pub use chain::{ChainError, CustodyChain, CustodyEntry, EvidenceDigest};
pub use model::{ArtifactRecord, Confidence, Provenance};
