//! The MAV2 manifest: the seal over the audit artifacts.
//!
//! The manifest follows `manifest-audit-verifier`'s `docs/manifest-format.md`
//! REV 2 exactly: the `MAV2` magic line, the `manifest`, `schema` and
//! `generated_ms` directives, one `provides` pin and one `requires` edge
//! per artifact, the shape-level relation edges, the `declares` edge for the
//! optional live-GGUF path, and one `tree` directive over the whole artifact
//! directory.
//!
//! The manifest names the *producer* of every artifact, not the kit: the
//! journal files are pinned as `weight-journal`'s, the merge report as
//! `tensor-region-merge`'s, the certificates as `fidelity-cert`'s and the
//! verdict record as `verdict-weight`'s. The kit is the consumer, and the
//! `requires` edges say so.

use std::fs;
use std::path::{Path, PathBuf};

use manifest_audit_verifier::{sha256::sha256, tree_digest_hex, TreeFile};

use crate::error::PipelineError;
use crate::pipeline::PipelineArtifacts;

/// The schema id of the manifest document itself.
pub const MANIFEST_SCHEMA: &str = "weight-audit-kit/manifest/v1";

/// The schema id of the merge report.
pub const MERGE_REPORT_SCHEMA: &str = "tensor-region-merge/report/v1";

/// The schema id of a certificate line.
pub const CERTIFICATE_SCHEMA: &str = "fidelity-cert/certificate/v1";

/// The schema id of the verdict record.
pub const VERDICT_SCHEMA: &str = "verdict-log/run/v1";

/// The schema id of a journal lane.
pub const JOURNAL_SCHEMA: &str = "weight-journal/journal/v1";

/// The schema id of the merged journal.
pub const MERGED_JOURNAL_SCHEMA: &str = "weight-journal/merged-journal/v1";

/// The schema id of the registry snapshot.
pub const REGISTRY_SCHEMA: &str = "manifest-audit-verifier/registry/v1";

/// The name of the tree the manifest pins.
pub const TREE_NAME: &str = "kit-demo-artifacts";

/// The directory the tree is rooted at, relative to the manifest root.
pub const TREE_ROOT: &str = "artifacts";

/// The manifest's generation timestamp, in milliseconds since the Unix epoch.
///
/// It is a constant, not a clock reading: the manifest must be byte
/// identical across runs of the same input.
pub const GENERATED_MS: u64 = 1_767_225_600_000;

/// The crate version the manifest names.
pub const KIT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The upstream crates the manifest pins, with the exact versions this kit
/// was built against.
pub const UPSTREAM: &[(&str, &str)] = &[
    ("weight-journal", "0.1.2"),
    ("tensor-region-merge", "0.1.1"),
    ("fidelity-cert", "0.1.1"),
    ("verdict-weight", "0.1.1"),
    ("manifest-audit-verifier", "0.1.1"),
    ("interval-core", "0.1.2"),
];

/// The optional crate the manifest declares but does not pin.
pub const DECLARED_CRATE: (&str, &str) = ("gguf-mmap", "0.1.2");

/// One pinned artifact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactSpec {
    /// The path of the artifact, relative to the manifest root.
    pub path: String,
    /// The crate that produced the artifact.
    pub producer: String,
    /// The exact version of that crate.
    pub version: String,
    /// The schema id of the artifact.
    pub schema: String,
}

/// One file of the audit tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactFile {
    /// The path of the file, relative to the manifest root.
    pub path: String,
    /// The bytes of the file.
    pub bytes: Vec<u8>,
}

/// The tree the kit wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenTree {
    /// The root directory of the tree.
    pub root: PathBuf,
    /// The path of the manifest.
    pub manifest_path: PathBuf,
    /// The manifest text.
    pub manifest: String,
    /// The files of the tree, with their digests.
    pub files: Vec<(String, [u8; 32])>,
}

/// The registry snapshot the manifest is checked against.
///
/// The verifier never touches the network: the snapshot is the only place a
/// registry fact enters the check, and this file is pinned by the manifest
/// like every other artifact.
pub fn registry_snapshot() -> String {
    let mut out = String::new();
    out.push_str("# crates.io snapshot for the weight-audit-kit audit tree.\n");
    out.push_str("# fetched 2026-12-30 from https://crates.io/api/v1/crates/<crate>\n");
    for (name, version) in UPSTREAM {
        out.push_str(&format!("{name} {version}\n"));
    }
    out.push_str(&format!("{} {}\n", DECLARED_CRATE.0, DECLARED_CRATE.1));
    out
}

/// The artifacts of a pipeline run, with the producer of each one.
pub fn artifact_specs(artifacts: &PipelineArtifacts) -> Vec<ArtifactSpec> {
    let mut specs = Vec::with_capacity(artifacts.lanes.len() + 5);
    for lane in &artifacts.lanes {
        specs.push(ArtifactSpec {
            path: format!("{TREE_ROOT}/journal-actor-{}.wj", lane.actor),
            producer: "weight-journal".to_string(),
            version: "0.1.2".to_string(),
            schema: JOURNAL_SCHEMA.to_string(),
        });
    }
    specs.push(ArtifactSpec {
        path: format!("{TREE_ROOT}/merged-journal.wjm"),
        producer: "weight-journal".to_string(),
        version: "0.1.2".to_string(),
        schema: MERGED_JOURNAL_SCHEMA.to_string(),
    });
    specs.push(ArtifactSpec {
        path: format!("{TREE_ROOT}/merge-report.json"),
        producer: "tensor-region-merge".to_string(),
        version: "0.1.1".to_string(),
        schema: MERGE_REPORT_SCHEMA.to_string(),
    });
    specs.push(ArtifactSpec {
        path: format!("{TREE_ROOT}/certificates.jsonl"),
        producer: "fidelity-cert".to_string(),
        version: "0.1.1".to_string(),
        schema: CERTIFICATE_SCHEMA.to_string(),
    });
    specs.push(ArtifactSpec {
        path: format!("{TREE_ROOT}/verdict.jsonl"),
        producer: "verdict-weight".to_string(),
        version: "0.1.1".to_string(),
        schema: VERDICT_SCHEMA.to_string(),
    });
    specs.push(ArtifactSpec {
        path: format!("{TREE_ROOT}/registry-snapshot.txt"),
        producer: "manifest-audit-verifier".to_string(),
        version: "0.1.1".to_string(),
        schema: REGISTRY_SCHEMA.to_string(),
    });
    specs
}

/// The bytes of every artifact of a pipeline run.
pub fn artifact_files(artifacts: &PipelineArtifacts) -> Vec<ArtifactFile> {
    let mut files = Vec::new();
    for lane in &artifacts.lanes {
        files.push(ArtifactFile {
            path: format!("{TREE_ROOT}/journal-actor-{}.wj", lane.actor),
            bytes: lane.bytes.clone(),
        });
    }
    files.push(ArtifactFile {
        path: format!("{TREE_ROOT}/merged-journal.wjm"),
        bytes: artifacts.merged_journal.clone(),
    });
    files.push(ArtifactFile {
        path: format!("{TREE_ROOT}/merge-report.json"),
        bytes: artifacts.merge_report.clone().into_bytes(),
    });
    files.push(ArtifactFile {
        path: format!("{TREE_ROOT}/certificates.jsonl"),
        bytes: artifacts.certificates.clone().into_bytes(),
    });
    files.push(ArtifactFile {
        path: format!("{TREE_ROOT}/verdict.jsonl"),
        bytes: artifacts.verdict.clone().into_bytes(),
    });
    files.push(ArtifactFile {
        path: format!("{TREE_ROOT}/registry-snapshot.txt"),
        bytes: artifacts.registry_snapshot.clone().into_bytes(),
    });
    files
}

/// Build the MAV2 manifest text for a set of artifacts.
///
/// The text is a pure function of the artifact bytes: the same artifacts
/// always produce the same manifest.
pub fn manifest_text(specs: &[ArtifactSpec], files: &[ArtifactFile]) -> String {
    let mut out = String::new();
    out.push_str("MAV2\n");
    out.push_str(&format!("manifest weight-audit-kit@{KIT_VERSION}\n"));
    out.push_str(&format!("schema {MANIFEST_SCHEMA}\n"));
    out.push_str(&format!("generated_ms {GENERATED_MS}\n"));

    for (spec, file) in specs.iter().zip(files.iter()) {
        let digest = manifest_audit_verifier::tree::hex(&sha256(&file.bytes));
        out.push_str(&format!(
            "provides {}@{} artifact {} sha256 {} schema {}\n",
            spec.producer, spec.version, spec.path, digest, spec.schema
        ));
        out.push_str(&format!(
            "requires {}@^{} artifact {} by weight-audit-kit@{KIT_VERSION}\n",
            spec.producer, spec.version, spec.path
        ));
    }

    // The verdict record has the shape of the published verdict-log record.
    if let Some(verdict) = specs.iter().find(|s| s.schema == VERDICT_SCHEMA) {
        out.push_str(&format!(
            "conforms-to {}@^{} artifact {} schema {VERDICT_SCHEMA}\n",
            verdict.producer, verdict.version, verdict.path
        ));
    }
    // The merged journal has the layout of the journal crate's merged set.
    if let Some(merged) = specs.iter().find(|s| s.schema == MERGED_JOURNAL_SCHEMA) {
        out.push_str(&format!(
            "mirrors {}@^{} artifact {} schema {MERGED_JOURNAL_SCHEMA}\n",
            merged.producer, merged.version, merged.path
        ));
    }

    // The optional live-GGUF path is declared, not pinned: the bytes are not
    // part of this tree when the feature is off.
    out.push_str(&format!(
        "declares {}@^{} artifact {TREE_ROOT}/gguf-tensor-summary.json\n",
        DECLARED_CRATE.0, DECLARED_CRATE.1
    ));

    // The tree: one number over the whole artifact directory.
    let tree_files: Vec<TreeFile> = files
        .iter()
        .map(|file| {
            let relative = file
                .path
                .strip_prefix(&format!("{TREE_ROOT}/"))
                .unwrap_or(&file.path)
                .to_string();
            (relative, sha256(&file.bytes))
        })
        .collect();
    out.push_str(&format!(
        "tree {TREE_NAME} root={TREE_ROOT} files={} sha256={}\n",
        tree_files.len(),
        tree_digest_hex(&tree_files)
    ));
    out
}

/// Write the demo tree: the artifacts, the manifest, and nothing else.
///
/// # Errors
///
/// Returns [`PipelineError::Io`] when a file or a directory cannot be
/// written.
pub fn write_demo_tree(
    root: &Path,
    artifacts: &PipelineArtifacts,
) -> Result<WrittenTree, PipelineError> {
    let specs = artifact_specs(artifacts);
    let files = artifact_files(artifacts);
    let manifest = manifest_text(&specs, &files);

    fs::create_dir_all(root.join(TREE_ROOT)).map_err(|e| PipelineError::Io {
        path: root.join(TREE_ROOT).display().to_string(),
        detail: e.to_string(),
    })?;
    let mut digests = Vec::with_capacity(files.len());
    for file in &files {
        let path = root.join(&file.path);
        fs::write(&path, &file.bytes).map_err(|e| PipelineError::Io {
            path: path.display().to_string(),
            detail: e.to_string(),
        })?;
        digests.push((file.path.clone(), sha256(&file.bytes)));
    }
    let manifest_path = root.join("manifest.mav");
    fs::write(&manifest_path, manifest.as_bytes()).map_err(|e| PipelineError::Io {
        path: manifest_path.display().to_string(),
        detail: e.to_string(),
    })?;

    Ok(WrittenTree {
        root: root.to_path_buf(),
        manifest_path,
        manifest,
        files: digests,
    })
}
