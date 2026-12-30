# RESULTS — weight-audit-kit 0.1.0

**Date:** 2026-12-30 AKST. **Toolchains:** rustc 1.70.0 (MSRV run),
1.99.1 (gate runs). **Host:** x86_64-unknown-linux-gnu.

Every number below was produced by the commands quoted next to it, in this
workspace, on the tree as committed.

## The claim, and the falsifiable gate

**Claim:** the weightloom stack composes into one auditable chain.

**Gate:** the demo writes the audit tree, then verifies it with the
`manifest-audit-verifier` crate called as a library. It exits zero only
when that check is clean. A one-byte tamper of one artifact must make the
same check fail with a non-zero exit that names the tree node. Two runs of
the same input must produce byte-identical artifacts.

## [measured] Clean run

```text
$ cargo run --quiet -- --out /tmp/kitdemo
wrote 7 artifacts + manifest.mav under /tmp/kitdemo
  actors: [1, 2], records: 2, applied regions: 2, conflicts: 0, certified blocks: 2
  accumulated certified error: 7568623616 (budget 1099511627776)
MAV-REPORT-2
manifests: 1
manifest manifest.mav subject=weight-audit-kit@0.1.0 schema=weight-audit-kit/manifest/v1 generated_ms=1767225600000 provides=7 requires=7 declares=1 relations=2 trees=1
pin manifest.mav weight-journal@0.1.2 artifacts/journal-actor-1.wj sha256=0db25e25c8b6f2789c4718fa18fdc9b7964db90f073d9e5bbfcf5706ecfc90f2
pin manifest.mav weight-journal@0.1.2 artifacts/journal-actor-2.wj sha256=2bdf52fa653d77b962579e7f2a49bb5908898dee6b871db50f47a0f478be5aaa
pin manifest.mav weight-journal@0.1.2 artifacts/merged-journal.wjm sha256=be6cb510be050b1cc554d3bbd308ab0833e70a62debef651282acb4f6fc6441e
pin manifest.mav tensor-region-merge@0.1.1 artifacts/merge-report.json sha256=8242a2dc81839dd23de2b64b0d6dc6d783783cb8f4ab8ceb30d43d46426a57e9
pin manifest.mav fidelity-cert@0.1.1 artifacts/certificates.jsonl sha256=4060015ecc786e98ffc57d240eb50e412f2da0283f8dc02c3f9f2556437d10e2
pin manifest.mav verdict-weight@0.1.1 artifacts/verdict.jsonl sha256=638ff5082b041941b107591dcdd5123bd172eea0a28aa8dbf082e6745b2d00a3
pin manifest.mav manifest-audit-verifier@0.1.1 artifacts/registry-snapshot.txt sha256=6e981bc986d62f2044fb5ad1f89d2e62f8d6fccddba37542dc3ac066ec4d7a1c
... 7 requires edges, 1 declares edge, 2 relation edges ...
tree manifest.mav tree kit-demo-artifacts root=artifacts files=7 sha256=c407bee3b96900330e03c305d102769c709db1776c50b75cd28b8ce2d595eb36
errors: 0
warnings: 0
verification: clean (0 warning(s))
$ echo $?
0
```

The same tree is committed under `kit-demo/` in this crate, and the tree
digest above is the golden pin in `tests/demo_golden.rs`.

## [measured] One-byte tamper

```text
$ cargo run --quiet -- --out /tmp/kitdemo --tamper
tampered: flipped one bit in /tmp/kitdemo/artifacts/merge-report.json
...
errors: 2
error DIGEST-MISMATCH manifest.mav:11 tensor-region-merge artifact=artifacts/merge-report.json expected sha256 8242a2dc81839dd23de2b64b0d6dc6d783783cb8f4ab8ceb30d43d46426a57e9 but artifacts/merge-report.json hashes to ef15cbbe3040857ebd5950258dad369dfcaf0721d76a584ba509be35c58d819c (708 bytes)
error TREE-DIGEST-MISMATCH manifest.mav:22 kit-demo-artifacts artifact=artifacts expected sha256 c407bee3b96900330e03c305d102769c709db1776c50b75cd28b8ce2d595eb36 but tree kit-demo-artifacts under artifacts hashes to 8300c97842ef85fdb7d330914d4c57f0d473635a0913aabe0896450574f3917d (7 files)
verification: 2 error(s)
$ echo $?
1
```

The failure names the artifact (`artifacts/merge-report.json`) *and* the
tree node (`kit-demo-artifacts`). The same behaviour is asserted in
`tests/pipeline.rs::one_byte_tamper_fails_verification`.

## [measured] Determinism

`tests/pipeline.rs::two_runs_are_byte_identical` runs the pipeline twice
and compares every artifact byte-for-byte: both lanes, the merged journal,
the merge report, the certificates, the verdict record, the registry
snapshot, the report struct, and the manifest text. All identical.

`tests/demo_golden.rs` goes further: it compares a fresh run against the
**committed** `kit-demo/` tree, file by file, and pins the whole tree's
canonical fold:

```text
c407bee3b96900330e03c305d102769c709db1776c50b75cd28b8ce2d595eb36
```

That value is the same number the manifest's `tree` directive carries.

## [measured] Test suite

```text
$ cargo test
running 0 tests   (lib)
running 0 tests   (bin)
running 4 tests   (tests/demo_golden.rs)
running 9 tests   (tests/pipeline.rs)
test result: ok. 13 passed; 0 failed
```

The nine pipeline tests are: the happy path (2 actors, 2 applied regions,
0 conflicts, 2 certified blocks, 64 certified element intervals, 36 of 72
bytes covered), and one test per failure injection — a tampered journal
lane (`PipelineError::JournalTampered { lane: 1, index: 0 }`), a merge
conflict (`PipelineError::MergeConflict { region_conflicts: 1,
journal_conflicts: 1, first_overlap: Some((0, 18)) }`) and a certificate
out of budget (`PipelineError::CertOutOfBound { block: 0, budget_hex:
"0x1" }`) — plus the determinism test, the clean verification test, the
tamper test, the manifest-pinning test and the layout test.

The four golden tests are: the tree's canonical fold against the pinned
digest, the manifest's `tree` line against the same digest, the committed
tree against a fresh run, and the committed tree's clean verification.

## [measured] Dependency tree

```text
$ cargo tree
weight-audit-kit v0.1.0
├── fidelity-cert v0.1.1
│   └── interval-core v0.1.2
├── interval-core v0.1.2
├── manifest-audit-verifier v0.1.1
├── tensor-region-merge v0.1.1
├── verdict-weight v0.1.1
└── weight-journal v0.1.2
```

All six leaves are zero-dependency crates except `fidelity-cert`, which
depends on `interval-core`; the tree has no third-party dependency at all.
`gguf-mmap` appears only under the `live-gguf` feature.

## [measured] MSRV

```text
$ cargo +1.70.0 build
$ cargo +1.70.0 test
    Finished test [unoptimized + debuginfo] target(s)
test result: ok. 13 passed; 0 failed
```

The crate declares `rust-version = "1.70"`, which is the maximum of the
MSRVs of the six required dependencies (all 1.70). The optional
`live-gguf` feature pulls in `gguf-mmap`, whose own MSRV is 1.74, so that
feature is verified on a newer toolchain; the default feature set is
verified on 1.70.0.

## [measured] Gates

| Gate | Command | Result |
|---|---|---|
| Tests, debug | `cargo test` | pass (13 tests) |
| Tests, release | `cargo test --release` | pass |
| Lints | `cargo clippy --all-targets -- -D warnings` | clean |
| Formatting | `cargo fmt --check` | clean |
| Documentation | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | clean |
| Packaging | `cargo package` | 26 files packaged; the package builds from the tarball |
| Optional feature | `cargo build --features live-gguf` | builds; resolves `gguf-mmap` 0.1.2 from the registry |

## Limits, stated plainly

- The composition is proven at **fixture level**. No stage has run against
  a live engine; the tensor is synthetic and the editors are simulated.
- The fixture uses `Q4_0`, the legacy 4-bit block family. `fidelity-cert`
  0.1.1 does not model the `Q4_K` super-block layout, so the kit does not
  certify it and does not claim to.
- The `live-gguf` feature is a read-only directory summary. The design of
  the live path is pending, and the feature is marked `[design-pending]`.
- The manifest's `generated_ms` is a fixed constant, not a clock reading.
  That is what makes the artifacts byte-identical across runs; it also
  means the manifest does not record when the run happened.
- The registry snapshot is a file the kit ships. It records the crates.io
  state as of 2026-12-30; the verifier performs no network access, by
  design.
- The `provides` pins name the *producer* of each artifact (the leaf
  crate), not the kit. The kit is named as the consumer on every
  `requires` edge.