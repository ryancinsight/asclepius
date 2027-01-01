# Asclepius release audit

## [patch] Workspace dependencies

The shared `mnemosyne` key still selects `mnemosyne-memory` with defaults disabled. Before versioning, locked metadata matched the base byte for byte across default, no-default and all features. The Atlas guard detected changes to the published original manifests.

## Direct pharmacodynamic response

The 0.6.0 core adds a statically dispatched, allocation-free Hill
curve under [ADR 0003](docs/adr/0003-direct-response.md), generic over the
Aequitas dimension of its midpoint and observation (#153). On the integer
grid a,b = 1..32 and h = 1..4, 3a^h and 4(a^h+b^h) fit in 24 bits.
Only the final division rounds in the oracle. For the log-space path the
logistic derivative in log odds is at most 1/4. With native log and exp
within two ulps, log magnitude below 4, slope at most 4 and ceiling 3/4,
the log, ratio, product and output rounding fit the eight-epsilon absolute
budget. This is a tested library accuracy assumption. The extreme ratio
case uses three independent square roots and a relative budget of 512
epsilon for log magnitudes below 1024 and slope 1/8. Tiny positive
responses rounded to zero produce a typed error. A pressure instantiation
matches a concentration one bit for bit, and the #153 overflow inputs
(1e200 squared, 1e7 Pa at n = 50, a 1e7 Pa threshold at n = 45) stay
bounded or fail loudly.

The first PR run rejected the yanked 1.0.229 Serde family. Updating only
serde, serde_core and serde_derive to 1.0.230 cleared cargo deny locally.

The original [planner](https://github.com/ryancinsight/asclepius/actions/runs/48731578432)
rejected the old 0.5.0 allowlist. [PR #157](https://github.com/ryancinsight/asclepius/pull/157)
corrected the cohort. [PR #163](https://github.com/ryancinsight/asclepius/pull/163)
landed the revision used to publish the adapter.

## Registry verification for 0.6.0

[Issue #151](https://github.com/ryancinsight/asclepius/issues/151) required
both packages. The [core release](https://github.com/ryancinsight/asclepius/actions/runs/49289868815)
preceded the [Coeus CPU cohort](https://github.com/ryancinsight/Coeus/actions/runs/49467055961).
The [adapter push](https://github.com/ryancinsight/asclepius/actions/runs/49729735665)
failed at publication. The [scheduled release](https://github.com/ryancinsight/asclepius/actions/runs/49736905407)
on the same commit passed the release SemVer gate and published the adapter.
The [core CI](https://github.com/ryancinsight/asclepius/actions/runs/49289867975)
and [adapter CI](https://github.com/ryancinsight/asclepius/actions/runs/49729735534)
both passed on their respective release commits.

| Archive | Tagged revision | SHA-256 |
| --- | --- | --- |
| [asclepius](https://crates.io/crates/asclepius/0.6.0) | [186e64d](https://github.com/ryancinsight/asclepius/tree/asclepius-v0.6.0) | `b0a37098f7df061893b8706e42387883755676b0a6aecc39675c0dc2e972060e` |
| [asclepius-coeus](https://crates.io/crates/asclepius-coeus/0.6.0) | [9318413](https://github.com/ryancinsight/asclepius/tree/asclepius-coeus-v0.6.0) | `0a505fe0a394c2e23fd9c96ef2f11193c145ccfb97defbc62c920cd43651e726` |

The downloaded archives match the non-yanked index checksums. Each clean
VCS revision, original manifest and packaged source and test file matches Git.
Rust 1.95 consumers on aarch64-apple-darwin started with no lock or source
overrides. With exact 0.6.0 requirements, `cargo test --locked` after
compilation passed 13 core tests from `direct_response` and
`independent_insult_probabilities`. The adapter test
`equivalent_uniform_dose` passed all 11 cases on each graph, including
analytical gradient checks on sequential and Moirai backends.

- Exact 0.16.0 pins on autograd, core, ops and tensor select the original
  Coeus graph. The consumer and adapter share all four package IDs.
- With compatible 0.16 requirements, core and tensor resolve to 0.16.1.
  Autograd and ops stay at 0.16.0. Locked Cargo metadata still shows one
  identity per direct dependency. Internally, ops uses coeus-cpu 0.16.0
  and tensor uses 0.17.0. Keep the exact pins to reproduce the original set.

In both cases the consumer, core and adapter share Aequitas 0.11.0.
Mnemosyne uses 0.14.2, and the compatible graph also resolves 0.12.0
through Leto. The checks establish identity at the public boundary only.

## Incremental release baseline

Review date 2026-12-02. Basis is fetched `main` at
[the reviewed default commit](https://github.com/ryancinsight/asclepius/commit/5f099f1e3b4cc372db6538f9d4f50e26ccb268ae).
Both workspace members inherit version 0.5.0 and declare Rust 1.95. The
current toolchain pin is 1.97. Both indexed 0.5.0 archives are non-yanked.
[Core registry record](https://crates.io/crates/asclepius/0.5.0) ·
[Adapter registry record](https://crates.io/crates/asclepius-coeus/0.5.0)

| Area | Observed evidence | Sprint disposition |
| --- | --- | --- |
| gEUD close to zero exponent | With positive doses `[1, 4]` Gy and `a = +2⁻⁶⁰`, the core and both Coeus backends return 4 Gy. With `a = −2⁻⁶⁰`, all three return 1 Gy. The exact value rounds to 2 Gy in both cases. | Closed by [gEUD execution](#geud-execution). |
| Arrhenius kill probability | `ArrheniusDamage::kill_probability` returns zero for `Ω = 2⁻⁶⁰`. The exact result rounds to `2⁻⁶⁰` in binary64. | ASC-NUM-026 is closed by the [thermal execution increment](#thermal-execution). |
| Existing law evidence | The merged independent-insult tests cover adjacent probabilities, small inputs, subnormals and monotonicity. TCP/NTCP have off-midpoint analytical anchors. Both Coeus backends have closed-form and central-difference checks at one positive exponent. The latter compare adapter evaluations and need a derived error bound and wider boundary coverage. | Replay these gates and complete the planned independent anchors. |
| Registry compatibility | The published adapter requires Coeus 0.14. The reviewed manifest and lock require Git Coeus 0.16 at [the pinned Coeus commit](https://github.com/ryancinsight/Coeus/commit/941f58a793ab49c2d8f905ae939aef3c9cfff482). The sparse index and crates.io API report 0.15.0 as the latest of all four direct Coeus packages. The adapter package command fails on `coeus-autograd = "^0.16.0"`. | ASC-REL-009 is blocked on the Coeus registry cohort and release authority. |
| Standalone source identity | The current lock has 29 names from both registry and Git sources across Hermes SIMD, Melinoe, Mnemosyne, Moirai and Themis. `leto` and `leto-ops` each resolve from the registry alone. | Close ASC-LOCK-022 and trace the remaining provenance under ASC-LOCK-023. |
| Hosted gates | Exact-head lock integrity, verify, MSRV and supply-chain checks succeeded. SemVer and publication jobs skipped. Ordinary CI config names only the core for SemVer. The book workflow exists and filters by path. | Keep executed and skipped evidence distinct. Execute both-crate SemVer and book checks explicitly during candidate qualification. [CI](https://github.com/ryancinsight/asclepius/actions/runs/46895276673) · [Release workflow](https://github.com/ryancinsight/asclepius/actions/runs/46895277095) |
| Consumer baseline | Reviewed Helios defaults require both crates at 0.5.0. Kwavers defaults require the core at 0.5.0. These are starting points for qualification on candidate packages. | ASC-VER-028 covers Helios analysis/planning and Kwavers physics after the version transition. [Helios](https://github.com/ryancinsight/helios/blob/640b7f9b638a548532ffbd60b1c93d8c0700d1b7/Cargo.toml) · [Kwavers](https://github.com/ryancinsight/kwavers/blob/bd5b39f708766d626cbc9e64a2e012bea610a966/Cargo.toml) |
| Release automation | Default-branch push and schedule can enter the pending-version publisher. Its cohort is pinned to 0.5.0 for both crates. GitHub Pages reports workflow builds. | Inspect triggers and approved cohort at every version-bearing integration. [Workflow](.github/workflows/rust-release.yml) |
| Documentation | The README distribution section cites 0.4 and the changelog records Coeus 0.15 under one of two `Unreleased` headings. The book has five ignored Rust fences and lacks thermal, composition, tissue and adapter chapters. | ASC-DOC-024 reconciles distribution and changelog. The alpha sprint makes the examples executable. |

### Reproduction and mathematical reference

The two probes call public APIs on the libraries produced by the locked
workspace build. For the gEUD sample, `Mₐ = 2 exp(log(cosh(a ln 2))/a)` and
`0 ≤ log(cosh x) ≤ x²/2`. Thus the absolute exponent of the corrective
factor is at most `|a| (ln 2)²/2`, which places the exact result in the
binary64 rounding interval for 2. For Arrhenius kill,
`0 < Ω − (1 − exp(-Ω)) < Ω²/2` for `Ω > 0`. At the chosen damage,
that difference falls below half the spacing to the preceding binary64 value.
The Arrhenius case seeds the completed thermal regression. The gEUD regression seeds the completed numerical tests.

### Executed on the reviewed tree

| Check | Result |
| --- | --- |
| `python3 scripts/lockfile.py --check` and `cargo fmt --all -- --check` | Passed. |
| `gtimeout 60s cargo nextest run --locked --workspace --all-features` | 27 passed, 0 skipped. |
| `cargo test --locked --doc --workspace --all-features` | 9 passed, including two compile-fail examples. |
| `cargo check --locked -p asclepius --no-default-features` | Passed on the local host. |
| Locked workspace Clippy and Rustdoc with warnings denied | Both passed. |
| `cargo package --locked -p asclepius` | Passed package verification with 37 files. The archive is a source review artifact and differs from the indexed 0.5.0 release. |
| `cargo package --locked -p asclepius-coeus` | Failed on the absent Coeus 0.16 registry dependency. |
| Public-API probes | Reproduced both numerical failures on the reviewed code. |

Candidate SemVer, executable book, performance and downstream qualification are
pending. [Ordered sprint gates](checklist.md#stable-release-checklist)

## Thermal execution

Reviewed scope on 2026-12-04 against the [current default baseline](https://github.com/ryancinsight/asclepius/commit/1c1069f7c0845dc042e2649723aab7d68668158c).
ASC-NUM-026 and ASC-PERF-030 deliver the shared thermal integrator and
Arrhenius probability correction. The later [gEUD increment](#geud-execution) closes the next numerical slice. The four direct
Coeus 0.16 packages were absent at that baseline.

The regression fails on the unchanged law, which maps the first two
positive binary32 subnormals and `2⁻³⁰` to zero. The corrected operation
preserves the binary32 and binary64 cases, positive zero and saturation.
The thermal prefix properties cover both laws, both precisions and the
borrowed and streamed interfaces. Typed-error tests inspect the first
invalid sample, overflow, and the output buffer contents after failure.

The private kernel keeps scalar accumulation in native order. At each
iteration it takes a finite, nonnegative prefix and checks the new prefix
before writing it. The sum inherits an infinite increment, so this one
check covers both a single-increment overflow and a prefix overflow.
Instrumentation sees zero allocations, reallocations and deallocations
across the tested paths, including writes into caller-owned buffers.

### Verification

- Locked workspace Nextest passes 32 tests in the 60-second gate. The
  worktree also passes nine doctests, warning-denied Clippy and Rustdoc,
  formatting and the standalone lockfile guard.
- Rust 1.95 builds all workspace targets and the core without default
  features. `cargo deny --locked check` passes its four categories with
  existing source allowlist and dependency duplication warnings.
- `cargo semver-checks check-release --workspace --all-features --baseline-rev`
  against the current default baseline executes 196 checks per crate with
  no API regressions. This is the source-to-source comparison for the
  thermal increment. See the [registry evidence](#registry-verification-for-060) for the release comparison.
- The Atlas board and ADR index checks pass. The benchmark covers synthetic
  thermal histories on the stated host. The [registry tests](#registry-verification-for-060) cover the 0.6.0 adapter separately.

### Performance comparison

Run `cargo bench --locked -p asclepius --bench thermal_history` using the
same harness in both trees. The baseline build contains the benchmark and
its Cargo target declaration with the original production source and lock.
The comparison uses an Apple M4 Max, Rust 1.97.0, the optimized release
profile, 512 and 32,768 samples, four interleaved process runs per build,
and nine batches of 1,048,576 samples per case per run. The table gives the
median of the per-run medians over the four runs, in ns/sample, for the
32,768-sample case.

| Law | Scalar | Borrowed final, base → candidate | Streamed cumulative, base → candidate |
| --- | --- | --- | --- |
| Arrhenius | binary32 | 3.142 → 2.782 | 3.280 → 3.152 |
| CEM43 | binary32 | 18.702 → 18.409 | 19.882 → 19.157 |
| Arrhenius | binary64 | 5.183 → 3.912 | 5.523 → 4.212 |
| CEM43 | binary64 | 23.421 → 21.445 | 23.494 → 22.032 |

Inlining the CEM43 power evaluation into every iterator specialization
produced a roughly 60% binary64 slowdown in the first comparison. Keeping
the rate calculation out of those specializations recovers throughput
while retaining the same power evaluation. The smallest binary32 CEM43
differences overlap run-to-run variation. The benchmark executable's
machine-code section decreased from 264,488 to 261,644 bytes. These
throughput and code-size results describe this compiler and target.

## gEUD execution

Reviewed against the [exact default baseline](https://github.com/ryancinsight/asclepius/commit/cac42d485adaa9ebe0ff3f6fa3302325b1b035b2).
ASC-NUM-025 and ASC-VER-018 close the near-zero and gradient defects.
The original core and the two Coeus tape backends return an extremal dose
for the `[1, 4]` regression, where the exact result rounds to 2. The
original core also underflows the `[2^-1000, 2^1000]` case. The adjacent
binary64 dose pair starting at 1.5 exposes the error in rounded prior
ratios at powers of magnitude `2^52`. The independent weight oracle is
the logistic function of the natural-log ratio.

The [numerical contract](docs/adr/0001-biological-response-boundary.md#stable-power-mean-and-its-gradient)
defines rescaling, the continuous quotients, summation and the analytical
gradient. Positive and negative powers are checked against closed-form
root-mean-square and harmonic means, with central-difference truncation
bounded by the third derivative and roundoff bounded per reference
evaluation. Both backends replay subnormal exponents, zero-dose right
derivatives and adjacent weights. Coeus retains its public backend bounds,
seed handling and no-grad behavior.

ASC-PERF-031 adds a mapped slice API and static arithmetic strategy. The
standalone law uses the core scalar math. Coeus CPU uses platform math
and an analytical adjoint in its existing tape. The new node holds the
input and constant-size normalization state and accumulates directly
into the input gradient buffer.

### Verification

The locked workspace passes 39 tests and 10 doctests. Formatting,
warning-denied Clippy and Rustdoc, Rust 1.95 including the core without
default features, and the lockfile and Atlas board gates pass.
Both crates pass `cargo semver-checks` against the exact pre-change
default revision. The release workflow ran the [registry comparison](#registry-verification-for-060).

### Throughput and allocation

`cargo bench --locked -p asclepius-coeus --bench equivalent_dose`
compares the same binary64 observations at exponent 2.5. The baseline
contains the shared benchmark harness and identical provider revisions.
The Apple M4 Max comparison uses Rust 1.97.0, four interleaved process
runs per build, and seven batches of 131,072 samples per case. Time
figures are medians of the per-run medians, in ns/sample.

| Backend and size | Forward, base → candidate | Forward and backward, base → candidate |
| --- | --- | --- |
| Sequential, 512 | 9.584 → 6.596 | 26.405 → 14.557 |
| Moirai, 512 | 9.364 → 6.903 | 27.179 → 14.777 |
| Sequential, 32,768 | 6.514 → 6.549 | 14.354 → 12.935 |
| Moirai, 32,768 | 6.752 → 6.666 | 14.705 → 13.212 |

Large forward-only measurements overlap run-to-run variation on the shared host. The core
stays allocation-free. Its 32,768-dose medians are 23.817 → 24.297 ns/sample with overlapping run ranges.
The Rust allocator sees 99 allocation operations and 792,260 allocated bytes per
32,768-dose forward/backward evaluation before fusion, and 14 operations
and 970 bytes after, on either backend. Forward-only falls from 20 operations and
632 bytes to one and 40 bytes. These measurements are cumulative Rust
allocator traffic, including graph metadata and benchmark gradient reads.

The [registry verification](#registry-verification-for-060) closes the
0.6.0 packaging dependency. Independent published worked references
remain assigned in the checklist.

## 0.4.0 Coeus adapter

- Fresh standalone resolution selected one registry Aequitas 0.4.0, Eunomia
  0.12.1, Leto 0.51.0, and Coeus 0.13.0. The 21 tests included analytical and
  central-difference gradient checks on the Sequential and Moirai backends.
- The lockfile guard accepted this registry-only graph. A lock generated with
  the Eunomia source overlaid as a path failed both working and staged checks.
- The indexed adapter archive recorded merge
  [the adapter release commit](https://github.com/ryancinsight/asclepius/commit/211b5b9ee3b77ec66eafec8e5ed754fbff07df53)
  and matched the locally verified archive checksum. A fresh registry consumer
  checked the RMS of 3 Gy and 4 Gy and both partial derivatives.
  [Release](https://github.com/ryancinsight/asclepius/releases/tag/asclepius-coeus-v0.4.0)
