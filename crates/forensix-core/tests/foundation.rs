use forensix_core::{ArtifactRecord, Confidence, CustodyChain, EvidenceDigest, Provenance};

fn provenance() -> Provenance {
    Provenance {
        source_platform: "android".into(),
        source_file: "data.db".into(),
        byte_offset: Some(128),
        parser_name: "fixture-parser".into(),
        parser_version: "0.1.0".into(),
        extraction_layer: "sqlite".into(),
    }
}

#[test]
fn confidence_rejects_values_above_100() {
    assert!(Confidence::from_percent(101).is_err());
    assert_eq!(Confidence::from_percent(87).unwrap().percent(), 87.0);
    assert!(Confidence::from_basis_points(10_001).is_err());
}

#[test]
fn artifact_keeps_provenance() {
    let expected = provenance();
    let artifact = ArtifactRecord::new(
        "message",
        serde_json::json!({"body": "synthetic fixture"}),
        Confidence::from_percent(95).unwrap(),
        expected.clone(),
    );
    assert_eq!(artifact.provenance, expected);
}

#[test]
fn evidence_digest_detects_changed_bytes() {
    let digest = EvidenceDigest::from_bytes(b"original evidence");
    assert!(digest.verify(b"original evidence"));
    assert!(!digest.verify(b"modified evidence"));
}

#[test]
fn custody_chain_verifies_and_detects_tampering() {
    let mut chain = CustodyChain::default();
    chain.append("acquired", b"synthetic evidence");
    chain.append("analysed", b"synthetic evidence");
    assert!(chain.verify().is_ok());

    let mut serialized = serde_json::to_value(&chain).unwrap();
    serialized["entries"][0]["action"] = serde_json::Value::String("altered".into());
    let tampered: CustodyChain = serde_json::from_value(serialized).unwrap();
    assert!(tampered.verify().is_err());
}
