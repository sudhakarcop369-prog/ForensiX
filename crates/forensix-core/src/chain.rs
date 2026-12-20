use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha512};
use thiserror::Error;

/// Hashes of the evidence bytes. Hashes are not a substitute for retaining originals.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidenceDigest {
    pub sha256: String,
    pub sha512: String,
}

impl EvidenceDigest {
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self {
            sha256: hex::encode(Sha256::digest(bytes)),
            sha512: hex::encode(Sha512::digest(bytes)),
        }
    }

    pub fn verify(&self, bytes: &[u8]) -> bool {
        let actual = Self::from_bytes(bytes);
        self == &actual
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustodyEntry {
    pub sequence: u64,
    pub action: String,
    pub evidence_sha256: String,
    pub evidence_sha512: String,
    pub previous_entry_sha256: Option<String>,
    pub entry_sha256: String,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustodyChain {
    entries: Vec<CustodyEntry>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ChainError {
    #[error("custody chain verification failed at entry {0}")]
    VerificationFailed(usize),
}

impl CustodyChain {
    pub fn append(&mut self, action: impl Into<String>, evidence: &[u8]) -> &CustodyEntry {
        let digest = EvidenceDigest::from_bytes(evidence);
        let previous = self.entries.last().map(|entry| entry.entry_sha256.clone());
        let sequence = self.entries.len() as u64;
        let action = action.into();
        let payload = canonical_entry_payload(
            sequence,
            &action,
            &digest.sha256,
            &digest.sha512,
            previous.as_deref(),
        );
        let entry_hash = hex::encode(Sha256::digest(payload.as_bytes()));

        self.entries.push(CustodyEntry {
            sequence,
            action,
            evidence_sha256: digest.sha256,
            evidence_sha512: digest.sha512,
            previous_entry_sha256: previous,
            entry_sha256: entry_hash,
        });
        self.entries.last().expect("entry was just appended")
    }

    pub fn entries(&self) -> &[CustodyEntry] {
        &self.entries
    }

    /// Verifies the internal hash-linked log. Evidence bytes must be checked separately
    /// with EvidenceDigest::verify when the corresponding source is available.
    pub fn verify(&self) -> Result<(), ChainError> {
        for (index, entry) in self.entries.iter().enumerate() {
            let expected_previous = if index == 0 {
                None
            } else {
                Some(self.entries[index - 1].entry_sha256.clone())
            };
            if entry.sequence != index as u64 || entry.previous_entry_sha256 != expected_previous {
                return Err(ChainError::VerificationFailed(index));
            }

            let payload = canonical_entry_payload(
                entry.sequence,
                &entry.action,
                &entry.evidence_sha256,
                &entry.evidence_sha512,
                entry.previous_entry_sha256.as_deref(),
            );
            if hex::encode(Sha256::digest(payload.as_bytes())) != entry.entry_sha256 {
                return Err(ChainError::VerificationFailed(index));
            }
        }
        Ok(())
    }
}

fn canonical_entry_payload(
    sequence: u64,
    action: &str,
    sha256: &str,
    sha512: &str,
    previous: Option<&str>,
) -> String {
    // Length-prefix variable fields so delimiter characters cannot make the encoding ambiguous.
    let previous = previous.unwrap_or("");
    format!(
        "{sequence}:{}:{action}:{}:{sha256}:{}:{sha512}:{}:{previous}",
        action.len(),
        sha256.len(),
        sha512.len(),
        previous.len(),
    )
}
