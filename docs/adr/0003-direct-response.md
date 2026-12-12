# ADR 0003: Evaluate bounded direct concentration response in Asclepius

- Status: Proposed
- Change class: minor
- Date: 2026-12-09

## Context

Panacea needs a direct concentration response before applying independent
cell-kill composition. A radiation dose and its gamma parameter have the
wrong dimension and interpretation. Implementing a curve in each consumer
would split ownership of the response mathematics.

## Decision

Extend the pending 0.6.0 core with a Hill law implementing the existing
BiologicalResponse contract. Accept a positive molar midpoint, a positive
dimensionless slope and a positive limiting probability. Return an
attributable probability at a finite nonnegative concentration. The
zero-concentration baseline is zero. Keep assay qualification, parameter
provenance, selection of exposure and interpretation in Panacea. This
additive API has no caller migration. It does not change the adapter,
release cohort or pending migration gates in ADR 0002.

## Consequences and verification

Apply the [Hill equation](https://synergy.readthedocs.io/en/latest/api/single/hill.html)
with E0 = 0. Use the log of the smaller to larger ratio to avoid positive
exponential overflow. Use a relative difference at nearby concentrations
to preserve steep transitions. Report unresolved positive responses rather
than silently asserting no effect. No parameter fitting, extrapolation
policy, time dependence or inference about treatment efficacy is implied.

Check exact integer-power ratios, fractional-power tails, adjacent values,
subnormal ties, controls, invalid inputs and both native precisions through
the public contract. Panacea independently replays software predictions.
