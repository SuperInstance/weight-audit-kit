//! `weight-audit-kit`: the composition crate that proves the weightloom
//! stack works as one chain.
//!
//! # What this crate is
//!
//! Every other crate in the fleet is a leaf: zero external dependencies, one
//! job, one set of laws. This crate is the crate that consumes the leaves
//! and shows that their outputs can be chained into one auditable run:
//!
//! ```text
//!   fixture ──► journal ──► merge ──► certify ──► verdict ──► manifest
//!   (kit)     (weight-      (tensor-   (fidelity-  (verdict-   (manifest-
//!              journal)       region-    cert)        weight)     audit-
//!                          merge)                                  verifier)
//! ```
//!
//! 1. A **synthetic tensor fixture** of quantized blocks is generated from a
//!    fixed seed ([`fixture`]).
//! 2. Two editors' concurrent edits are recorded in two separate
//!    hash-chained **journal lanes** ([`weight_journal`]).
//! 3. The lanes are **merged** over the base state; a conflict is reported
//!    with full provenance and never resolved ([`tensor_region_merge`]).
//! 4. Every surviving edit's quantization error is **certified** against the
//!    stored bytes, and the certified bounds are accumulated against a
//!    declared budget ([`fidelity_cert`], [`interval_core`]).
//! 5. The evidence becomes a **`verdict-log/run/v1` record**
//!    ([`verdict_weight`]).
//! 6. The artifacts are sealed in a **`MAV2` manifest** with tree digests
//!    over the whole artifact directory ([`manifest_audit_verifier`]).
//!
//! # What this crate is not
//!
//! The composition is proven at fixture level. No stage has yet run against
//! a live engine: the tensor is synthetic, the editors are simulated and
//! the GGUF path is a read-only hook. See the README for the honest status
//! of each stage.
//!
//! # Zero-dependency leaves, one dependent kit
//!
//! The leaves stay zero-dependency for the users who need them on an MCU
//! with no allocator and no network. This kit is the first crate in the
//! fleet that depends on the others: it consumes the published crates by
//! their crates.io versions and never forks them.
//!
//! # Determinism
//!
//! Every stage is a pure function of its inputs: the fixture seed, the
//! edit plan and a fixed wall-clock anchor. Two runs of the same input
//! produce byte-identical artifacts, byte-identical manifests and the same
//! verification report.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

// Compile the README example as a doctest without replacing the crate docs.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

pub mod error;
pub mod fixture;
pub mod manifest;
pub mod pipeline;
pub mod verify;

#[cfg(feature = "live-gguf")]
pub mod live;

pub use error::PipelineError;
pub use fixture::{Block, Fixture, FixtureSpec, DEMO_SEED};
pub use manifest::{
    artifact_files, artifact_specs, manifest_text, registry_snapshot, write_demo_tree,
    ArtifactFile, ArtifactSpec, WrittenTree, TREE_NAME, TREE_ROOT,
};
pub use pipeline::{
    run_pipeline, ActorPlan, CertifiedBlock, EditPlan, LaneArtifact, PipelineArtifacts,
    PipelineOptions, PipelineReport, TamperPlan,
};
pub use verify::{verify_demo_tree, VerificationOutcome};
