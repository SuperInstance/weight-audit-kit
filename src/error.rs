//! The typed failures of the audit pipeline.
//!
//! Every failure carries the stage it happened in and the concrete numbers
//! that identify the offending object: the record index of a tampered
//! journal, the counts of a conflicted merge, the bound that broke the
//! error budget. Nothing is reported as a bare string.

use std::fmt;

/// A failure of the audit pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PipelineError {
    /// The fixture could not be built.
    Fixture {
        /// What went wrong.
        detail: String,
    },
    /// A journal lane failed its chain verification.
    ///
    /// The index is the exact record at which the chain broke.
    JournalTampered {
        /// The lane the record belongs to.
        lane: u32,
        /// The exact record index.
        index: usize,
        /// Which chain law broke.
        detail: String,
    },
    /// The two editor lanes could not be merged without a conflict.
    MergeConflict {
        /// Conflicts reported by the region merge.
        region_conflicts: usize,
        /// Conflicts reported by the journal merge.
        journal_conflicts: usize,
        /// The first conflicting region, as an offset/length pair.
        first_overlap: Option<(u64, u64)>,
    },
    /// A certified error interval did not fit the declared budget.
    CertOutOfBound {
        /// The block whose certificate broke the budget.
        block: usize,
        /// The certified maximum bound, in the crate's hexadecimal text.
        bound_hex: String,
        /// The budget, in the same hexadecimal text.
        budget_hex: String,
    },
    /// The MAV2 manifest could not be built or parsed.
    Manifest {
        /// What went wrong.
        detail: String,
    },
    /// A file could not be read or written.
    Io {
        /// The path involved.
        path: String,
        /// What went wrong.
        detail: String,
    },
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PipelineError::Fixture { detail } => write!(f, "fixture error: {detail}"),
            PipelineError::JournalTampered {
                lane,
                index,
                detail,
            } => write!(f, "journal lane {lane} tampered at record {index}: {detail}"),
            PipelineError::MergeConflict {
                region_conflicts,
                journal_conflicts,
                first_overlap,
            } => {
                write!(
                    f,
                    "merge conflict: {region_conflicts} region conflict(s), {journal_conflicts} journal conflict(s)"
                )?;
                if let Some((offset, len)) = first_overlap {
                    write!(f, "; first overlap at offset {offset} len {len}")?;
                }
                Ok(())
            }
            PipelineError::CertOutOfBound {
                block,
                bound_hex,
                budget_hex,
            } => write!(
                f,
                "certified error out of bound at block {block}: {bound_hex} exceeds budget {budget_hex}"
            ),
            PipelineError::Manifest { detail } => write!(f, "manifest error: {detail}"),
            PipelineError::Io { path, detail } => write!(f, "io error on {path}: {detail}"),
        }
    }
}

impl std::error::Error for PipelineError {}

impl From<std::io::Error> for PipelineError {
    fn from(err: std::io::Error) -> Self {
        PipelineError::Io {
            path: String::new(),
            detail: err.to_string(),
        }
    }
}
