# ADR 0001: Own shared biological response in Asclepius

- Status: Accepted
- Change class: major, architectural
- Date: 2026-07-20
- Revision: 2026-08-13 — split the semantically distinct radiation-response
  parameters into domain-specific types and migrate all in-repository callers.

## Context

Helios owns scalar generalized equivalent uniform dose, logistic tumour-control
probability, and Lyman normal-tissue complication probability in
`helios-analysis`. Helios planning independently reconstructs gEUD on a Coeus
autodiff tape.

Kwavers owns repeated CEM43 calculations in analytical safety, HIFU planning,
transcranial safety, thermal diffusion, and therapy tracking. It also owns two
Arrhenius damage implementations and an independent thermal/mechanical
cell-kill combiner. The formulas are biological response, not acoustic
propagation, radiation transport, image processing, or material law.

The overlap satisfies the Atlas promotion gate: two independent consumers need
the capability, no provider owns this bounded context, and real computation
already exists in incorrect dependency layers.

## Decision

Create the Asclepius workspace with a pure `asclepius` law crate.

- Aequitas owns absorbed dose, molar energy, molar heat capacity, reciprocal
  time, thermodynamic temperature, and time dimensions.
- Transparent validating newtypes own probabilities, damage integrals,
  equivalent exposure, and dimensionless response parameters.
- `Gamma50<T>` is the Niemierko TCP parameter and `LymanSlope<T>` is the Lyman
  normalized `m` parameter. They remain separate validating newtypes so a
  parameter from one law cannot be passed to the other by type inference.
- `BiologicalResponse<T>` uses a GAT for the borrowed observation family and
  associated output/error types.
- Radiation and thermal laws are generic over `T: RealField` and statically
  dispatched.
- `TemperatureHistory` borrows a quantity slice. Cumulative evaluation writes
  into caller-owned storage through monomorphized internal sinks; final-only
  evaluation uses a zero-sized discard sink.
- `TemperatureSamples<I, T>` carries an exact-size one-pass iterator.
  `UniformTemperatureObservation<T>` lets the same integration kernel consume
  borrowed quantities or lazily converted consumer storage without allocation,
  copying, dynamic dispatch, or parallel owned/borrowed APIs. The public CEM43
  rate and single-step CEM43 and Arrhenius increments reuse the same kernels
  for spatial solvers.
- `IndependentInsults<const N: usize>` is a const-generic ZST that specializes
  the real fixed mechanism count without runtime dispatch.
- `Tissue<'a, Model>` uses `Cow<'a, str>` for borrowed catalogs and owned
  runtime identities.
- Coeus tape construction belongs in a sibling infrastructure adapter, not in
  the `no_std` law crate. The adapter is a workspace-promotion trigger and may
  depend on Coeus; core never depends outward on autodiff infrastructure.
- The gEUD core accepts borrowed dose observations and a generic mapped
  slice. It evaluates the same typed power mean on both and retains constant
  size normalization state for analytical dose sensitivities. A static
  arithmetic strategy uses the scalar provider for the core and native
  platform functions for Coeus CPU tensors.
- The CPU-addressable Coeus adapter builds one differentiable node. Coeus
  owns the tape, tensor storage, gradient buffer, and no-grad policy. The
  adapter borrows the dose values, invokes the shared core law and writes
  the vector–Jacobian product into Coeus's gradient buffer. This keeps the
  public backend bounds and avoids dose-sized intermediate tensors.

## Theorems and proofs

### Generalized-mean bounds

For positive doses and finite `a != 0`, the generalized-mean inequality gives
`min(D) <= ((sum D_i^a)/N)^(1/a) <= max(D)`. Scaling every dose by the relevant
extremum and factoring the scale outside the power mean preserves the result
and reduces intermediate overflow. Property tests exercise the bounds over
generated positive samples.

### Stable power mean and its gradient

For positive doses, choose the maximum reference dose `s` when `a > 0`
and the minimum when `a < 0`. With `l_i = log(D_i/s)` and
`L = log(mean(exp(a l_i)))`, the output is `s exp(L/a)`.
Every `a l_i <= 0`, and an extremal sample contributes exactly one.
For `|a| >= 1` directly sum the exponential weights with bounded root
sensitivity. Forming the logs before multiplying by `a` preserves the
weights of adjacent doses at large exponents. Rounded normal ratios can
be exponentiated directly for `1 <= |a| <= 4`. The first-order ratio
error amplification is `|a|`, so this range uses at most four unit
roundoffs at that conversion. Blocks of eight nonnegative terms add at
most `gamma_7 = 7u/(1-7u)` relative summation error before compensated
accumulation of the block totals. For `|a| < 1` use
`expm1(a l_i)` and `log1p` to retain deviations from unity. Evaluating
the quotients through the removable limits of `expm1(x)/x` and
`log1p(x)/x` retains their scale even when a product underflows to zero.
If the mean deviation exceeds one half in magnitude, use the direct
normalized moment, where the logarithm is bounded away from zero. For
positive exponents with zeros, account for their mass by multiplying
the positive-sample mean by the positive sample fraction.

Since `s` is arbitrary and fixed for the differentiation,
`dM/dD_i = exp((a-1) l_i + L/a - L) / N` on positive doses. Retaining
`L` and `L/a` before rescaling avoids inferring gradient weights from a
rounded output. This matters when a large exponent makes the output
round to one extremal input while several inputs contribute to the sum.
With mixed zero and positive doses and `a > 0`, the right derivative
at zero is zero for `a > 1`, `1/N` at `a = 1`, and positive infinity
for `0 < a < 1`. A singleton has derivative one. At an all-zero
multiple observation the arithmetic mean has derivatives `1/N`; the
other power means have no linear derivative there.

### Positive homogeneity

For `c >= 0`,

`M_a(cD) = ((sum (cD_i)^a)/N)^(1/a)
          = (c^a (sum D_i^a)/N)^(1/a)
          = c M_a(D)`.

Uniform-dose and differential tests exercise the identity. IEEE overflow and
underflow remain bounded by native `T`; non-finite outputs are typed failures.

### Probability midpoint and monotonicity

The logistic control denominator is at least one for positive parameters. At
`D = D50`, its ratio term equals one and the result is `1/2`; differentiation
for `D > 0` is positive.

For Lyman NTCP, `t = (D - TD50)/(m TD50)`. Positive `m` and `TD50` make `t`
strictly increasing in `D`; composition with the standard normal CDF preserves
monotonicity, and `Phi(0) = 1/2`.

### Thermal accumulation

Arrhenius rate `A exp(-Ea/(RT))` is positive for positive finite `A`, `Ea`,
`R`, and absolute `T`. Multiplication by positive `dt` makes every rectangle
increment positive. CEM43 uses positive `dt` and `0 < R <= 1`, so its
exponential factor is also positive. Both cumulative outputs are therefore
non-negative and non-decreasing.

### Arrhenius survival

The first-order loss equation `dS/dt = -k(t)S` separates to
`dS/S = -k(t)dt`. Integrating yields
`ln(S(t)/S(0)) = -integral k(t)dt = -Omega`, hence
`S(t)/S(0) = exp(-Omega)` and kill probability is `1 - exp(-Omega)`.

### Independent-insult composition

For probabilities `p_i in [0,1]`, every survival factor `1-p_i` lies in
`[0,1]`. Their product lies in `[0,1]`, so
`1-product(1-p_i)` is a probability. Its partial derivative with respect to
any `p_j` is the non-negative product of the remaining survival factors.

## Rejected alternatives

- Keep consumer-local functions: rejected because formulas and validation
  already repeat across repositories.
- Move DVHs, images, tissue catalogs, or treatment objectives into Asclepius:
  rejected because these have distinct owners and would create a god package.
- Use raw Celsius, seconds, gray, or joules-per-mole scalars: rejected because
  Aequitas can make dimensional mistakes compile-time errors.
- Return cumulative `Vec`s: rejected because consumers already own storage and
  caller-provided slices avoid allocation and copies.
- Dynamic response traits: rejected because model types are known at operation
  boundaries and static dispatch preserves monomorphization.
- One shared `ResponseSlope<T>` for TCP and NTCP: rejected because `gamma50`
  and Lyman `m` have different domain roles even though both are positive
  scalars; a shared wrapper permits silent parameter interchange.
- Put Coeus in the core crate: rejected because infrastructure would leak into
  the mathematical domain and break `no_std` isolation.

## Migration

1. Add the Aequitas response dimensions and coherent units.
2. Land the Asclepius laws with independent analytical and differential tests.
3. Land the backend-generic Coeus adapter after making Coeus Git-consumable.
4. Replace Helios scalar response functions and its Coeus gEUD tape expression
   with Asclepius-owned APIs; delete superseded code.
5. Replace Kwavers CEM43, Arrhenius, and independent-insult arithmetic while
   retaining grids, therapy workflows, and tissue parameter catalogs. Map its
   Celsius storage lazily at the Aequitas boundary and reuse single-step law
   increments in spatial solvers.
6. Register the repository in Atlas and run cross-package contract tests.

No forwarding wrappers, compatibility aliases, or fallback implementations
remain after each consumer migration.

## Outcome

The workspace is public at
<https://github.com/ryancinsight/asclepius>. Helios `4ce96b1` and Kwavers
`1cb01fe` consume reviewed Git revisions directly. Atlas `71cdc54` registers
the provider, its dependency boundary, and its consumer edges. No consumer
depends on a sibling-directory Asclepius patch.

## Verification

- positive, negative, zero, NaN, infinity, and empty-observation boundaries;
- generic instantiation at `f32` and `f64`;
- generalized-mean property and legacy-formula differential tests;
- published CEM43 42/43/44 °C reference cases;
- Arrhenius analytical constant-temperature oracle and survival identity;
- midpoint, range, and monotonicity for TCP and NTCP;
- const-generic independent-insult composition;
- GAT borrowing, `Cow` pointer identity, transparent layouts, and ZST sizes;
- allocation-free borrowed and streamed evaluation, streamed/borrowed bitwise
  equivalence, and single-step/history equivalence;
- no-default-features, Clippy, Nextest, doctests, rustdoc, examples,
  supply-chain, and semver gates;
- consumer package tests after direct integration.
