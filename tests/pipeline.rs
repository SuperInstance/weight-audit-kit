//! The pipeline's contract tests: one happy path, three typed failures,
//! determinism, and the in-process manifest verification.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use weight_audit_kit::manifest::TREE_ROOT;
use weight_audit_kit::pipeline::{run_pipeline, PipelineOptions, TamperPlan};
use weight_audit_kit::{verify_demo_tree, write_demo_tree, PipelineError};

/// A unique scratch directory for one test.
fn scratch(tag: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let path =
        std::env::temp_dir().join(format!("weight-audit-kit-{tag}-{}-{n}", std::process::id()));
    let _ = fs::create_dir_all(&path);
    path
}

/// The default options, with the second editor moved onto the first
/// editor's block.
fn conflicting_options() -> PipelineOptions {
    let mut options = PipelineOptions::default();
    options.actors[1].edits[0].block = 0;
    options.actors[1].edits[0].element = 3;
    options.actors[1].edits[0].delta = -512;
    options
}

/// The happy path: two editors, disjoint blocks, everything certified.
#[test]
fn happy_path_certifies_and_verdicts() {
    let artifacts = run_pipeline(&PipelineOptions::default()).expect("the pipeline runs");
    let report = &artifacts.report;

    assert_eq!(report.actors, vec![1, 2]);
    assert_eq!(report.records, 2);
    assert_eq!(report.applied_regions, 2);
    assert_eq!(report.conflicts, 0);
    assert_eq!(report.certified_blocks, 2);
    assert_eq!(report.certified_elements, 64);
    assert_eq!(report.total_bytes, 72);
    assert_eq!(report.certified_bytes, 36);
    assert!(report.accumulated_error_scaled <= report.budget_scaled);

    // Two lanes, one merged journal.
    assert_eq!(artifacts.lanes.len(), 2);
    assert!(!artifacts.merged_journal.is_empty());

    // One certificate per surviving edit.
    assert_eq!(artifacts.certificates.lines().count(), 2);
    assert!(artifacts.certificates.contains("\"max_bound\""));

    // One verdict record, in the published shape.
    assert_eq!(artifacts.verdict.lines().count(), 1);
    assert!(artifacts.verdict.contains("\"check\":\"weight-edit\""));
    assert!(artifacts.verdict.contains("\"status\":\"pass\""));
}

/// Failure injection 1: a tampered journal lane.
#[test]
fn journal_tamper_is_typed() {
    let options = PipelineOptions {
        tamper: Some(TamperPlan { lane: 0, record: 0 }),
        ..PipelineOptions::default()
    };
    let err = run_pipeline(&options).expect_err("the tamper is detected");
    match err {
        PipelineError::JournalTampered { lane, index, .. } => {
            assert_eq!(lane, 1);
            assert_eq!(index, 0);
        }
        other => panic!("expected a journal tamper, got {other:?}"),
    }
}

/// Failure injection 2: the two lanes disagree over a region.
#[test]
fn merge_conflict_is_typed() {
    let err = run_pipeline(&conflicting_options()).expect_err("the conflict is detected");
    match err {
        PipelineError::MergeConflict {
            region_conflicts,
            journal_conflicts,
            first_overlap,
        } => {
            assert_eq!(region_conflicts, 1);
            assert_eq!(journal_conflicts, 1);
            assert_eq!(first_overlap, Some((0, 18)));
        }
        other => panic!("expected a merge conflict, got {other:?}"),
    }
}

/// Failure injection 3: a certified bound that breaks the budget.
#[test]
fn cert_out_of_bound_is_typed() {
    let options = PipelineOptions {
        error_budget: Some(1),
        ..PipelineOptions::default()
    };
    let err = run_pipeline(&options).expect_err("the budget is broken");
    match err {
        PipelineError::CertOutOfBound {
            block,
            bound_hex,
            budget_hex,
        } => {
            assert_eq!(block, 0);
            assert!(!bound_hex.is_empty());
            assert_eq!(budget_hex, "0x1");
        }
        other => panic!("expected an out-of-bound certificate, got {other:?}"),
    }
}

/// The same input always produces the same bytes.
#[test]
fn two_runs_are_byte_identical() {
    let first = run_pipeline(&PipelineOptions::default()).expect("the first run");
    let second = run_pipeline(&PipelineOptions::default()).expect("the second run");

    assert_eq!(first.lanes, second.lanes);
    assert_eq!(first.merged_journal, second.merged_journal);
    assert_eq!(first.merge_report, second.merge_report);
    assert_eq!(first.certificates, second.certificates);
    assert_eq!(first.verdict, second.verdict);
    assert_eq!(first.registry_snapshot, second.registry_snapshot);
    assert_eq!(first.report, second.report);

    // The manifest is a pure function of the artifacts.
    let specs_a = weight_audit_kit::artifact_specs(&first);
    let files_a = weight_audit_kit::artifact_files(&first);
    let specs_b = weight_audit_kit::artifact_specs(&second);
    let files_b = weight_audit_kit::artifact_files(&second);
    assert_eq!(
        weight_audit_kit::manifest_text(&specs_a, &files_a),
        weight_audit_kit::manifest_text(&specs_b, &files_b)
    );
}

/// The written tree verifies clean, in process.
#[test]
fn written_tree_verifies_clean() {
    let dir = scratch("clean");
    let artifacts = run_pipeline(&PipelineOptions::default()).expect("the pipeline runs");
    let tree = write_demo_tree(&dir, &artifacts).expect("the tree is written");
    assert!(tree.manifest_path.ends_with("manifest.mav"));

    let outcome = verify_demo_tree(&dir).expect("the verification runs");
    assert!(outcome.ok, "verification failed:\n{}", outcome.text);
    assert_eq!(outcome.errors, 0);
    assert_eq!(outcome.warnings, 0);
}

/// One flipped byte fails the verification and names the tree node.
#[test]
fn one_byte_tamper_fails_verification() {
    let dir = scratch("tamper");
    let artifacts = run_pipeline(&PipelineOptions::default()).expect("the pipeline runs");
    write_demo_tree(&dir, &artifacts).expect("the tree is written");

    let target = dir.join(TREE_ROOT).join("merge-report.json");
    let mut bytes = fs::read(&target).expect("the artifact is readable");
    let last = bytes.len() - 1;
    bytes[last] ^= 0x01;
    fs::write(&target, &bytes).expect("the artifact is writable");

    let outcome = verify_demo_tree(&dir).expect("the verification runs");
    assert!(!outcome.ok, "the tamper was not detected");
    assert!(outcome.errors >= 1);
    assert!(
        outcome.text.contains("TREE-DIGEST-MISMATCH"),
        "the report does not name the tree node:\n{}",
        outcome.text
    );
    assert!(
        outcome.text.contains(weight_audit_kit::TREE_NAME),
        "the report does not name the tree:\n{}",
        outcome.text
    );
    assert!(
        outcome.text.contains("artifacts/merge-report.json"),
        "the report does not name the artifact:\n{}",
        outcome.text
    );
}

/// The manifest names every artifact's producer and consumes each of them.
#[test]
fn manifest_pins_and_consumes_every_artifact() {
    let dir = scratch("pins");
    let artifacts = run_pipeline(&PipelineOptions::default()).expect("the pipeline runs");
    let tree = write_demo_tree(&dir, &artifacts).expect("the tree is written");

    for (path, _) in &tree.files {
        assert!(
            tree.manifest.contains(&format!("artifact {path} sha256 ")),
            "the manifest does not pin {path}"
        );
        assert!(
            tree.manifest.contains(&format!("artifact {path} by ")),
            "the manifest does not consume {path}"
        );
    }
    assert!(tree.manifest.starts_with("MAV2\n"));
    assert!(tree
        .manifest
        .contains("tree kit-demo-artifacts root=artifacts files=7 sha256="));
    assert!(tree.manifest.ends_with('\n'));
}

/// The artifacts are where the manifest says they are.
#[test]
fn artifacts_live_under_the_tree_root() {
    let dir = scratch("layout");
    let artifacts = run_pipeline(&PipelineOptions::default()).expect("the pipeline runs");
    let tree = write_demo_tree(&dir, &artifacts).expect("the tree is written");
    for (path, _) in &tree.files {
        assert!(
            path.starts_with(&format!("{TREE_ROOT}/")),
            "{path} is outside the tree"
        );
        assert!(Path::new(path).is_relative(), "{path} is not relative");
    }
    assert!(dir.join("manifest.mav").is_file());
}
