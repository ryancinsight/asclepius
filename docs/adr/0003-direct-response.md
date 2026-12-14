# ADR 0003: Evaluate bounded direct dose response in Asclepius

- Status: Accepted
- Change class: minor
- Date: 2026-12-09
- Amended: 2026-12-14 (#153)

## Context

Panacea needs a direct concentration response before applying independent
cell-kill composition. A radiation dose and its gamma parameter have the
wrong dimension and interpretation. Implementing a curve in each consumer
would split ownership of the response mathematics.

The first landing fixed the law to molar concentration, took the slope as
an untyped dimensionless value and reported a payload-free error of its own.
Kwavers then still carried three naive Hill curves, over acoustic dose and
pressure, that returned NaN or zero where the Asclepius law stays bounded,
and a Niemierko `gamma50` could be passed as the slope by inference (#153).

## Decision

Extend the pending 0.6.0 core with one Hill law, `Hill<T, D>`, implementing
the existing BiologicalResponse contract over an Aequitas `Quantity<T, D>`.
The midpoint and the observation share the dimension `D`, so their ratio is
dimensionless by construction. A molar concentration (Panacea), an acoustic
pressure or a dimensionless dose index (Kwavers) are instantiations of the
same law. The dimension is erased before a single scalar kernel, so
instantiations differ only in their types and dispatch stays static.

Accept a positive midpoint, a positive `HillSlope<T>` and a positive
limiting probability. `HillSlope` is its own validating newtype, convertible
neither from nor to `Gamma50` or `LymanSlope`, as ADR 0001 requires of
law parameters. Return an attributable probability at a finite nonnegative
observation. The zero-observation baseline is zero.

Report failures through the crate's `InvalidValue<T>` and `ResponseError<T>`
with the value kinds `HillMidpoint`, `HillSlope`, `HillCeiling` and
`HillObservation`, and `ResponseError::UnresolvedPositive` for a positive
response that rounds to zero. There is no separate Hill error type. The
midpoint and observation kinds name no unit, because the caller chooses the
dimension; their values are in its SI base unit.

Keep assay qualification, parameter provenance, selection of exposure and
interpretation in Panacea, and acoustic parameters and catalogs in Kwavers.
The law ships in the unpublished 0.6.0 line, so the change from the first
landing breaks only pending callers. It does not change the adapter,
release cohort or pending migration gates in ADR 0002.

## Rejected alternatives

- A concentration law plus a separate law over a dimensionless ratio. The
  caller would divide the observation by the midpoint itself, which is the
  unit mistake Aequitas typing exists to prevent.
- Leaving other dimensions to consumers. That keeps the duplicated curves
  and their divergent domain handling that this ADR exists to remove.
- Keeping a Hill error type with a payload beside `ResponseError<T>`.
  Consumers would still map two error families for one crate.

## Consequences and verification

Apply the [Hill equation](https://synergy.readthedocs.io/en/latest/api/single/hill.html)
with E0 = 0. Use the log of the smaller to larger ratio to avoid positive
exponential overflow. Use a relative difference at nearby observations
to preserve steep transitions. Report unresolved positive responses rather
than silently asserting no effect. No parameter fitting, extrapolation
policy, time dependence or inference about treatment efficacy is implied.

Check exact integer-power ratios, fractional-power tails, adjacent values,
subnormal ties, controls, invalid inputs and both native precisions through
the public contract. Check that a pressure instantiation agrees with a
concentration instantiation bit for bit, and that the overflow inputs of
#153 stay bounded or fail loudly. Compile-fail examples show that a
`gamma50`, an untyped dimensionless slope or an observation of another
dimension is rejected. Panacea independently replays software predictions.
