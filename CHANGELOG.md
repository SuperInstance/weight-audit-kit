# Changelog

All notable changes to this project will be documented in this file.

## 0.2.0 — 2026-12-31

### Changed

- Re-pinned the composition to the honesty-fixed leaves:
  `fidelity-cert` `=0.1.2` (was `=0.1.1`) and `interval-core` `=0.1.3`
  (was `=0.1.2`). The MAV2 `provides` pins, the registry snapshot and
  the lockfile name those same versions.
- Widened the optional `live-gguf` hook from the `gguf-mmap` 0.1 line to
  the live 0.3 line. The hook stays read-only. The live write path stays
  `[design-pending]`.
- Re-ran the pipeline and re-pinned the committed `kit-demo` tree. The
  golden tree digest moved; both numbers are in RESULTS.md. Certificate
  bytes, journal bytes, the merge report and the verdict record did not
  move.

### Notes

- Crate version 0.2.0 because artifact digests moved. A composition
  proof whose manifest named the pre-correction leaves was the defect
  under repair.
- Existing kill tests were not re-tuned: the one-byte tamper still exits
  1 naming the tree node, and two runs stay byte-identical.
- MSRV 1.70, inherited from the composed required organs. The optional
  `live-gguf` feature needs 1.74, because `gguf-mmap` declares 1.74.
- The composition is proven at fixture level; nothing here has run
  against a live engine. See the README's "Honest status" table.
- `interval-core` 0.1.4 is not a pin of this release.
- `#![forbid(unsafe_code)]`.

## 0.1.0 — 2026-12-30

### Added

- `fixture`: deterministic synthetic tensor of quantized blocks, built from
  a fixed seed through a splitmix64 stream; every block is encoded with
  `fidelity-cert`'s public block API.
- `pipeline`: the five-stage audit chain — fixture, two hash-chained
  journal lanes, region merge with conflict provenance, fidelity
  certification against the stored bytes with the certified bounds
  accumulated into an `interval-core` interval and checked against a
  declared budget, and a `verdict-log/run/v1` record.
- `manifest`: the `MAV2` manifest, built to `manifest-audit-verifier`'s
  `docs/manifest-format.md` REV 2 — one `provides` pin and one `requires`
  edge per artifact, the shape-level relation edges, the `declares` edge
  for the optional live path, and one tree digest over the whole artifact
  directory.
- `verify`: the in-process `mav-verify`-equivalent check; the demo binary
  uses it and exits zero only when it is clean.
- `live` (feature `live-gguf`): a thin read-only hook over `gguf-mmap`
  0.1, marked `[design-pending]`.
- `weight-audit-demo`: writes the audit tree, verifies it in process, and
  with `--tamper` flips one byte and shows the failing verification.
- Test suite: happy path, three typed failure injections (journal tamper,
  merge conflict, certificate out of budget), double-run determinism, a
  golden tree digest, and the clean and tampered verifications.

### Notes

- MSRV 1.70, verified on the installed 1.70.0 toolchain. The optional
  `live-gguf` feature needs 1.74, because `gguf-mmap` declares 1.74.
- The composition is proven at fixture level; nothing here has run against
  a live engine. See the README's "Honest status" table.
- The dependency requirements are exact (`=0.1.2`), because the manifest
  this crate emits names exact upstream versions.
- `#![forbid(unsafe_code)]`.
