//! A read-only hook over a real GGUF file. [design-pending]
//!
//! This module is behind the `live-gguf` feature and consumes another
//! team's crate (`gguf-mmap` 0.3) as a black box, by version only. The hook
//! opens a GGUF file read-only and reports its tensor directory: names,
//! shapes, dtypes and byte lengths.
//!
//! It deliberately does **not** patch, write or locate live memory. The
//! audit pipeline's stages 2 to 6 operate on a byte space and a provenance
//! chain, and the mapping from a GGUF tensor to that byte space — how much
//! of a file is "the tensor", which offsets the journal's regions refer to,
//! who certifies a live write — is not designed yet. Shipping the read-only
//! hook keeps the dependency honest without pretending the design is done:
//! see the README section "The live-GGUF path [design-pending]".

use std::path::Path;

use gguf_mmap::GgufFile;

use crate::error::PipelineError;

/// One tensor of a real GGUF file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GgufTensor {
    /// The tensor's name.
    pub name: String,
    /// The tensor's dimensions, in ggml order.
    pub dims: Vec<u64>,
    /// The tensor's element type, as its canonical name.
    pub dtype: String,
    /// The tensor's byte length, when the type has a known size.
    pub byte_len: Option<u64>,
}

/// What a real GGUF file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GgufSummary {
    /// The file format version.
    pub version: u32,
    /// The architecture the file declares, when it declares one.
    pub architecture: Option<String>,
    /// The tensor directory.
    pub tensors: Vec<GgufTensor>,
}

/// Read the tensor directory of a real GGUF file.
///
/// # Errors
///
/// Returns [`PipelineError::Io`] when the file cannot be opened or read.
pub fn summarize_gguf(path: &Path) -> Result<GgufSummary, PipelineError> {
    let file = GgufFile::open(path).map_err(|e| PipelineError::Io {
        path: path.display().to_string(),
        detail: format!("{e:?}"),
    })?;
    let tensors = file
        .tensors()
        .iter()
        .map(|t| GgufTensor {
            name: t.name.clone(),
            dims: t.dims.clone(),
            dtype: t.dtype.name().unwrap_or("unknown").to_string(),
            byte_len: t.byte_len(),
        })
        .collect();
    Ok(GgufSummary {
        version: file.version(),
        architecture: file.architecture().map(str::to_string),
        tensors,
    })
}
