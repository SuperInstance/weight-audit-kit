//! The synthetic tensor fixture.
//!
//! The fixture is a tensor made of quantized blocks: a fixed seed drives a
//! splitmix64 stream, every block holds 32 exact rational values, and the
//! values are encoded into the block layout of a quant format that
//! `fidelity-cert` can certify.
//!
//! The fixture is deterministic by construction. The same seed and the same
//! block count always produce the same bytes, the same digests and the same
//! certificates, on every host and in every build profile.

use fidelity_cert::{DestFormat, QuantKind, Rational};

use crate::error::PipelineError;

/// The seed of the standard demo fixture.
pub const DEMO_SEED: u64 = 0x5EED_0000_0000_0001;

/// How the fixture is generated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureSpec {
    /// The seed of the value stream.
    pub seed: u64,
    /// How many blocks the tensor holds.
    pub blocks: usize,
    /// The quantized block format.
    pub kind: QuantKind,
    /// The format a decoder materialises the values in.
    pub dest: DestFormat,
}

impl Default for FixtureSpec {
    fn default() -> Self {
        FixtureSpec {
            seed: DEMO_SEED,
            blocks: 4,
            kind: QuantKind::Q4_0,
            dest: DestFormat::F32,
        }
    }
}

/// One quantized block of the fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The block's index in the tensor.
    pub index: usize,
    /// The block's byte offset in the tensor.
    pub offset: u64,
    /// The block's byte length.
    pub len: u64,
    /// The exact values the block was built from.
    pub values: Vec<Rational>,
    /// The stored bytes of the block.
    pub bytes: Vec<u8>,
    /// The SHA-256 of the stored bytes.
    pub digest: [u8; 32],
}

/// A deterministic splitmix64 stream.
#[derive(Clone, Copy, Debug)]
struct SplitMix64(u64);

impl SplitMix64 {
    /// The next value of the stream.
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// A generated tensor fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fixture {
    /// The quantized block format.
    pub kind: QuantKind,
    /// The format a decoder materialises the values in.
    pub dest: DestFormat,
    /// The blocks, in tensor order.
    pub blocks: Vec<Block>,
    /// The total byte length of the tensor.
    pub total_len: u64,
}

impl Fixture {
    /// Generate the fixture.
    ///
    /// # Errors
    ///
    /// Returns `PipelineError::Fixture` when the block count is zero or
    /// when the values cannot be encoded in the requested format.
    pub fn generate(spec: &FixtureSpec) -> Result<Fixture, PipelineError> {
        if spec.blocks == 0 {
            return Err(PipelineError::Fixture {
                detail: "a fixture needs at least one block".to_string(),
            });
        }
        let mut rng = SplitMix64(spec.seed);
        let mut blocks = Vec::with_capacity(spec.blocks);
        let mut offset = 0u64;
        for index in 0..spec.blocks {
            let mut values = Vec::with_capacity(fidelity_cert::BLOCK_VALUES);
            for _ in 0..fidelity_cert::BLOCK_VALUES {
                let numerator = (rng.next_u64() % 4096) as i64 - 2048;
                values.push(Rational::from_ratio(numerator, 256).map_err(|e| {
                    PipelineError::Fixture {
                        detail: format!("rational construction failed: {e:?}"),
                    }
                })?);
            }
            let encoded =
                fidelity_cert::encode_block(spec.kind, &values, spec.dest).map_err(|e| {
                    PipelineError::Fixture {
                        detail: format!("block {index} could not be encoded: {e:?}"),
                    }
                })?;
            let bytes = encoded.bytes.as_slice().to_vec();
            let len = bytes.len() as u64;
            blocks.push(Block {
                index,
                offset,
                len,
                values,
                digest: fidelity_cert::sha256::sha256(&bytes),
                bytes,
            });
            offset += len;
        }
        Ok(Fixture {
            kind: spec.kind,
            dest: spec.dest,
            total_len: offset,
            blocks,
        })
    }

    /// The block at `index`.
    ///
    /// # Errors
    ///
    /// Returns `PipelineError::Fixture` when the index is out of range.
    pub fn block(&self, index: usize) -> Result<&Block, PipelineError> {
        self.blocks
            .get(index)
            .ok_or_else(|| PipelineError::Fixture {
                detail: format!(
                    "block {index} is out of range ({} blocks)",
                    self.blocks.len()
                ),
            })
    }

    /// The bytes of the whole tensor.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.total_len as usize);
        for block in &self.blocks {
            out.extend_from_slice(&block.bytes);
        }
        out
    }

    /// The bytes and values of a block after one element was changed.
    ///
    /// The change is expressed in `1/256` units of the fixture's value
    /// scale, so the delta is an exact rational and the result is
    /// reproducible.
    ///
    /// # Errors
    ///
    /// Returns `PipelineError::Fixture` when the block index or the
    /// element index is out of range, or when the edited values cannot be
    /// encoded.
    pub fn with_edit(
        &self,
        index: usize,
        element: u8,
        delta: i64,
    ) -> Result<(Vec<u8>, Vec<Rational>), PipelineError> {
        let block = self.block(index)?;
        if usize::from(element) >= block.values.len() {
            return Err(PipelineError::Fixture {
                detail: format!("element {element} is out of range in block {index}"),
            });
        }
        let mut values = block.values.clone();
        let old = values[usize::from(element)];
        let step = Rational::from_ratio(delta, 256).map_err(|e| PipelineError::Fixture {
            detail: format!("delta {delta} is not a rational: {e:?}"),
        })?;
        values[usize::from(element)] = old.add(&step).map_err(|e| PipelineError::Fixture {
            detail: format!("edit overflowed in block {index}: {e:?}"),
        })?;
        let encoded = fidelity_cert::encode_block(self.kind, &values, self.dest).map_err(|e| {
            PipelineError::Fixture {
                detail: format!("edited block {index} could not be encoded: {e:?}"),
            }
        })?;
        Ok((encoded.bytes.as_slice().to_vec(), values))
    }
}
