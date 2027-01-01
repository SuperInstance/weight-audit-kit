# RESULTS — weight-audit-kit 0.2.0

**Date:** 2026-12-31 AKST. **Toolchains:** rustc 1.70.0 (MSRV run),
1.74.0 (`live-gguf` feature), 1.99.1 (stable gate), 1.101.0 (clippy).
**Host:** x86_64-unknown-linux-gnu.

Every number below was produced by the commands quoted next to it, in this
workspace, on the tree as committed. PRE-REGISTRATION.md sha256
`cf096d94d8d452f12e3c29147247e89f692095d5a8b06acfad6c575fc429f132` was
recorded before the first candidate test and was not edited afterwards.

## The claim, and the falsifiable gate

**Claim:** the weightloom stack composes into one auditable chain, and the
composition names the honesty-fixed leaves.

**Gate:** the demo writes the audit tree, then verifies it with the
`manifest-audit-verifier` crate called as a library. It exits zero only
when that check is clean. A one-byte tamper of one artifact must make the
same check fail with a non-zero exit that names the tree node. Two runs of
the same input must produce byte-identical artifacts.

## [measured] Digest moves, old -> new

The leaf re-pin moved two artifact digests and the tree digest. Certificate
bytes, journal bytes, the merge report and the verdict record did not
move. The crate version is 0.2.0 because those digests moved.

| Object | 0.1.0 | 0.2.0 |
|---|---|---|
| `artifacts/certificates.jsonl` | `4060015ecc786e98ffc57d240eb50e412f2da0283f8dc02c3f9f2556437d10e2` | `4060015ecc786e98ffc57d240eb50e412f2da0283f8dc02c3f9f2556437d10e2` (unchanged, 1/1) |
| `artifacts/journal-actor-1.wj` | `0db25e25c8b6f2789c4718fa18fdc9b7964db90f073d9e5bbfcf5706ecfc90f2` | `0db25e25c8b6f2789c4718fa18fdc9b7964db90f073d9e5bbfcf5706ecfc90f2` (unchanged, 1/1) |
| `artifacts/journal-actor-2.wj` | `2bdf52fa653d77b962579e7f2a49bb5908898dee6b871db50f47a0f478be5aaa` | `2bdf52fa653d77b962579e7f2a49bb5908898dee6b871db50f47a0f478be5aaa` (unchanged, 1/1) |
| `artifacts/merge-report.json` | `8242a2dc81839dd23de2b64b0d6dc6d783783cb8f4ab8ceb30d43d46426a57e9` | `8242a2dc81839dd23de2b64b0d6dc6d783783cb8f4ab8ceb30d43d46426a57e9` (unchanged, 1/1) |
| `artifacts/merged-journal.wjm` | `be6cb510be050b1cc554d3bbd308ab0833e70a62debef651282acb4f6fc6441e` | `be6cb510be050b1cc554d3bbd308ab0833e70a62debef651282acb4f6fc6441e` (unchanged, 1/1) |
| `artifacts/verdict.jsonl` | `638ff5082b041941b107591dcdd5123bd172eea0a28aa8dbf082e6745b2d00a3` | `638ff5082b041941b107591dcdd5123bd172eea0a28aa8dbf082e6745b2d00a3` (unchanged, 1/1) |
| `artifacts/registry-snapshot.txt` | `6e981bc986d62f2044fb5ad1f89d2e62f8d6fccddba37542dc3ac066ec4d7a1c` | `aa061a92f4a17bc6a6da057c959d76fb254e91bdb16d7fc61ab1d7a86be1b058` |
| tree `kit-demo-artifacts` | `c407bee3b96900330e03c305d102769c709db1776c50b75cd28b8ce2d595eb36` | `019cb7f8969f63fab4e63bcaf831ee878928ac0f8c55df11cef9935b8d124a7e` |
| `manifest.mav` | `84bafe13612f218333767b96926fe7526f1bef554461b9b992af7a91342aaa9f` | `eef8d3ecf872f0631193aa4213b78a3c64e75dc36c4358883a68d1632f9eb443` |

6/7 artifact digests stayed put. 1/7 artifact digest moved
(`registry-snapshot.txt`), which moved the tree digest. The manifest
digest moved because it names the new leaf versions, the new tree digest
and `weight-audit-kit@0.2.0`.

The golden pin in `tests/demo_golden.rs` was re-pinned in this same
release from
`c407bee3b96900330e03c305d102769c709db1776c50b75cd28b8ce2d595eb36` to
`019cb7f8969f63fab4e63bcaf831ee878928ac0f8c55df11cef9935b8d124a7e`.

## [measured] Clean run

```text
$ cargo run --quiet --locked -- --out /home/proart/tmp/kit-repin-0.2.0
wrote 7 artifacts + manifest.mav under /home/proart/tmp/kit-repin-0.2.0
  actors: [1, 2], records: 2, applied regions: 2, conflicts: 0, certified blocks: 2
  accumulated certified error: 7568623616 (budget 1099511627776)
MAV-REPORT-2
manifests: 1
manifest manifest.mav subject=weight-audit-kit@0.2.0 schema=weight-audit-kit/manifest/v1 generated_ms=1767225600000 provides=7 requires=7 declares=1 relations=2 trees=1
pin manifest.mav weight-journal@0.1.2 artifacts/journal-actor-1.wj sha256=0db25e25c8b6f2789c4718fa18fdc9b7964db90f073d9e5bbfcf5706ecfc90f2
pin manifest.mav weight-journal@0.1.2 artifacts/journal-actor-2.wj sha256=2bdf52fa653d77b962579e7f2a49bb5908898dee6b871db50f47a0f478be5aaa
pin manifest.mav weight-journal@0.1.2 artifacts/merged-journal.wjm sha256=be6cb510be050b1cc554d3bbd308ab0833e70a62debef651282acb4f6fc6441e
pin manifest.mav tensor-region-merge@0.1.1 artifacts/merge-report.json sha256=8242a2dc81839dd23de2b64b0d6dc6d783783cb8f4ab8ceb30d43d46426a57e9
pin manifest.mav fidelity-cert@0.1.2 artifacts/certificates.jsonl sha256=4060015ecc786e98ffc57d240eb50e412f2da0283f8dc02c3f9f2556437d10e2
pin manifest.mav verdict-weight@0.1.1 artifacts/verdict.jsonl sha256=638ff5082b041941b107591dcdd5123bd172eea0a28aa8dbf082e6745b2d00a3
pin manifest.mav manifest-audit-verifier@0.1.1 artifacts/registry-snapshot.txt sha256=aa061a92f4a17bc6a6da057c959d76fb254e91bdb16d7fc61ab1d7a86be1b058
... 7 requires edges, 1 declares edge, 2 relation edges ...
tree manifest.mav tree kit-demo-artifacts root=artifacts files=7 sha256=019cb7f8969f63fab4e63bcaf831ee878928ac0f8c55df11cef9935b8d124a7e
errors: 0
warnings: 0
verification: clean (0 warning(s))
$ echo $?
0
```

The same tree is committed under `kit-demo/` in this crate, and the tree
digest above is the golden pin in `tests/demo_golden.rs`. Coverage of the
default fixture is 36/72 bytes. Accumulated certified error stayed
7568623616 against budget 1099511627776.

## [measured] One-byte tamper (K1)

```text
$ cargo run --quiet --locked -- --out /home/proart/tmp/kit-repin-0.2.0-tamper --tamper
tampered: flipped one bit in /home/proart/tmp/kit-repin-0.2.0-tamper/artifacts/merge-report.json
...
errors: 2
error DIGEST-MISMATCH manifest.mav:11 tensor-region-merge artifact=artifacts/merge-report.json expected sha256 8242a2dc81839dd23de2b64b0d6dc6d783783cb8f4ab8ceb30d43d46426a57e9 but artifacts/merge-report.json hashes to ef15cbbe3040857ebd5950258dad369dfcaf0721d76a584ba509be35c58d819c (708 bytes)
error TREE-DIGEST-MISMATCH manifest.mav:22 kit-demo-artifacts artifact=artifacts expected sha256 019cb7f8969f63fab4e63bcaf831ee878928ac0f8c55df11cef9935b8d124a7e but tree kit-demo-artifacts under artifacts hashes to f878fa6fa85cb425e85c632e227ce03d612db7f26f5efbe9ae7377f7d06a08a2 (7 files)
verification: 2 error(s)
$ echo $?
1
```

K1 held: 1/1 tamper run exited 1, named `kit-demo-artifacts`, and named
`artifacts/merge-report.json`. The failure reports 2/2 errors. The same
behaviour is asserted in
`tests/pipeline.rs::one_byte_tamper_fails_verification`, which was not
edited.

## [measured] Determinism (K2)

`tests/pipeline.rs::two_runs_are_byte_identical` runs the pipeline twice
and compares every artifact byte-for-byte: both lanes, the merged journal,
the merge report, the certificates, the verdict record, the registry
snapshot, the report struct, and the manifest text. All identical. The
test was not edited.

A second demo run to `/home/proart/tmp/kit-repin-0.2.0-rerun` matched the
first clean tree on 8/8 files (7 artifacts + `manifest.mav`).

`tests/demo_golden.rs` compares a fresh run against the **committed**
`kit-demo/` tree, file by file, and pins the whole tree's canonical fold:

```text
019cb7f8969f63fab4e63bcaf831ee878928ac0f8c55df11cef9935b8d124a7e
```

That value is the same number the manifest's `tree` directive carries.

## [measured] Test suite

```text
$ cargo test --locked
running 0 tests   (lib)
running 0 tests   (bin)
running 4 tests   (tests/demo_golden.rs)
running 9 tests   (tests/pipeline.rs)
running 1 test    (README doctest)
test result: ok. 14 passed; 0 failed
```

14/14 on stable rustc 1.99.1. 14/14 on rustc 1.70.0.

The nine pipeline tests are: the happy path (2 actors, 2 applied regions,
0 conflicts, 2 certified blocks, 64 certified element intervals, 36 of 72
bytes covered), and one test per failure injection — a tampered journal
lane (`PipelineError::JournalTampered { lane: 1, index: 0 }`), a merge
conflict (`PipelineError::MergeConflict { region_conflicts: 1,
journal_conflicts: 1, first_overlap: Some((0, 18)) }`) and a certificate
out of budget (`PipelineError::CertOutOfBound { block: 0, budget_hex:
"0x1" }`) — plus the determinism test, the clean verification test, the
tamper test, the manifest-pinning test and the layout test. Those kill
assertions were not re-tuned.

The four golden tests are: the tree's canonical fold against the pinned
digest, the manifest's `tree` line against the same digest, the committed
tree against a fresh run, and the committed tree's clean verification.

The README example is compiled as a doctest (1/1).

## [measured] Dependency tree

```text
$ cargo tree --locked
weight-audit-kit v0.2.0
├── fidelity-cert v0.1.2
│   └── interval-core v0.1.3
├── interval-core v0.1.3
├── manifest-audit-verifier v0.1.1
├── tensor-region-merge v0.1.1
├── verdict-weight v0.1.1
└── weight-journal v0.1.2
```

All six required leaves resolve to the pinned published versions.
`gguf-mmap` appears only under the `live-gguf` feature and resolves to
0.3.0. The tree has no third-party dependency. `interval-core` 0.1.4 is
not in the lockfile.

## [measured] MSRV

```text
$ cargo +1.70.0 test --locked
test result: ok. 14 passed; 0 failed
```

The crate declares `rust-version = "1.70"`, which is the maximum of the
MSRVs of the six required dependencies (all 1.70). The optional
`live-gguf` feature pulls in `gguf-mmap` 0.3.0, whose own MSRV is 1.74;
`cargo +1.74.0 build --locked --features live-gguf` succeeded. The default
feature set is verified on 1.70.0.

## [measured] Gates

| Gate | Command | Result |
|---|---|---|
| Tests, stable | `cargo test --locked` | pass (14/14) |
| Tests, MSRV | `cargo +1.70.0 test --locked` | pass (14/14) |
| Lints | `cargo +1.101.0 clippy --all-targets --locked -- -D warnings` | clean |
| Lints, live-gguf | `cargo +1.101.0 clippy --all-targets --locked --features live-gguf -- -D warnings` | clean |
| Formatting | `cargo fmt --check` | clean |
| Optional feature | `cargo build --locked --features live-gguf` | builds; resolves `gguf-mmap` 0.3.0 |
| Optional feature, 1.74 | `cargo +1.74.0 build --locked --features live-gguf` | builds |

## [verified-by-fetch] Leaf honesty numbers this composition now names

These are the published leaves' own README figures. This crate did not
re-run those campaigns.

- `fidelity-cert` 0.1.2: format-step escapes 14,231/100,000 at `> 1.00`,
  beside 0/100,000 at the unchanged `> 1.01` code gate.
- `interval-core` 0.1.3: containment 0/14,277 checked, beside
  5,352/99,277 recorded ops not containment-checked.

## Limits, stated plainly

- The composition is proven at **fixture level**. No stage has run against
  a live engine; the tensor is synthetic and the editors are simulated.
- The fixture uses `Q4_0`, the legacy 4-bit block family. `fidelity-cert`
  0.1.2 does not model the `Q4_K` super-block layout, so the kit does not
  certify it and does not claim to.
- The `live-gguf` feature is a read-only directory summary over
  `gguf-mmap` 0.3. The live write path is pending, and the feature is
  marked `[design-pending]`. [design]
- The manifest's `generated_ms` is a fixed constant, not a clock reading.
  That is what makes the artifacts byte-identical across runs; it also
  means the manifest does not record when the run happened.
- The registry snapshot is a file the kit ships. It records the crates.io
  state as of 2026-12-31; the verifier performs no network access, by
  design.
- The `provides` pins name the *producer* of each artifact (the leaf
  crate), not the kit. The kit is named as the consumer on every
  `requires` edge.
- Downstream citation documents that still name `weight-audit-kit` 0.1.0
  and `fidelity-cert` 0.1.1 are outside this crate. This release does not
  rewrite them.
