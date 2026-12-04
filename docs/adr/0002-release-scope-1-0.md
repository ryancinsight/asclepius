# ADR 0002: Asclepius release scope for 1.0

- Status: Accepted
- Change class: minor
- Date: 2026-11-12
- Roadmap revision: 2026-12-02

## Context

Asclepius is the Atlas biological-response provider. The `asclepius` core
owns gEUD, TCP, NTCP, CEM43, Arrhenius damage, independent-insult composition
and the response and tissue contracts. The `asclepius-coeus` adapter
expresses gEUD on Coeus tapes. The two packages are indexed at 0.5.0.
The reviewed default branch adds a numerical composition fix and moves the
adapter to Coeus 0.16. The [current audit](../../gap_audit.md#incremental-release-baseline)
records the adapter packaging blocker and the reproduced gEUD and Arrhenius
correctness defects.

## Decision

Keep the ownership boundary in [ADR 0001](0001-biological-response-boundary.md).
The [milestone ladder](../../backlog/milestones.md) defines the dependency
order and the [execution checklist](../../checklist.md#stable-release-checklist)
defines release gates.

- Use 0.6.0 for the corrected numerical contracts and registry-compatible
  public Coeus dependency migration.
- Use alpha to settle the stable scalar/backend and adjacent-model ownership
  decisions and complete independent oracles, supported-matrix coverage,
  executable documentation and performance baselines.
- Freeze the qualified contract at beta, qualify the exact RC, then promote
  both packages through the stable registry and downstream gates.

Core law corrections and verification belong in this roadmap. Helios owns
planning objectives, volume storage and clinical parameter choices. Kwavers
owns solver, spatial and treatment workflows. Coeus owns the autodiff engine.
Adjacent radiotherapy families have an ownership decision in the alpha sprint.
Introducing a family or changing an architectural or public boundary requires
the corresponding reviewed ADR and migration. This roadmap revision carries
the existing scope decision and schedules that review.

## Rejected alternatives

- A single stable release would couple the live numerical defects and
  dependency migration to later qualification work.
- A 0.5.1 release would understate the adapter's changed public Coeus types.
- Freezing at beta before resolving the supported adapter matrix would leave
  its public compatibility commitment undefined.

## Consequences

The stable surface includes the qualified public dependency types, numerical
and error contracts, features and MSRV. It follows the documented scalar and
backend support matrix. Independent reference results, exact-source CI, SemVer,
archive contents and fresh-consumer evidence govern promotion. The core is
available before adapter publication. Release authority is required before
arming a version-bearing publishing trigger.
