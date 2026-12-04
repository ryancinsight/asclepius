# Asclepius backlog

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

<a id="asclepius-stable-qualification"></a>
## ASCLEPIUS-STABLE-QUALIFICATION — Stabilize both published crates [major] — todo

- priority: verification; milestone: M-1.0; basis: [reviewed default commit](https://github.com/ryancinsight/asclepius/commit/1c1069f7c0845dc042e2649723aab7d68668158c).
- Qualify the `no_std + alloc` response-law core and the Coeus gEUD adapter as a single versioned workspace. Both crates are published at 0.5.0. The source workspace still declares 0.5.0 and has moved the adapter's public Coeus types from 0.14 to 0.16.
- Release sequence — 0.6.0 → 1.0.0-alpha.1 → 1.0.0-beta.1 → 1.0.0-rc.1 → 1.0.0. [Milestone dependencies](backlog/milestones.md) · [Execution checklist](checklist.md#stable-release-checklist) · [Release scope](docs/adr/0002-release-scope-1-0.md) · [Evidence](gap_audit.md#incremental-release-baseline).

## 0.6.0 — Numerical correctness and provider compatibility

<a id="asc-num-025"></a>
## ASC-NUM-025 — Stabilize gEUD close to zero exponent [patch] — todo

- priority: correctness; milestone: M-law-oracles; owner: law core and adapter.
- Reproduce the confirmed cancellation in each crate. Establish one power-mean contract and use a numerically stable formulation in native precision. Verify positive and negative finite exponents, near-zero and adjacent representable exponents, equal and unequal doses, permitted zero doses, and large dose ratios. Verify tape value and derivative on the differentiable domain. Require an independent reference and an error bound tied to precision and conditioning. Keep the existing nonzero-exponent contract and record any necessary observable contract change for review.

<a id="asc-ver-018"></a>
## ASC-VER-018 — Qualify the Coeus gradient contract at its boundaries [patch] — todo

- priority: verification; milestone: M-law-oracles; owner: adapter; needs: ASC-NUM-025.
- Retain the merged positive nonuniform gradient checks for Sequential and Moirai. Reconcile the derivative derivation and finite-difference error budget with the measured step and value error. Cover uniform and nonuniform values, both exponent signs, typed input errors, and the zero-dose derivative domain. If the error contract must change, classify it and obtain ADR sign-off before opening the implementation item.

<a id="asc-rel-009"></a>
## ASC-REL-009 — Restore a registry-buildable 0.6.0 cohort [major] — blocked

- priority: correctness; milestone: M-law-oracles; owner: release maintainer and Coeus provider owner.
- The adapter exposes Coeus 0.16 types on `main`. The four direct Coeus packages are indexed only through 0.15.0. Prep can proceed now. Registry qualification resumes when the required, non-yanked Coeus 0.16 packages and their transitive dependencies resolve from crates.io.
- Require the adapter and direct Coeus callers to share the same Cargo package identity for public types. Qualify the two candidate archives in dependency order, update the adapter's sibling version alongside the workspace manifests and lockfile, and document migration from published Coeus 0.14 to the actual shipped version. Release sign-off covers the API break and the exact two-package workflow cohort before a version-bearing default-branch merge or other publishing trigger. Execute the [0.6.0 gates](checklist.md#060--execution).

<a id="asc-doc-024"></a>
## ASC-DOC-024 — Reconcile changelog entries to release receipts [patch] — todo

- priority: tightening; milestone: M-law-oracles; owner: release maintainer.
- Attribute the lower `Unreleased` entries using change commits and actual tag or registry archive reachability. Maintain one pending section and put the Coeus 0.14-to-0.16 migration, independent-insult correction, and delivered fixes into the 0.6.0 version commit. Update the README distribution versions and link the actual publish workflow.

## 1.0.0-alpha.1 — Resolve public contracts and complete qualification coverage

<a id="asc-arch-017"></a>
## ASC-ARCH-017 — Determine the stable adapter scalar and backend boundary [arch] — todo

- priority: architecture; milestone: M-gates-docs; owner: adapter and Helios planning; needs: ASC-REL-009.
- Coeus 0.16 exposes generic `Var<T, B>` and `BackendOps<T>`. Verify the complete released bounds for `div`, `pow`, `mean`, `mul`, CPU-addressable storage and reverse differentiation against the supported backend matrix. Decide whether to retain the qualified `f64` API or introduce a single native-precision generic API. Obtain ADR and design sign-off before opening implementation of any boundary change. If approved, migrate real callers, qualify values and gradients for each declared cell, and record the pre-1.0 migration. Finish the decision before beta.

<a id="asc-scope-021"></a>
## ASC-SCOPE-021 — Record ownership of adjacent radiotherapy models [patch] — todo

- priority: architecture; milestone: M-gates-docs; owner: law core and Helios analysis.
- Record a 1.0 scope disposition for linear-quadratic model with repair and repopulation, BED/EQD2, alpha-beta parameters, fractionation, and the Kutcher–Burman volume reduction. Qualify the existing uniform-dose Lyman law. Any proposal to add families requires its own reviewed design, oracle, and consumer commitment.

<a id="asc-doc-012"></a>
## ASC-DOC-012 — Cite primary references at the laws [patch] — todo

- priority: tightening; milestone: M-gates-docs; owner: both crates.
- Locate the model definition and validity assumptions for gEUD, TCP, NTCP, CEM43, and Arrhenius in each law's Rustdoc and cite the derivative basis in the adapter. Cite a DOI, PMID, or report section matching the equation and parameter conventions.

<a id="asc-ver-011"></a>
## ASC-VER-011 — Anchor Arrhenius damage to published kinetics [patch] — todo

- priority: verification; milestone: M-gates-docs; owner: law core; needs: ASC-DOC-012.
- Use published kinetic parameters and a cited absolute temperature example. Check constant-temperature damage against `t A exp(-Ea/(R T))` with a rounding bound, and verify equivalent typed units. Preserve the separate small-damage and survival tests.

<a id="asc-ver-013"></a>
## ASC-VER-013 — Anchor gEUD to a worked reference [patch] — todo

- priority: verification; milestone: M-gates-docs; owner: law core; needs: ASC-DOC-012.
- Reproduce a published worked value with the reference's dose weighting, exponent, and normalization conventions. Derive the allowed error from the source precision and evaluation precision. Preserve existing same-formula and analytical checks separately.

<a id="asc-ver-027"></a>
## ASC-VER-027 — Establish exact performance and allocation baselines [patch] — todo

- priority: verification; milestone: M-gates-docs; owner: both crates.
- Measure representative borrowed radiation arrays, streamed and borrowed thermal histories, caller-owned cumulative outputs, and adapter forward/backward execution on Sequential and Moirai. Record input shape, scalar, compiler, platform, allocation counts and timing distributions. Preserve zero allocations for the promised core paths and borrowed dose validation. Budget adapter tape allocations and throughput from measured noise and workload cost before freezing the gate.

<a id="asc-ver-016"></a>
## ASC-VER-016 — Run release compatibility and documentation gates for both crates [patch] — todo

- priority: verification; milestone: M-gates-docs; owner: repository CI.
- Preserve the delivered locked CI, MSRV and warning-denied Rustdoc. Establish exact-head `cargo-semver-checks` for both package surfaces using buildable published baselines. Ordinary PR CI names only the core and the reviewed head skipped SemVer. Run book and package checks as explicit promotion evidence even when path filters omit them.

<a id="asc-doc-014"></a>
## ASC-DOC-014 — Complete the book's owned model coverage [patch] — todo

- priority: tightening; milestone: M-gates-docs; owner: law core and adapter.
- Add executable thermal, composition, tissue-contract and adapter chapters. Use public entry points and typed units. The book CI branch has landed, so work can proceed.

<a id="asc-ver-015"></a>
## ASC-VER-015 — Make book snippets executable [patch] — todo

- priority: verification; milestone: M-gates-docs; owner: repository documentation; needs: ASC-DOC-014.
- Replace the five current `rust,ignore` fences with testable examples. Validate the rendered source, execute the snippets against the intended crate and check their values or typed failures.

<a id="asc-doc-019"></a>
## ASC-DOC-019 — Compile and check the canonical README example [patch] — todo

- priority: tightening; milestone: M-gates-docs; owner: law core.
- Share the README example source with a Cargo-checked path and assert the computed gEUD and TCP. Verify it builds from the published archive.

<a id="asc-lock-023"></a>
## ASC-LOCK-023 — Verify and consolidate first-party provider source identity [patch] — blocked

- priority: architecture; milestone: M-gates-docs; owner: dependency maintainers and Asclepius.
- The current workspace lock includes 29 names with both Git and registry sources. Trace each duplicated dependency with locked metadata and reverse trees. Consolidate upstream where types cross package seams. Reopen when a coherent Coeus/Apollo graph is available. By beta, require one identity per shared public type and either consolidate any private or development-only duplication or record its verified isolation and explicit disposition.

<a id="asc-pm-020"></a>
## ASC-PM-020 — Make ADR index regeneration usable from a standalone checkout [patch] — todo

- priority: tightening; milestone: M-gates-docs; owner: repository documentation and Atlas tooling.
- Point to the canonical Atlas generator invocation and revision. Confirm the generate/check instructions and the hosted ADR index gate.

## 1.0.0-beta.1, rc.1 and stable — Freeze, qualify and release

<a id="asc-ver-028"></a>
## ASC-VER-028 — Qualify every supported downstream route [patch] — todo

- priority: verification; milestone: M-beta; owner: Helios analysis/planning and Kwavers physics.
- Start from their default manifests and consume the exact candidate packages on the matched Coeus and Aequitas graph. In Helios, check typed dose-to-response and a planning gradient via Coeus. In Kwavers, check borrowed or streamed temperature-to-CEM43/Arrhenius outputs and independent-insult composition. Use actual components and analytical values. Repeat on the RC archives and published stable versions.

<a id="asc-rel-029"></a>
## ASC-REL-029 — Promote the frozen cohort to stable [major] — todo

- priority: verification; milestone: M-1.0; owner: release maintainer and independent reviewer; needs: ASC-VER-028.
- Freeze public signatures, types, features, MSRV, scalar/backend matrix, documented numerical/error contracts and provider requirements at beta. Evaluate both package API surfaces and apply the [exact-RC and final gates](checklist.md#100-rc1--closure). Publish core before adapter under release authority. Verify tag, checksum, registry dependency graph, clean consumers and Atlas qualification evidence for the exact published stable pair.

## Delivered evidence

| ID | Class | Evidence |
| --- | --- | --- |
| ASC-NUM-026 | [patch] | Arrhenius kill probability preserves small and subnormal values in native precision. |
| ASC-PERF-030 | [patch] | Both thermal laws share one monomorphized history loop with one finiteness check per prefix. Differential, allocation and throughput evidence is in the [thermal audit](gap_audit.md#thermal-execution). |
| ASC-REL-008 | [patch] | Core 0.4.0 and adapter 0.4.0 published and independently consumed. [Core](https://crates.io/crates/asclepius/0.4.0) · [Adapter](https://crates.io/crates/asclepius-coeus/0.4.0) |
| ASC-P1-001 | [arch] | Response laws and ownership established. [ADR 0001](docs/adr/0001-biological-response-boundary.md) |
| ASC-P1-002 | [arch] | Coeus gEUD adapter implemented and released. [Adapter](https://crates.io/crates/asclepius-coeus) |
| ASC-P1-003 | [arch] | Helios adopted the response laws and adapter. [Helios adoption](https://github.com/ryancinsight/helios/commit/4ce96b1) |
| ASC-P1-004 | [arch] | Kwavers adopted thermal response and composition. [Kwavers adoption](https://github.com/ryancinsight/kwavers/pull/301) |
| ASC-P1-005 | [arch] | Atlas registered the Asclepius provider. [Atlas registration](https://github.com/ryancinsight/atlas/commit/71cdc54) |
| ASC-P1-006 | [minor] | Borrowed and streamed temperature observations and increments share the integration kernel. [ADR 0001](docs/adr/0001-biological-response-boundary.md) |
| ASC-P1-007 | [patch] | Historical provider consolidation delivered. Current source overlap is tracked by ASC-LOCK-023. |
| ASC-LOCK-022 | [patch] | The reviewed lock has one registry source for `leto` and `leto-ops`. [Lock evidence](gap_audit.md#incremental-release-baseline) |
