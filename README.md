# weight-audit-kit

**Claim (falsifiable):** the weightloom stack composes into one auditable
chain — journal two editors' concurrent weight edits, merge their regions
with provenance, certify the quantization fidelity of what survives, emit a
`verdict-log/run/v1` record, and seal every artifact in a `MAV2` manifest
that verifies clean. Measured: the demo writes 7 artifacts, the manifest
verifies with 0/2 errors and 0 warnings, one flipped byte fails the same
check with 2/2 errors that name the tree node, and two runs of the same
input are byte-identical on 8/8 files. Threshold: 0 errors on the clean
tree, a non-zero exit on a one-byte tamper, byte-identical reruns. See
RESULTS.md.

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

0.2.0 re-pins the composition to the honesty-fixed leaves. The 0.1.0
manifest named `fidelity-cert` 0.1.1 and `interval-core` 0.1.2, the
versions before the G4 format-step correction and the interval-core
denominator honesty fix. A composition proof whose manifest names
pre-correction leaves is the claim-drift this crate exists to refuse.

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
| `fidelity-cert` | 0.1.2 | Certifies the quantization error of a stored block: for every element, an exact rational interval that contains the error the format introduces. The certificate is recomputed from the bytes, not trusted from the encoder. 0.1.2 is the G4 honesty fix: the format-step count is 14,231/100,000 at `> 1.00`, beside 0/100,000 at the unchanged `> 1.01` code gate. |
| `interval-core` | 0.1.3 | Checked integer interval arithmetic. The kit accumulates the certified bounds into one interval and checks that interval against a declared error budget. 0.1.3 is the README honesty fix: containment is 0/14,277 checked, beside 5,352/99,277 recorded ops that were not containment-checked. |
| `verdict-weight` | 0.1.1 | Turns the journal evidence into a `verdict-log/run/v1` record: who edited, which bytes, how much was covered, and what the verdict was. |
| `manifest-audit-verifier` | 0.1.1 | Parses and checks the `MAV2` manifest: artifact digests, tree digests, registry agreement and cross-crate edges. The demo calls it as a library, never as a subprocess. |

The 14,231/100,000 and 0/14,277 figures are the published leaves' own
README numbers, fetched from crates.io. This crate did not re-run those
campaigns. [verified-by-fetch]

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

The optional `live-gguf` feature depends on `gguf-mmap` 0.3 — another
team's crate, consumed as a black box, never forked and never modified. It
ships a **thin read-only hook**: `weight_audit_kit::live::summarize_gguf`
opens a real GGUF file and reports its tensor directory (names, shapes,
dtypes, byte lengths).

That hook is all 0.2.0 ships, and the reason is honest: the mapping from a
GGUF file to the pipeline's byte space is not designed. Which file
offsets the journal's regions refer to, how a live write through
`/proc/<pid>/mem` is certified, and who owns the undo journal are three
open questions, and shipping a half-designed write path would be worse
than shipping none. The feature is marked `[design-pending]` in the module
docs for the same reason. The live write path stays `[design-pending]`.

Note that `gguf-mmap` declares MSRV 1.74, so the `live-gguf` feature needs
rustc 1.74 or newer; the default feature set is verified on 1.70.

## Honest status

| Claim | Status |
|---|---|
| The six leaves compose into one chain | **Measured** at fixture level: deterministic, digest-pinned. See RESULTS.md for the test count. |
| The composition names the honesty-fixed leaves | **Measured**: the lockfile, the registry snapshot and the MAV2 `provides` pins name `fidelity-cert` 0.1.2 and `interval-core` 0.1.3. |
| The composition works against a live engine | **Not claimed.** No stage has run against a running model. The tensor is synthetic; the editors are simulated. |
| The Q4_K super-block layout is certified | **Not claimed.** `fidelity-cert` 0.1.2 certifies the legacy 4-bit family (`Q4_0`), not the K-quants; the fixture uses `Q4_0`. The pipeline accepts any format `fidelity-cert` supports. |
| The manifest is checkable by a third party | **Measured**: `mav-verify`-equivalent check, in process, over the bytes on disk. |
| The `live-gguf` path is usable end to end | **Not claimed.** Read-only hook only; the design is pending. |
| This crate re-measured the 100,000-block format-step campaign | **Not claimed.** That campaign belongs to `fidelity-cert` 0.1.2. |

## Usage

```toml
[dependencies]
weight-audit-kit = "0.2"
```

```rust
use weight_audit_kit::pipeline::{run_pipeline, PipelineOptions};
use weight_audit_kit::{write_demo_tree, verify_demo_tree};

let artifacts = run_pipeline(&PipelineOptions::default())?;
let dir = std::env::temp_dir().join("weight-audit-kit-readme-doctest");
write_demo_tree(&dir, &artifacts)?;
let outcome = verify_demo_tree(&dir)?;
assert!(outcome.ok);
assert_eq!(outcome.errors, 0);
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

`weight-audit-kit` 0.1.0 is published on crates.io. This 0.2.0 candidate
is not published by this crate; the root gate re-checks before any
publish. [verified-by-fetch]

## Evidence labels

| Label | Meaning |
|---|---|
| [measured] | Numbers produced by this crate's own test suite or demo run in this workspace; see RESULTS.md |
| [verified-by-fetch] | Read from crates.io or from a published crate tarball |
| [proved: path] | Read directly in a cited file of this workspace or of a published crate |
| [design] | Intended, not yet built |
| [inferred] | Follows from cited facts, not independently re-run here |
| [unverified] | Not checkable here |

## Gates

`cargo test --locked` (debug), `cargo +1.70.0 test --locked`,
`cargo +1.101.0 clippy --all-targets -- -D warnings`, `cargo fmt --check`,
and a build with `--features live-gguf`. MSRV is 1.70, inherited from the
composed required organs. No publishing is done by this crate.

## Licence

MIT OR Apache-2.0.
