# Asclepius execution checklist

**Release verification target — 0.6.0 for `asclepius` and `asclepius-coeus`**

The source workspace has advanced to 0.9.0. The 0.6.0 checks below refer
to the [published revisions](gap_audit.md#registry-verification-for-060).
[Backlog](backlog.md#asclepius-stable-qualification) · [Stable scope](docs/adr/0002-release-scope-1-0.md)

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

- [x] [patch] Verify normalized package manifests differ only in the package version for `asclepius-coeus 0.10.1`, `asclepius 0.10.2`. The shared `mnemosyne` key still selects `mnemosyne-memory` with defaults disabled.

## Stable release checklist

### 0.6.0 — Execution

- [x] [minor] Evaluate bounded direct concentration responses and check
  native-precision limits and exact power ratios in direct_response.
- [x] [minor] Confirm the provider ownership decision in ADR 0003 before promotion.

- [x] [patch] Record exact default revision, published package identities, provider sources, hosted checks, and observed correctness failures. [Audit](gap_audit.md#incremental-release-baseline)
- [x] [patch] ASC-NUM-025 — Both scalar precisions and both Coeus backends pass near-zero and adjacent-exponent regressions. Cover finite extremes, allowed zeros, and normalized power weights.
- [x] [patch] ASC-NUM-026 — The Arrhenius probability regression passes in binary32 and binary64, preserving small normal and adjacent subnormal values. The independent-insult regressions pass.
- [x] [patch] ASC-PERF-030 — The shared thermal kernel preserves ordered prefixes, typed failures and zero heap allocations. The release-mode benchmark compares the production baseline and candidate through the public entry points. [Thermal evidence](gap_audit.md#thermal-execution)
- [x] [patch] ASC-VER-018 — Use the normalized analytical adjoint and independent finite differences with explicit Taylor and roundoff bounds. Check adjacent powers, indexed input failures, zero-dose derivatives, gradient chaining and no-grad mode.
- [x] [minor] ASC-PERF-031 — Share the native-precision mapped evaluation and one Coeus node. Measure throughput and allocation against the reviewed baseline. [Evidence](gap_audit.md#geud-execution)
- [x] [major] ASC-REL-009 — Verify the [Coeus registry cohort](https://github.com/ryancinsight/Coeus/actions/runs/49467055961) and shared public package identities for the [breaking migration](CHANGELOG.md#060) under [ADR 0002](docs/adr/0002-release-scope-1-0.md).
- [ ] [patch] ASC-DOC-024 — Reconcile historical changelog entries to package evidence, update release documentation and prepare the 0.6.0 migration entry.
- [x] [major] ASC-REL-009 — Verify [both 0.6.0 archives and fresh consumers](gap_audit.md#registry-verification-for-060) with the indexed core and adapter. These post-publication checks do not establish a pre-publication rehearsal. For each promotion, run the [common gates](#common-promotion-gates), stage the adapter against the exact core archive and verify it against the indexed core before uploading the adapter.

### 1.0.0-alpha.1 — Execution

- [ ] [arch] ASC-ARCH-017 — Record the released Coeus scalar and backend matrix and obtain the ADR/design decision. Complete any approved native-precision change and caller migration before freeze. If the adapter stays `f64`, document the tested capability boundary in both crates.
- [ ] [patch] ASC-SCOPE-021 — Record model ownership and Lyman scope in the release ADR and align the docs.
- [ ] [patch] ASC-DOC-012, ASC-VER-011, ASC-VER-013 — Cite the law sources and pass independent worked gEUD and Arrhenius anchors. Replay TCP/NTCP closed forms, CEM43 reference points, thermal history equivalence, typed negative cases and both real adapter backends.
- [ ] [patch] ASC-VER-027 — Establish reproducible allocation and timing baselines for both crates and record the threshold derivation. Exercise the workloads and evidence required by Atlas.
- [ ] [patch] ASC-VER-016, ASC-DOC-014, ASC-VER-015, ASC-DOC-019, ASC-PM-020 — Execute the full book and README examples, both-crate SemVer, and ADR index checks. Confirm `no_std + alloc` for the core with a supported target and verify the adapter's declared feature and backend matrix.
- [ ] [patch] ASC-LOCK-023 — Resolve all shared public type identities in standalone and consumer graphs and account for private or dev-only duplicates.
- [ ] [major] Run the common gates on the alpha cohort and close all correctness and public-contract work before beta.

### 1.0.0-beta.1 — Closure

- [ ] [major] ASC-REL-029 — Freeze the public surface and behavioral contract for each crate, including Aequitas and Coeus types, domain and error semantics, scalar/backend support, features and MSRV. Review the final migration guide against the indexed 0.6.0 pair.
- [ ] [patch] ASC-VER-028 — Exercise Helios analysis/planning and Kwavers physics against the exact beta archives. Verify values, derivatives and release graph identity, then record revisions and checks.
- [ ] [major] Pass the common gates and independent review on the beta candidate. Carry only corrective changes into the RC. Reissue beta if a frozen contract must change.

### 1.0.0-rc.1 — Closure

- [ ] [major] ASC-REL-029 — Pass the common gates on the exact RC against the previous published line and compare against the beta freeze. Record any approved critical correction in the changelog and rerun affected gates on its replacement candidate.
- [ ] [patch] ASC-VER-028 — Run clean consumer and downstream qualification on the exact RC packages. Record the source SHA, checksums, dependency tree, performance results and required CI/review verdicts.
- [ ] [patch] Link the evidence bundle to Asclepius's applicable [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/74f75b73e4acca2d771bf80aef0a934dbb57ce21/docs/parity/repositories.json) and close every correctness and release gate before stable promotion.

### 1.0.0 — Closure

- [ ] [major] ASC-REL-029 — Run the common gates at the final exact SHA. Verify the diff from the accepted RC, including the version transition, dependency requirement, lockfile, changelog and package contents. Requalify any changed behavior or provider graph before promotion.
- [ ] [major] Under release authority, publish and verify the core first, then publish and verify the adapter. Check indexed versions, checksums, archive source revision, package contents and package-specific release tags. If the cohort publishes partially, inspect the registry and GitHub releases before resuming.
- [ ] [patch] ASC-VER-028 — Repeat fresh registry-only consumers and the real Helios/Kwavers integration checks on the stable pair. Update Atlas qualification with the exact reviewed provider and consumer evidence.

### Common promotion gates

- [ ] [patch] Record commands, exact candidate and baseline SHAs, features, compiler and outcomes. Run formatting, lock integrity, MSRV 1.95, pinned-toolchain checks, core no-default-features, warning-denied Clippy/Rustdoc, nextest with the 60-second bound, doctests, supply-chain checks, and applicable book, ADR index and Atlas board checks.
- [ ] [patch] Run domain, boundary, property, differential, layout, allocation and performance checks for the supported matrix. Verify the Atlas critical-feature inventory and applicable formal, fuzz, Miri and safety evidence. Substantiate inapplicable gates. Track skipped checks as outstanding evidence.
- [ ] [patch] Run `cargo-semver-checks` for **both** crates against the exact buildable registry baselines, plus a beta-to-RC and RC-to-stable comparison where applicable. Resolve every reported break through its version and approved migration, and record the actual executed verdict for each crate.
- [ ] [patch] Verify exact archives and normalized dependency requirements. In separate fresh projects outside the workspace, with no starting lockfile, `[patch]` or path overrides, exercise core alone and adapter with core and direct Coeus. Pin the candidate versions in those qualification consumers and inspect Cargo metadata and the generated lock for shared-source identity. For unpublished candidates, use the staged archives and repeat with crates.io after publication.
- [ ] [patch] Reconfirm required hosted checks, independent review and publishing triggers before a release action. Version-bearing changes update workspace version, sibling requirement, lockfile, changelog and the reviewed workflow cohort together. The current workflow listens to default-branch pushes and scheduled runs as well as release and validation events. Record release authority before arming the next cohort.
