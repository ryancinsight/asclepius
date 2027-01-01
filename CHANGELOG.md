# Changelog

All externally observable changes are recorded here.

## `asclepius-coeus 0.10.1`, `asclepius 0.10.2` (unreleased)

- [patch] Both crates inherit the workspace requirements for Aequitas and the Mnemosyne test dependency. Package patch versions advance because Cargo archives include the original manifests.

## Unreleased

### Breaking

- [minor] Require aequitas 0.12 on the law crates. Public quantities
  (`AbsorbedDose`, `Time`, `ThermodynamicTemperature`, and the rest of the
  law boundary) are the aequitas 0.12 types. `asclepius` and
  `asclepius-coeus` move from 0.6.0 to 0.7.0. `leto` 0.53, reached through
  Coeus 0.16, still requires aequitas `^0.11`, so this workspace lock holds
  both until a Leto release accepts 0.12. The copies do not meet: Coeus
  tensors are bare `f64`, and Asclepius quantities stay on 0.12.
- [minor] `ArrheniusDamage::new` takes the frequency factor and the
  activation energy and uses
  `aequitas::systems::si::constants::MOLAR_GAS_CONSTANT`. A rounded or
  non-SI gas constant at the sample precision is
  `ArrheniusDamage::with_gas_constant`. Replace `new(a, ea, r)` with
  `with_gas_constant(a, ea, r)` to keep a law that was fit at that `R`.
  `with_parameter_precision(a, ea, r)` is unchanged and is the constructor
  for a parameter scalar other than the sample scalar. Downstream `kwavers`
  (`kwavers-physics` thermal ablation kinetics and `kwavers-python` thermal
  response) passes an explicit gas constant and must call
  `with_gas_constant` when it adopts 0.7.0. The Coeus adapter's function
  signatures are unchanged. (#146)

### Changed

- [patch] `Cem43::canonical` reads 43 °C through aequitas `DegreeCelsius`.
  The Sapareto–Dewey exponent is the temperature difference in kelvin, and
  CEM43 minute conversions use `Time::from_unit::<Minute>` and
  `in_unit::<Minute>`, so those helpers require `UnitScalar` (`f32` and
  `f64` already implement it). The canonical reference, the per-degree
  rates, and the minute helpers keep their previous binary64 and binary32
  values. (#146)

## [0.6.0]

### Breaking

- [major] Require aequitas 0.11 and eunomia 0.13. Consumers must resolve
  aequitas 0.11 and eunomia 0.13 in the same graph; aequitas quantities and
  the eunomia `RealField`/`UnitScalar` bounds carried across this crate's
  boundary share those package identities. No response law changes: the
  laws use neither eunomia's complex or signed-integer scalars nor units with
  subnormal `f32` coefficients, and every pinned result is unchanged. The
  mnemosyne-memory test dependency moves to 0.11.
- [major] Use Coeus 0.16 at the adapter boundary. The published 0.5
  adapter exposes Coeus 0.14 types and the 0.6 adapter exposes crates.io 0.16
  types. Update direct `coeus-autograd`, `coeus-core`, `coeus-ops` and
  `coeus-tensor` requirements with the adapter so its `Var`, backend and
  error types share the same Cargo package identity.

### Added

- [minor] Add bounded, zero-baseline direct Hill response to the
  0.6.0 core: `Hill<T, D>` is generic over the Aequitas dimension `D` that
  its midpoint and observation share, so molar concentration, pressure and
  dimensionless dose are instantiations of one statically dispatched
  kernel. The slope is a validating `HillSlope<T>` that does not convert
  from `Gamma50` or `LymanSlope`. Failures use the crate's `InvalidValue<T>`
  and `ResponseError<T>` with the kinds `HillMidpoint`, `HillSlope`,
  `HillCeiling` and `HillObservation`, and the new
  `ResponseError::UnresolvedPositive` for a positive response that rounds
  to zero. There is no `HillError`. Pending callers of the unpublished
  concentration-only `Hill<T>` write `Hill<T, dimensions::MolarConcentration>`,
  wrap the slope in `HillSlope`, and match `ResponseError<T>` (#153).

- [minor] Construct Arrhenius laws whose parameters keep their own precision
  with `ArrheniusDamage::<T, P>::with_parameter_precision`, generic over the
  parameter scalar `P` (for example binary64 prefactors with binary32
  observations). `new` keeps `P = T`.

- [minor] Evaluate mapped dose slices without copying, retain analytical
  gEUD sensitivities, and select native transcendental operations by type.
  The Coeus adapter can surface a shared law evaluation error.

### Fixed

- [patch] `EquivalentExposure::from_cem43_minutes` reports a rejected value
  in seconds, the unit its kind names (`-2.5` minutes was shown as
  `-2.5 s`). Both minute conversions take the factor from aequitas'
  `Minute` unit (#146).
- [patch] Accumulate CEM43 and Arrhenius histories with the blocked
  compensated sum that gEUD uses, now one shared accumulator. A binary32
  hour at 43 C in 0.1 ms steps returned 2048 s (34.1 CEM43 min) because the
  plain sum stopped advancing; it now returns 3600 s within one ulp. Prefixes
  are clamped to stay non-decreasing, and no longer equal a plain
  left-to-right sum bitwise (#152).
- [patch] Retain small corrections near zero gEUD exponents and preserve
  the weights of adjacent doses at large exponents.
- [patch] Preserve representable small Arrhenius kill probabilities with the
  scalar's exponential-minus-one operation.

- Preserve small independent probabilities, including subnormal singletons, when
  combining response estimates. Two-input composition is symmetric and monotone
  in each probability.

### Changed

- [patch] Fuse the CPU Coeus gEUD tape into one node that borrows the input
  and accumulates the analytical adjoint without dose-sized intermediates.
- [patch] Share a statically dispatched history kernel between CEM43 and
  Arrhenius integration. Check each accumulated prefix once and write into
  caller-owned storage.

## [0.5.0] - Aequitas 0.5 provider migration

### Breaking

- [major] Use Aequitas 0.5 quantities at the response-law boundaries and
  Coeus 0.14 at the adapter boundary. Consumers must update the quantity
  and gradient providers together. The biological-response laws retain
  their existing unit and numerical contracts.

## 0.4.0

### Added

- Distribute the Coeus adapter as `asclepius-coeus` with registry
  Coeus 0.13 and the Asclepius 0.4 response-law crate.

### Breaking

- Use registry Aequitas 0.4 for public dose, time, and temperature types
  and Eunomia 0.12.1 for scalar contracts. Update direct Aequitas
  requirements to 0.4. The Coeus adapter takes Coeus 0.13 tensors.

### Fixed

- Measure foreign-thread allocator activity with an allocation-free
  handshake. The test still requires the worker to allocate and release
  1024 bytes while the parent reports zero allocations.

## Unreleased

### Changed

- Admit Leto 0.50.0 in the lock. Asclepius reaches Leto through Coeus 0.12.0
  and Apollo 0.29.5, both of which still demand `<0.49.0`, so `Cargo.lock`
  moves three first-party rows onto their first default-branch revisions whose
  Leto bounds admit 0.50: Coeus `7e1ded59` (from `5033ec53`), Apollo
  `b7bffe1c` (from `0c651487`) and Leto `6483eac3` (from `39d65120`), with
  `leto` and `leto-ops` at 0.50.0. Leto 0.50 removes the `VecStorage::uninit`
  constructor so it is a breaking change for the provider, but Asclepius calls
  no `VecStorage` method, owns no Leto or Apollo type in its public surface,
  and its Coeus adapter imports only `coeus-autograd`, `coeus-core`,
  `coeus-ops` and `coeus-tensor` items, so no source change is needed. `cargo metadata --locked` resolves the
  export outside the Atlas dependency overlay, which leaves the lock
  byte-identical and its git source rows intact.

- Advance the Moirai provider contract from 0.11.4 to 0.12.0 and refresh every
  first-party lock row onto its repository's current default head. The lock is
  regenerated outside the Atlas dependency overlay, so the `source = "git+..."`
  rows survive and the registry rows are unchanged. Moirai 0.12.0 removes the
  required `StateWord::get_mut` method, which Asclepius neither implements nor
  calls, and Asclepius re-exports no Moirai or Eunomia type, so the public
  Asclepius surface is unchanged.

### Fixed

- Ship the full Apache License 2.0 text in `LICENSE-APACHE`. The manifest
  declares `MIT OR Apache-2.0`, but the file held only the short-form notice,
  so published packages did not include the license terms they offered.

- Scope the README's scalar-genericity claim to the law core. The
  `asclepius-coeus` gEUD adapter varies over the Coeus backend but is pinned
  to `f64`, which the previous unqualified wording did not distinguish.

- De-flake the allocation-instrumentation tests: the two zero-allocation
  windows measured through the process-global `stats_alloc` allocator inside
  one parallel libtest binary, so concurrent tests' bookkeeping allocations
  leaked into the measured regions and the assertions failed
  non-deterministically (roughly every other run under plain `cargo test`).
  The windows now live in a dedicated `allocation_instrument` integration
  test binary whose single test runs both windows sequentially in an
  otherwise-allocating-free process; `composition_and_layout` keeps the
  value, composition, and representation invariants. The nextest CI gate,
  which isolates every test into its own process, was never affected.

- Close the continuous-integration verification gap: locked workspace gates,
  warning-denied Rustdoc, a Rust 1.95 MSRV check, and a pinned SemVer check
  now run on pull requests.

### Changed

- Separate the Niemierko `Gamma50<T>` and Lyman `LymanSlope<T>` parameters;
  the former `ResponseSlope<T>` surface could silently interchange distinct
  model quantities, so all in-repository callers now use the domain-specific
  types.

- Enable crates.io publication for the Asclepius law core and replace the
  integration crate's sibling paths with versioned Git sources so standalone
  checkouts resolve the complete workspace.

- CEM43's canonical Kelvin conversion now carries an explicit Eunomia
  `UnitScalar` bound, matching Aequitas' provider-owned quantity-conversion
  contract without widening `RealField`'s public supertraits.

- Consolidate Aequitas, Eunomia, and Coeus consumption onto their versioned
  Git contracts. `Cargo.lock` remains the reproducible revision pin, while
  consumers no longer instantiate revision-qualified provider identities in
  parallel with the canonical source graph.

### Added

- Document the radiation-parameter separation in both directions on the
  constructors themselves: each law's `new` now carries a working example
  using its own parameter alongside a `compile_fail` example that differs
  only in the second argument's type, so the pair evidences the type
  distinction rather than a shared setup error.

- Add an environment-gated crates.io Trusted Publishing workflow with
  package/version validation and short-lived OIDC credentials.

- Publish Asclepius as a public Atlas provider. Helios and Kwavers now consume
  reviewed Git revisions directly, without sibling-directory source patches.

- Add an allocation-free uniform-temperature observation seam. Borrowed
  `TemperatureHistory` and exact-size `TemperatureSamples<I, T>` streams feed
  one monomorphized CEM43/Arrhenius kernel, while public CEM43 rate and
  single-step increment methods let spatial solvers reuse the same law without
  constructing histories.

- Typed, allocation-free generalized equivalent uniform dose, logistic tumour
  control probability, and Lyman normal-tissue complication probability.
- Typed CEM43 equivalent exposure and Arrhenius damage integration over borrowed
  temperature histories.
- Const-generic independent-insult composition, GAT response contracts, and
  borrowed-or-owned tissue identity.
- Backend-generic Coeus gEUD tape construction with zero-copy validation,
  stabilized forward evaluation, and analytical-gradient conformance.
