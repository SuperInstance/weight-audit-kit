# PRE-REGISTRATION — weight-audit-kit honesty-leaf re-pin

Frozen before any candidate implementation test and before any post-repin
pipeline run. Worktree branch: `grok/grok5-kit-refine-20270101`.
This file is not edited after its sha256 is recorded. Kill text is never
retuned.

Published crate under repair: `weight-audit-kit` 0.1.0.
Candidate pins (published registry versions only):

- `fidelity-cert` `=0.1.2` (was `=0.1.1`)
- `interval-core` `=0.1.3` (was `=0.1.2`)
- `gguf-mmap` live `0.3` line, read-only hook only (was `0.1`)
- `interval-core` 0.1.4 is out of scope even if a local candidate exists

## Defect already named (before this freeze)

The 0.1.0 composition proof pins and its MAV2 manifest name
`fidelity-cert` 0.1.1 and `interval-core` 0.1.2. Those are the versions
before the G4 format-step correction (14,231/100,000 blocks escape one
format step) and the interval-core denominator honesty fix. A composition
proof whose manifest names pre-correction leaves is claim-drift.

[verified-by-fetch] crates.io on 2027-01-01: `fidelity-cert` max 0.1.2
(MSRV 1.70), `interval-core` max 0.1.3 (MSRV 1.70), `gguf-mmap` max 0.3.0
(MSRV 1.74), `weight-audit-kit` max 0.1.0. `interval-core` 0.1.4 is not
published.

[proved: published tarball] `fidelity-cert` 0.1.2 `src/` is byte-identical
to 0.1.1 `src/`; the 0.1.2 change is the MVP harness label and the
RESULTS/README format-step pair 14,231/100,000 at `> 1.00` beside
0/100,000 at `> 1.01`. `interval-core` 0.1.3 `src/` and `tests/` are
byte-identical to 0.1.2; the 0.1.3 change is the README containment
denominator. The kit's `live.rs` calls (`GgufFile::open`, `tensors`,
`name`, `dims`, `dtype.name()`, `byte_len()`, `version()`,
`architecture()`) are present on `gguf-mmap` 0.3.0.

## Baseline committed-tree digests (0.1.0, frozen)

Tree digest:

```
c407bee3b96900330e03c305d102769c709db1776c50b75cd28b8ce2d595eb36
```

Artifact and manifest SHA-256:

```
4060015ecc786e98ffc57d240eb50e412f2da0283f8dc02c3f9f2556437d10e2  artifacts/certificates.jsonl
0db25e25c8b6f2789c4718fa18fdc9b7964db90f073d9e5bbfcf5706ecfc90f2  artifacts/journal-actor-1.wj
2bdf52fa653d77b962579e7f2a49bb5908898dee6b871db50f47a0f478be5aaa  artifacts/journal-actor-2.wj
8242a2dc81839dd23de2b64b0d6dc6d783783cb8f4ab8ceb30d43d46426a57e9  artifacts/merge-report.json
be6cb510be050b1cc554d3bbd308ab0833e70a62debef651282acb4f6fc6441e  artifacts/merged-journal.wjm
6e981bc986d62f2044fb5ad1f89d2e62f8d6fccddba37542dc3ac066ec4d7a1c  artifacts/registry-snapshot.txt
638ff5082b041941b107591dcdd5123bd172eea0a28aa8dbf082e6745b2d00a3  artifacts/verdict.jsonl
84bafe13612f218333767b96926fe7526f1bef554461b9b992af7a91342aaa9f  manifest.mav
```

If ANY artifact digest or the tree digest moves, RESULTS and the report
disclose old->new with both numbers, the golden is re-pinned in the same
release, and the crate version is 0.2.0. If none moves, the crate version
is 0.1.1 and RESULTS states that explicitly. Golden re-pin is not a kill
retune.

## Kills (frozen; never retuned)

**K1. One-byte tamper still fails and names the tree node.** After a
default pipeline run writes the audit tree, flipping one byte of
`artifacts/merge-report.json` MUST make in-process verification fail.
The verifier report MUST contain `TREE-DIGEST-MISMATCH`, MUST name the
tree node `kit-demo-artifacts`, and MUST name the artifact
`artifacts/merge-report.json`. The demo binary with `--tamper` MUST exit
1. The existing test
`tests/pipeline.rs::one_byte_tamper_fails_verification` is not edited,
not weakened, and not given a new tolerance.

**K2. Two runs are byte-identical.** Two default pipeline runs MUST
produce identical lanes, merged journal, merge report, certificates,
verdict, registry snapshot, report struct, and manifest text. The
existing test `tests/pipeline.rs::two_runs_are_byte_identical` is not
edited, not weakened, and not given a new tolerance.

**K3. Existing suite kills stay.** The 0.1.0 typed-failure injections
stay as written: journal tamper (`JournalTampered { lane: 1, index: 0 }`),
merge conflict (`region_conflicts: 1`, `journal_conflicts: 1`,
`first_overlap: Some((0, 18))`), certificate out of bound
(`block: 0`, `budget_hex: "0x1"`). Happy-path counts stay: 2 actors, 2
records, 2 applied regions, 0 conflicts, 2 certified blocks, 64 certified
elements, 36/72 bytes covered. Those assertions are not retuned after
measurement.

## Non-goals (frozen)

- Public API, verdicts, and wire codes stay unchanged unless a defect
  fix forces a move; any such move is disclosed old->new with both
  numbers.
- Live GGUF write path stays `[design-pending]`. The `live-gguf` feature
  remains a read-only tensor-directory hook. No patch, no `/proc` write,
  no undo journal.
- Leaves stay composed by published crates.io version. No path
  dependency on an unpublished leaf. No third-party crate is added.
- `#![forbid(unsafe_code)]` stays.
- Default MSRV inherits from the composed required organs (1.70). The
  optional `live-gguf` feature inherits `gguf-mmap` 1.74.
- Nothing is published. crates.io `weight-audit-kit` remains 0.1.0 until
  root publishes.
- Existing kill tests are not re-tuned.

## Re-test order

1. Record the sha256 of this file.
2. Re-pin the honesty-fixed leaves and widen the read-only `gguf-mmap`
   hook to the 0.3 line.
3. Re-run the pipeline and re-gate the committed `kit-demo` tree.
4. Run the gates. Record measured numbers with denominators. Do not edit
   this kill text after seeing results.
