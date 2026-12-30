//! The audit pipeline itself: five stages, one artifact set.
//!
//! 1. **Fixture** — a synthetic tensor of quantized blocks, generated from a
//!    fixed seed ([`crate::fixture`]).
//! 2. **Journal** — two editors' concurrent edits, recorded in two separate
//!    hash-chained lanes ([`weight_journal`]).
//! 3. **Merge** — the two lanes' regions merged over the base state; a
//!    conflict is reported with full provenance, never resolved
//!    ([`tensor_region_merge`]).
//! 4. **Certify** — every surviving edit's quantization error certified
//!    against the stored bytes, and the certified bounds accumulated against
//!    a declared budget ([`fidelity_cert`], [`interval_core`]).
//! 5. **Verdict** — the evidence turned into a `verdict-log/run/v1` record
//!    ([`verdict_weight`]).
//!
//! The artifacts of those stages are sealed in a `MAV2` manifest by
//! [`crate::manifest`], and [`crate::verify`] checks the seal in process.

use fidelity_cert::{Bound, QuantKind};
use interval_core::Interval;
use tensor_region_merge as trm;
use verdict_weight::json::Json;
use verdict_weight::{
    Coverage, JournalSummary, Outcome, RecordKind, SummaryRecord, SummaryRegion, WeightRun,
};
use weight_journal::journal::Journal;
use weight_journal::merge::MergedJournal;
use weight_journal::record::{tensor_id_from_name, Hlc, Kind, QuantFormat, Record, Region};

use crate::error::PipelineError;
use crate::fixture::{Fixture, FixtureSpec};

/// How many records one journal lane holds.
pub const JOURNAL_CAPACITY: usize = 64;

/// The name of the tensor the fixture stands for.
pub const TENSOR_NAME: &str = "fixture.block.weight";

/// The fixed wall-clock anchor of the pipeline, in milliseconds since the
/// Unix epoch.
///
/// Every timestamp in the pipeline is derived from this constant, so two
/// runs of the same input produce byte-identical artifacts.
pub const FIXED_MS: u64 = 1_767_225_600_000;

/// The number of fractional bits the accumulated error budget is scaled by.
pub const BUDGET_SCALE_BITS: i32 = 32;

/// The default accumulated-error budget, in `2^-32` units.
///
/// The default is deliberately generous: it is the "no budget was declared"
/// value, not a quality threshold.
pub const DEFAULT_BUDGET_SCALED: i128 = 1 << 40;

/// One planned edit: change one element of one block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditPlan {
    /// The block the edit lands in.
    pub block: usize,
    /// The element inside the block.
    pub element: u8,
    /// How much the element moves, in `1/256` units.
    pub delta: i64,
}

/// One editor's plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorPlan {
    /// The editor's id.
    pub actor: u32,
    /// The edits the editor makes.
    pub edits: Vec<EditPlan>,
}

/// A tamper injected into one journal lane, for the failure tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TamperPlan {
    /// The lane to tamper with, by index into the actor list.
    pub lane: usize,
    /// The record to tamper with.
    pub record: usize,
}

/// How the pipeline runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineOptions {
    /// How the fixture is generated.
    pub fixture: FixtureSpec,
    /// The two editors. The pipeline merges exactly two lanes.
    pub actors: Vec<ActorPlan>,
    /// The accumulated-error budget, in `2^-32` units.
    ///
    /// `None` means [`DEFAULT_BUDGET_SCALED`].
    pub error_budget: Option<i128>,
    /// A tamper to inject into a journal lane.
    pub tamper: Option<TamperPlan>,
}

impl Default for PipelineOptions {
    fn default() -> Self {
        PipelineOptions {
            fixture: FixtureSpec::default(),
            actors: vec![
                ActorPlan {
                    actor: 1,
                    edits: vec![EditPlan {
                        block: 0,
                        element: 3,
                        delta: 512,
                    }],
                },
                ActorPlan {
                    actor: 2,
                    edits: vec![EditPlan {
                        block: 2,
                        element: 7,
                        delta: -512,
                    }],
                },
            ],
            error_budget: None,
            tamper: None,
        }
    }
}

/// One editor's journal lane, serialized.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneArtifact {
    /// The editor's id.
    pub actor: u32,
    /// The canonical encoding of the lane's journal.
    pub bytes: Vec<u8>,
    /// The SHA-256 of the lane's bytes.
    pub digest: [u8; 32],
}

/// One certified block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertifiedBlock {
    /// The block's index in the fixture.
    pub block: usize,
    /// The block's byte offset in the tensor.
    pub offset: u64,
    /// The block's byte length.
    pub len: u64,
    /// The SHA-256 of the certified bytes.
    pub digest: [u8; 32],
    /// The largest certified error bound, in the crate's hexadecimal text.
    pub max_bound_hex: String,
    /// How many element intervals were checked.
    pub elements: usize,
}

/// What the pipeline produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineReport {
    /// The editors that took part.
    pub actors: Vec<u32>,
    /// The number of journal records across all lanes.
    pub records: usize,
    /// The number of regions the merge applied.
    pub applied_regions: usize,
    /// The number of conflicts the merge reported.
    pub conflicts: usize,
    /// The number of certified blocks.
    pub certified_blocks: usize,
    /// The number of certified element intervals.
    pub certified_elements: usize,
    /// The accumulated certified error, in `2^-32` units.
    pub accumulated_error_scaled: i128,
    /// The budget the accumulated error was checked against.
    pub budget_scaled: i128,
    /// The size of the whole tensor.
    pub total_bytes: u64,
    /// The size of the tensor that was certified.
    pub certified_bytes: u64,
}

/// The artifacts the pipeline produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineArtifacts {
    /// The two editor lanes.
    pub lanes: Vec<LaneArtifact>,
    /// The merged journal, in the canonical merged encoding.
    pub merged_journal: Vec<u8>,
    /// The merge report, as one JSON object.
    pub merge_report: String,
    /// The certificates, as JSONL.
    pub certificates: String,
    /// The verdict record, as JSONL.
    pub verdict: String,
    /// The registry snapshot the manifest is checked against.
    pub registry_snapshot: String,
    /// The numbers of the run.
    pub report: PipelineReport,
}

/// The quantization format of the fixture, as the journal records it.
fn journal_format(kind: QuantKind) -> QuantFormat {
    match kind {
        QuantKind::Q4_0 => QuantFormat::Q4_0,
        QuantKind::Q4_1 => QuantFormat::Q4_1,
        QuantKind::Q5_0 => QuantFormat::Q5_0,
        QuantKind::Q5_1 => QuantFormat::Q5_1,
        QuantKind::Q8_0 => QuantFormat::Q8_0,
    }
}

/// One edit, with the bytes and the values it produced.
struct AppliedEdit {
    /// The fixture block the edit landed in.
    block: usize,
    offset: u64,
    len: u64,
    bytes: Vec<u8>,
    values: Vec<fidelity_cert::Rational>,
}

/// A certified bound, scaled to `2^-32` units, rounded outward.
fn bound_to_scaled(bound: &Bound) -> Option<i128> {
    let mantissa = bound.mantissa();
    let shift = bound.exp().checked_add(BUDGET_SCALE_BITS)?;
    if shift >= 0 {
        mantissa.checked_shl(shift as u32)
    } else {
        let divisor = 1i128.checked_shl((-shift) as u32)?;
        if divisor == 0 {
            return None;
        }
        let quotient = mantissa.div_euclid(divisor);
        let remainder = mantissa.rem_euclid(divisor);
        if remainder == 0 {
            Some(quotient)
        } else {
            quotient.checked_add(1)
        }
    }
}

/// The hexadecimal text of a scaled integer.
fn scaled_hex(value: i128) -> String {
    format!("0x{value:x}")
}

/// Run the pipeline.
///
/// # Errors
///
/// Returns [`PipelineError::Fixture`] when the fixture or an edit cannot be
/// built, [`PipelineError::JournalTampered`] when a lane fails its chain
/// verification, [`PipelineError::MergeConflict`] when the two lanes
/// disagree over a region, and [`PipelineError::CertOutOfBound`] when the
/// accumulated certified error breaks the declared budget.
pub fn run_pipeline(options: &PipelineOptions) -> Result<PipelineArtifacts, PipelineError> {
    if options.actors.len() != 2 {
        return Err(PipelineError::Fixture {
            detail: format!(
                "the pipeline merges exactly two lanes, {} were given",
                options.actors.len()
            ),
        });
    }

    // Stage 1: the fixture.
    let fixture = Fixture::generate(&options.fixture)?;
    let tensor_id = tensor_id_from_name(TENSOR_NAME.as_bytes());
    let budget = options.error_budget.unwrap_or(DEFAULT_BUDGET_SCALED);

    // Stage 2: the two journal lanes.
    let mut lanes: Vec<(
        u32,
        Journal<JOURNAL_CAPACITY>,
        Vec<trm::Edit>,
        Vec<AppliedEdit>,
    )> = Vec::with_capacity(2);
    for plan in &options.actors {
        let mut journal = Journal::<JOURNAL_CAPACITY>::new();
        let mut region_edits: Vec<trm::Edit> = Vec::with_capacity(plan.edits.len());
        let mut applied: Vec<AppliedEdit> = Vec::with_capacity(plan.edits.len());
        for (seq, edit) in plan.edits.iter().enumerate() {
            let block = fixture.block(edit.block)?;
            let (bytes, values) = fixture.with_edit(edit.block, edit.element, edit.delta)?;
            let new_digest = fidelity_cert::sha256::sha256(&bytes);
            let region =
                Region::new(block.offset, block.len).ok_or_else(|| PipelineError::Fixture {
                    detail: format!("block {} names an invalid region", edit.block),
                })?;
            let ts = Hlc::new(FIXED_MS + seq as u64, 0).ok_or_else(|| PipelineError::Fixture {
                detail: "the logical clock could not be built".to_string(),
            })?;
            journal
                .append(
                    tensor_id,
                    &[region],
                    block.digest,
                    new_digest,
                    journal_format(fixture.kind),
                    plan.actor,
                    ts.0,
                    Kind::Write,
                )
                .map_err(|e| PipelineError::Fixture {
                    detail: format!("journal append failed: {e:?}"),
                })?;
            region_edits.push(
                trm::Edit::new(block.offset, block.len, new_digest, plan.actor, seq as u64)
                    .map_err(|e| PipelineError::Fixture {
                        detail: format!("region edit could not be built: {e:?}"),
                    })?,
            );
            applied.push(AppliedEdit {
                block: edit.block,
                offset: block.offset,
                len: block.len,
                bytes,
                values,
            });
        }
        lanes.push((plan.actor, journal, region_edits, applied));
    }

    // The tamper is injected before the chain is verified, so the pipeline
    // sees exactly what an attacker would leave behind.
    if let Some(tamper) = &options.tamper {
        let entry = lanes
            .get_mut(tamper.lane)
            .ok_or_else(|| PipelineError::Fixture {
                detail: format!("tamper targets lane {}, which does not exist", tamper.lane),
            })?;
        let slot = entry
            .1
            .get_mut(tamper.record)
            .ok_or_else(|| PipelineError::Fixture {
                detail: format!(
                    "tamper targets record {}, which does not exist",
                    tamper.record
                ),
            })?;
        slot.record.new_digest[0] ^= 0x01;
    }

    for (actor, journal, _, _) in &lanes {
        if let Err(err) = journal.verify_chain() {
            let (index, detail) = match err {
                weight_journal::journal::VerifyError::DigestMismatch { index } => (
                    index,
                    "record digest does not match its content".to_string(),
                ),
                weight_journal::journal::VerifyError::ChainBreak { index } => {
                    (index, "record does not link to its predecessor".to_string())
                }
                weight_journal::journal::VerifyError::SeqBreak { index } => (
                    index,
                    "record carries the wrong sequence number".to_string(),
                ),
                weight_journal::journal::VerifyError::HeadMismatch => (
                    journal.len().saturating_sub(1),
                    "the journal head does not match the last record".to_string(),
                ),
            };
            return Err(PipelineError::JournalTampered {
                lane: *actor,
                index,
                detail,
            });
        }
    }

    // Stage 3: the merge.
    let base_regions: Vec<trm::BaseRegion> = fixture
        .blocks
        .iter()
        .map(|b| trm::BaseRegion {
            offset: b.offset,
            len: b.len,
            digest: b.digest,
        })
        .collect();
    let base = trm::Base::new(&base_regions).map_err(|e| PipelineError::Fixture {
        detail: format!("the base state could not be built: {e:?}"),
    })?;
    let region_lane_a = trm::Lane::from_edits(&lanes[0].2).map_err(|e| PipelineError::Fixture {
        detail: format!("lane 0 could not be built: {e:?}"),
    })?;
    let region_lane_b = trm::Lane::from_edits(&lanes[1].2).map_err(|e| PipelineError::Fixture {
        detail: format!("lane 1 could not be built: {e:?}"),
    })?;
    let region_merge = trm::merge(&base, &region_lane_a, &region_lane_b);
    let journal_merge = weight_journal::merge::merge(&lanes[0].1, &lanes[1].1);

    let region_conflicts = region_merge.conflicts().len();
    let journal_conflicts = journal_merge.conflicts().len();
    if region_conflicts > 0 || journal_conflicts > 0 {
        let first_overlap = region_merge
            .conflicts()
            .first()
            .map(|c| (c.overlap.offset, c.overlap.len));
        return Err(PipelineError::MergeConflict {
            region_conflicts,
            journal_conflicts,
            first_overlap,
        });
    }

    // Stage 4: certify the surviving edits.
    let mut certified: Vec<CertifiedBlock> = Vec::with_capacity(region_merge.applied().len());
    let mut accumulated = Interval::new(0, 0).map_err(|e| PipelineError::Fixture {
        detail: format!("the error accumulator could not be built: {e:?}"),
    })?;
    for region in region_merge.applied() {
        let edit = lanes
            .iter()
            .flat_map(|(_, _, _, applied)| applied.iter())
            .find(|e| e.offset == region.offset && e.len == region.len)
            .ok_or_else(|| PipelineError::Fixture {
                detail: format!(
                    "the merged region at offset {} has no surviving edit",
                    region.offset
                ),
            })?;
        let certificate =
            fidelity_cert::certify_block(fixture.kind, &edit.bytes, &edit.values, fixture.dest)
                .map_err(|e| PipelineError::Fixture {
                    detail: format!(
                        "block at offset {} could not be certified: {e:?}",
                        edit.offset
                    ),
                })?;
        let verification = fidelity_cert::verify_certificate(
            &certificate,
            fixture.kind,
            &edit.bytes,
            &edit.values,
            fixture.dest,
        )
        .map_err(|e| PipelineError::Fixture {
            detail: format!(
                "the certificate at offset {} did not re-verify: {e:?}",
                edit.offset
            ),
        })?;
        let scaled =
            bound_to_scaled(&certificate.max_bound).ok_or_else(|| PipelineError::Fixture {
                detail: format!(
                    "the certified bound at offset {} does not fit the scaled budget domain",
                    edit.offset
                ),
            })?;
        accumulated = accumulated
            .add(
                Interval::new(0, scaled).map_err(|e| PipelineError::Fixture {
                    detail: format!("the error accumulator is inconsistent: {e:?}"),
                })?,
            )
            .map_err(|e| PipelineError::Fixture {
                detail: format!("the error accumulator overflowed: {e:?}"),
            })?;
        if accumulated.high > budget {
            return Err(PipelineError::CertOutOfBound {
                block: edit.block,
                bound_hex: certificate.max_bound_hex.as_str().to_string(),
                budget_hex: scaled_hex(budget),
            });
        }
        certified.push(CertifiedBlock {
            block: edit.block,
            offset: region.offset,
            len: region.len,
            digest: certificate.block_digest,
            max_bound_hex: certificate.max_bound_hex.as_str().to_string(),
            elements: verification.elements_checked,
        });
    }

    // Stage 5: the verdict record.
    let summary = journal_summary(&journal_merge, &fixture, &certified)?;
    let run = WeightRun::from_journal_summary(&summary, Outcome::Accepted).map_err(|e| {
        PipelineError::Fixture {
            detail: format!("the verdict run could not be built: {e:?}"),
        }
    })?;
    let verdict = verdict_weight::run::to_jsonl(&[run]).map_err(|e| PipelineError::Fixture {
        detail: format!("the verdict record could not be emitted: {e:?}"),
    })?;

    // The artifacts.
    let lane_artifacts: Vec<LaneArtifact> = lanes
        .iter()
        .map(|(actor, journal, _, _)| {
            let bytes = journal.to_vec();
            LaneArtifact {
                actor: *actor,
                digest: fidelity_cert::sha256::sha256(&bytes),
                bytes,
            }
        })
        .collect();
    let merged_journal = journal_merge.to_vec();
    let merge_report = merge_report_json(&fixture, &lanes, &region_merge, &journal_merge);
    let certificates = certificates_jsonl(&certified);
    let registry_snapshot = crate::manifest::registry_snapshot();

    let certified_bytes: u64 = certified.iter().map(|c| c.len).sum();
    let report = PipelineReport {
        actors: lanes.iter().map(|(actor, _, _, _)| *actor).collect(),
        records: journal_merge.records().len(),
        applied_regions: region_merge.applied().len(),
        conflicts: region_conflicts + journal_conflicts,
        certified_blocks: certified.len(),
        certified_elements: certified.iter().map(|c| c.elements).sum(),
        accumulated_error_scaled: accumulated.high,
        budget_scaled: budget,
        total_bytes: fixture.total_len,
        certified_bytes,
    };

    Ok(PipelineArtifacts {
        lanes: lane_artifacts,
        merged_journal,
        merge_report,
        certificates,
        verdict,
        registry_snapshot,
        report,
    })
}

/// Build the journal summary the verdict layer consumes.
fn journal_summary(
    merged: &MergedJournal,
    fixture: &Fixture,
    certified: &[CertifiedBlock],
) -> Result<JournalSummary, PipelineError> {
    let mut records = Vec::with_capacity(merged.records().len());
    for record in merged.records() {
        records.push(summary_record(record)?);
    }
    let session_id = fidelity_cert::sha256::sha256(
        &[TENSOR_NAME.as_bytes(), &fixture.total_len.to_be_bytes()].concat(),
    );
    let certified_bytes: u64 = certified.iter().map(|c| c.len).sum();
    Ok(JournalSummary {
        session_id,
        journal_head: merged.records_digest(),
        coverage: Coverage {
            checked: certified_bytes,
            total: fixture.total_len,
        },
        started_ms: FIXED_MS,
        ended_ms: FIXED_MS + records.len() as u64,
        records,
    })
}

/// Mirror one journal record into the verdict layer's summary shape.
fn summary_record(record: &Record) -> Result<SummaryRecord, PipelineError> {
    if record.region_count != 1 {
        return Err(PipelineError::Fixture {
            detail: format!(
                "record {} carries {} regions; the verdict adapter mirrors one region per record",
                record.seq, record.region_count
            ),
        });
    }
    let region = record.regions[0];
    Ok(SummaryRecord {
        seq: record.seq,
        actor: record.actor,
        ts_ms: Hlc(record.ts).physical_ms(),
        kind: match record.kind {
            Kind::Write => RecordKind::Write,
            Kind::Restore => RecordKind::Restore,
            Kind::Sync => RecordKind::Sync,
        },
        old_digest: record.old_digest,
        new_digest: record.new_digest,
        regions: vec![SummaryRegion {
            offset: region.offset,
            len: region.len,
            digest: record.new_digest,
        }],
    })
}

/// The merge report, as one JSON object.
fn merge_report_json(
    fixture: &Fixture,
    lanes: &[(
        u32,
        Journal<JOURNAL_CAPACITY>,
        Vec<trm::Edit>,
        Vec<AppliedEdit>,
    )],
    region_merge: &trm::MergeResult,
    journal_merge: &MergedJournal,
) -> String {
    let applied: Vec<Json> = region_merge
        .applied()
        .iter()
        .map(|region| {
            Json::obj(vec![
                ("offset", Json::UInt(region.offset)),
                ("len", Json::UInt(region.len)),
                (
                    "digest",
                    Json::string(verdict_weight::run::hex32(&region.value_digest)),
                ),
                (
                    "provenance",
                    Json::Array(
                        region
                            .provenance
                            .iter()
                            .map(|p| {
                                Json::obj(vec![
                                    ("actor", Json::UInt(u64::from(p.actor))),
                                    ("seq", Json::UInt(p.seq)),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ])
        })
        .collect();
    let conflicts: Vec<Json> = region_merge
        .conflicts()
        .iter()
        .map(|conflict| {
            Json::obj(vec![
                ("kind", Json::string(format!("{:?}", conflict.kind))),
                ("overlap_offset", Json::UInt(conflict.overlap.offset)),
                ("overlap_len", Json::UInt(conflict.overlap.len)),
                ("left_actor", Json::UInt(u64::from(conflict.left.actor))),
                ("left_seq", Json::UInt(conflict.left.seq)),
                ("right_actor", Json::UInt(u64::from(conflict.right.actor))),
                ("right_seq", Json::UInt(conflict.right.seq)),
            ])
        })
        .collect();
    let stats = region_merge.stats();
    let actors: Vec<Json> = lanes
        .iter()
        .map(|(actor, _, _, _)| Json::UInt(u64::from(*actor)))
        .collect();

    Json::obj(vec![
        ("schema", Json::string(crate::manifest::MERGE_REPORT_SCHEMA)),
        (
            "tensor",
            Json::obj(vec![
                ("name", Json::string(TENSOR_NAME)),
                ("bytes", Json::UInt(fixture.total_len)),
                ("blocks", Json::UInt(fixture.blocks.len() as u64)),
                ("kind", Json::string(fixture.kind.name())),
            ]),
        ),
        ("actors", Json::Array(actors)),
        (
            "journal",
            Json::obj(vec![
                ("records", Json::UInt(journal_merge.records().len() as u64)),
                (
                    "conflicts",
                    Json::UInt(journal_merge.conflicts().len() as u64),
                ),
                (
                    "records_digest",
                    Json::string(verdict_weight::run::hex32(&journal_merge.records_digest())),
                ),
            ]),
        ),
        (
            "region_merge",
            Json::obj(vec![
                ("applied", Json::Array(applied)),
                ("conflicts", Json::Array(conflicts)),
                (
                    "stats",
                    Json::obj(vec![
                        ("input_edits", Json::UInt(stats.input_edits as u64)),
                        ("distinct_edits", Json::UInt(stats.distinct_edits as u64)),
                        (
                            "superseded_edits",
                            Json::UInt(stats.superseded_edits as u64),
                        ),
                        (
                            "base_matched_edits",
                            Json::UInt(stats.base_matched_edits as u64),
                        ),
                        ("deduped_edits", Json::UInt(stats.deduped_edits as u64)),
                        ("conflicts", Json::UInt(stats.conflicts as u64)),
                        ("applied_regions", Json::UInt(stats.applied_regions as u64)),
                    ]),
                ),
            ]),
        ),
    ])
    .to_compact()
}

/// The certificates, as JSONL.
fn certificates_jsonl(certified: &[CertifiedBlock]) -> String {
    let mut out = String::new();
    for cert in certified {
        let line = Json::obj(vec![
            ("schema", Json::string(crate::manifest::CERTIFICATE_SCHEMA)),
            ("block", Json::UInt(cert.block as u64)),
            ("offset", Json::UInt(cert.offset)),
            ("len", Json::UInt(cert.len)),
            (
                "digest",
                Json::string(verdict_weight::run::hex32(&cert.digest)),
            ),
            ("max_bound", Json::string(cert.max_bound_hex.clone())),
            ("elements", Json::UInt(cert.elements as u64)),
        ])
        .to_compact();
        out.push_str(&line);
        out.push('\n');
    }
    out
}
