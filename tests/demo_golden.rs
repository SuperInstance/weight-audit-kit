//! The golden pin of the demo tree.
//!
//! The digest below is the SHA-256 over the demo tree's canonical byte
//! string: every file of the tree, sorted by path, folded as
//! `<relative path>\n<sha256>\n`. It is the same fold the MAV2 tree digest
//! uses, so a drift in any artifact, in the file set or in the order of the
//! files breaks this test.

use std::fs;
use std::path::Path;

use weight_audit_kit::pipeline::{run_pipeline, PipelineOptions};
use weight_audit_kit::{artifact_files, artifact_specs, manifest_text, verify_demo_tree};

/// The golden tree digest of the standard demo.
const GOLDEN_TREE_DIGEST: &str = "c407bee3b96900330e03c305d102769c709db1776c50b75cd28b8ce2d595eb36";

/// The canonical byte string of the demo tree.
fn canonical_bytes() -> Vec<u8> {
    let artifacts = run_pipeline(&PipelineOptions::default()).expect("the pipeline runs");
    let files = artifact_files(&artifacts);
    let mut entries: Vec<(String, String)> = files
        .iter()
        .map(|file| {
            let relative = file
                .path
                .strip_prefix("artifacts/")
                .unwrap_or(&file.path)
                .to_string();
            let digest = manifest_audit_verifier::sha256::sha256(&file.bytes);
            (relative, manifest_audit_verifier::tree::hex(&digest))
        })
        .collect();
    entries.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut out = Vec::new();
    for (path, digest) in entries {
        out.extend_from_slice(path.as_bytes());
        out.push(b'\n');
        out.extend_from_slice(digest.as_bytes());
        out.push(b'\n');
    }
    out
}

/// The demo tree is pinned by its golden digest.
#[test]
fn demo_tree_matches_the_golden_digest() {
    let bytes = canonical_bytes();
    let digest = manifest_audit_verifier::sha256::sha256(&bytes);
    let hex = manifest_audit_verifier::tree::hex(&digest);
    assert_eq!(
        hex, GOLDEN_TREE_DIGEST,
        "the demo tree drifted from its golden digest"
    );
}

/// The manifest's tree line carries the same digest.
#[test]
fn manifest_tree_line_matches_the_golden_digest() {
    let artifacts = run_pipeline(&PipelineOptions::default()).expect("the pipeline runs");
    let specs = artifact_specs(&artifacts);
    let files = artifact_files(&artifacts);
    let manifest = manifest_text(&specs, &files);
    assert!(
        manifest.contains(GOLDEN_TREE_DIGEST),
        "the manifest does not carry the golden tree digest"
    );
}
/// The committed demo tree is byte-identical to a fresh run.
#[test]
fn committed_demo_tree_matches_a_fresh_run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("kit-demo");
    let artifacts = run_pipeline(&PipelineOptions::default()).expect("the pipeline runs");
    let specs = artifact_specs(&artifacts);
    let files = artifact_files(&artifacts);
    for file in &files {
        let committed =
            fs::read(root.join(&file.path)).expect("the committed artifact is readable");
        assert_eq!(
            committed, file.bytes,
            "{} drifted from the committed tree",
            file.path
        );
    }
    let manifest = manifest_text(&specs, &files);
    let committed =
        fs::read_to_string(root.join("manifest.mav")).expect("the committed manifest is readable");
    assert_eq!(
        committed, manifest,
        "the manifest drifted from the committed tree"
    );
}

/// The committed demo tree verifies clean, in process.
#[test]
fn committed_demo_tree_verifies_clean() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("kit-demo");
    let outcome = verify_demo_tree(&root).expect("the verification runs");
    assert!(
        outcome.ok,
        "the committed tree does not verify:\n{}",
        outcome.text
    );
    assert_eq!(outcome.errors, 0);
}
