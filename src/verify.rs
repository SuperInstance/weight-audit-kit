//! The in-process verification of a written audit tree.
//!
//! This is the `mav-verify` check, done as a library call: the manifest is
//! parsed, the artifacts are read from the filesystem, the registry snapshot
//! is consulted, and the report is the verifier's own. The demo binary
//! exits zero only when this check is clean, so the demo never shells out to
//! the verifier binary and never trusts its own manifest text.

use std::fs;
use std::path::Path;

use manifest_audit_verifier::fs::FsSource;
use manifest_audit_verifier::verify::{ManifestEntry, VerifyInput};
use manifest_audit_verifier::{parse_manifest, verify, Registry};

use crate::error::PipelineError;
use crate::manifest::TREE_ROOT;

/// The outcome of verifying a written tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationOutcome {
    /// Whether the verification found no errors.
    pub ok: bool,
    /// How many errors the report holds.
    pub errors: usize,
    /// How many warnings the report holds.
    pub warnings: usize,
    /// The report, rendered.
    pub text: String,
    /// The digest of the rendered report.
    pub digest: String,
}

/// Verify a written audit tree in process.
///
/// # Errors
///
/// Returns [`PipelineError::Manifest`] when the manifest cannot be read or
/// parsed, and [`PipelineError::Io`] when the registry snapshot cannot be
/// read.
pub fn verify_demo_tree(root: &Path) -> Result<VerificationOutcome, PipelineError> {
    let manifest_path = root.join("manifest.mav");
    let manifest_text = fs::read_to_string(&manifest_path).map_err(|e| PipelineError::Io {
        path: manifest_path.display().to_string(),
        detail: e.to_string(),
    })?;
    let manifest = parse_manifest(&manifest_text).map_err(|e| PipelineError::Manifest {
        detail: format!("{e:?}"),
    })?;

    let snapshot_path = root.join(TREE_ROOT).join("registry-snapshot.txt");
    let snapshot_text = fs::read_to_string(&snapshot_path).map_err(|e| PipelineError::Io {
        path: snapshot_path.display().to_string(),
        detail: e.to_string(),
    })?;
    let registry = Registry::parse(&snapshot_text).map_err(|e| PipelineError::Manifest {
        detail: format!("registry snapshot: {e:?}"),
    })?;

    let entries = vec![ManifestEntry {
        label: "manifest.mav".to_string(),
        root: root.display().to_string(),
        manifest,
    }];
    let source = FsSource::new();
    let report = verify(&VerifyInput {
        entries: &entries,
        registry: Some(&registry),
        source: &source,
    });

    Ok(VerificationOutcome {
        ok: report.is_ok(),
        errors: report.error_count(),
        warnings: report.warning_count(),
        text: report.text(),
        digest: report.digest(),
    })
}
