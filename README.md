# weight-audit-kit

**Claim (falsifiable):** the weightloom stack composes into one auditable
chain — journal two editors' concurrent weight edits, merge their regions
with provenance, certify the quantization fidelity of what survives, emit a
`verdict-log/run/v1` record, and seal every artifact in a `MAV2` manifest
that verifies clean. Measured: the demo writes 7 artifacts, the manifest
verifies with 0 errors and 0 warnings, one flipped byte fails the same check
with 2 errors that name the tree node, and two runs of the same input are
byte-identical. Threshold: 0 errors on the clean tree, a non-zero exit on a
one-byte tamper, byte-identical reruns. See RESULTS.md.

## The stack story

The weightloom fleet started as a set of leaves: small crates that each
solve one problem of live weight editing and each refuse to solve two. The
problem was never the leaves. It was that nobody had shown the leaves fit
together — that a journal record can become a merge input, that a merged
region can become a certified block, that a certified block can become a
verdict, and that the verdict can be pinned by a manifest a third party can
check without trusting the pipeline that produced it.

This crate is that demonstration. It is the first crate in the fleet that
depends on the others: it consumes six published crates by their crates.io
versions and never forks or modifies them. It takes a synthetic tensor of
quantized blocks, has two simulated editors write into it concurrently,
merges the two editor lanes over the base state, certifies the quantization
error of every surviving edit against the bytes that were actually stored,
turns the evidence into a `verdict-log/run/v1` record, and seals the whole
artifact directory in a `MAV2` manifest with a tree digest over it.

The point is not the demo. The point is that every stage is a separate
crate with its own laws, and the composition adds no law of its own: the
pipeline cannot resolve a conflict because the merge crate will not resolve
one; it cannot claim a fidelity it did not certify because the certificate
is recomputed from the stored bytes; it cannot pass its own manifest, because
the check is the verifier crate's, run in process against the bytes on disk.

What is *not* claimed: nothing here has run against a live engine. The
tensor is synthetic, the editors are simulated, the GGUF path is a read-only
hook. This is a composition proof at fixture level.

## The pipeline

```text
  fixture                journal              merge                certify
  ───────                ───────              ─────                ───────
  weight-audit-kit  ──►  weight-journal  ──►  tensor-region-  ──►  fidelity-cert
  (synthetic Q4_0        (two hash-chained    merge                (+ interval-core)
   blocks, fixed          lanes, one per       (regions merged     (error interval per
   seed)                  editor)              over the base,      block, accumulated
                                            conflicts with       against a budget)
                                            provenance)
        │                       │                    │                   │
        └───────────────────────┴────────────────────┴───────────────────┘
                                │
                          verdict-weight                    manifest-audit-verifier
                          (verdict-log/run/v1)              (MAV2 manifest, tree digest)
                                │                                   │
                                └────────► weight-audit-demo ◄──────┘
                                            (writes the tree, then verifies it in process)
```

## The leaves, and what each one contributes

| Crate | Version | Role in the chain |
|---|---|---|
| `weight-journal` | 0.1.2 | Records each editor's write in a separate hash-chained lane and merges the lanes into one canonical record set. Its chain verification is what makes a tampered lane a typed failure instead of a silent wrong answer. |
| `tensor-region-merge` | 0.1.1 | Merges the lanes' regions over the base state. Overlapping, divergent edits become reported conflicts carrying both sides' provenance; the crate never picks a winner. |
| `fidelity-cert` | 0.1.1 | Certifies the quantization error of a stored block: for every element, an exact rational interval that contains the error the format introduces. The certificate is recomputed from the bytes, not trusted from the encoder. |
| `interval-core` | 0.1.2 | Checked integer interval arithmetic. The kit accumulates the certified bounds into one interval and checks that interval against a declared error budget. |
| `verdict-weight` | 0.1.1 | Turns the journal evidence into a `verdict-log/run/v1` record: who edited, which bytes, how much was covered, and what the verdict was. |
| `manifest-audit-verifier` | 0.1.1 | Parses and checks the `MAV2` manifest: artifact digests, tree digests, registry agreement and cross-crate edges. The demo calls it as a library, never as a subprocess. |

## Why this crate breaks the zero-dependency default

Every leaf in the fleet is zero-dependency on purpose: the people who need
a hash-chained journal or a certified interval on a microcontroller with no
allocator and no network get exactly that, and a dependency would take it
away from them.

That rule is about the **leaves**, and this crate is not a leaf. A
composition crate that consumed nothing would prove nothing: the point of
this crate is to consume the published leaves, by version, through their
public APIs, and to show that the chain holds together. So the leaves keep
their zero-dependency property, and this crate carries the dependency edges
— one edge per leaf, in one place, visible in one `Cargo.toml`.

### Why the pins are exact

The `Cargo.toml` requirements are `=0.1.2`, `=0.1.1` and so on, not the
caret ranges the leaves use. The MAV2 manifest this crate emits names an
*exact* upstream version for every artifact, and an audit document that
names a version must name the version that was actually compiled in. With a
caret requirement, a patch release of a leaf would silently change what the
manifest claims. Exact pins make the claim true by construction. The
optional `gguf-mmap` dependency is the one exception: it is consumed as a
black box by version only and is not pinned in the manifest's `provides`
records (it is `declares`d, because the default build does not materialise
its bytes).

## The live-GGUF path [design-pending]

The optional `live-gguf` feature depends on `gguf-mmap` 0.1 — another
team's crate, consumed as a black box, never forked and never modified. It
ships a **thin read-only hook**: `weight_audit_kit::live::summarize_gguf`
opens a real GGUF file and reports its tensor directory (names, shapes,
dtypes, byte lengths).

That hook is all 0.1.0 ships, and the reason is honest: the mapping from a
GGUF file to the pipeline's byte space is not designed. Which file
offsets the journal's regions refer to, how a live write through
`/proc/<pid>/mem` is certified, and who owns the undo journal are three
open questions, and shipping a half-designed write path would be worse
than shipping none. The feature is marked `[design-pending]` in the module
docs for the same reason.

Note that `gguf-mmap` declares MSRV 1.74, so the `live-gguf` feature needs
rustc 1.74 or newer; the default feature set is verified on 1.70.

## Honest status

| Claim | Status |
|---|---|
| The six leaves compose into one chain | **Measured** at fixture level: 13 tests, deterministic, digest-pinned. |
| The composition works against a live engine | **Not claimed.** No stage has run against a running model. The tensor is synthetic; the editors are simulated. |
| The Q4_K super-block layout is certified | **Not claimed.** `fidelity-cert` 0.1.1 certifies the legacy 4-bit family (`Q4_0`), not the K-quants; the fixture uses `Q4_0`. The pipeline accepts any format `fidelity-cert` supports. |
| The manifest is checkable by a third party | **Measured**: `mav-verify`-equivalent check, in process, over the bytes on disk. |
| The `live-gguf` path is usable end to end | **Not claimed.** Read-only hook only; the design is pending. |

## Usage

```toml
[dependencies]
weight-audit-kit = "0.1"
```

```rust
use weight_audit_kit::pipeline::{run_pipeline, PipelineOptions};
use weight_audit_kit::{write_demo_tree, verify_demo_tree};

let artifacts = run_pipeline(&PipelineOptions::default())?;
write_demo_tree(std::path::Path::new("kit-demo"), &artifacts)?;
let outcome = verify_demo_tree(std::path::Path::new("kit-demo"))?;
assert!(outcome.ok);
# Ok::<(), weight_audit_kit::PipelineError>(())
```

The crate ships the resulting tree under `kit-demo/`; the golden test
compares a fresh run against it byte for byte, and the tree's canonical
fold is pinned by a digest.

The demo binary does the same thing and exits zero only when the
in-process verification is clean:

```text
$ weight-audit-demo --out kit-demo
$ weight-audit-demo --out kit-demo --tamper   # exits 1, names the tree node
```

## Name check

`weight-audit-kit` returned HTTP 404 from the crates.io API at build time
(the name is unclaimed). The root gate re-checks before any publish.

## Evidence labels

| Label | Meaning |
|---|---|
| [measured] | Numbers produced by this crate's own test suite in this workspace; see RESULTS.md |
| [proved: path] | Read directly in a cited file of this workspace or of a published crate |
| [unverified] | Not checkable here |

## Gates

`cargo test` (debug and release), `cargo clippy --all-targets -- -D warnings`,
`cargo fmt --check`, `cargo doc --no-deps` with `-D warnings`, `cargo package`,
and a build with `--features live-gguf`. MSRV is 1.70, verified on the
installed 1.70.0 toolchain. No publishing is done by this crate.

## Licence

MIT OR Apache-2.0.