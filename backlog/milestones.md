# Asclepius milestone ladder

The [backlog](../backlog.md#asclepius-stable-qualification) owns scope and work
assignment. The [checklist](../checklist.md#stable-release-checklist) owns
execution and promotion gates. Both packages advance together, with the core
available before adapter publication. Independent oracle, documentation and
contract research can proceed while the upstream registry release is pending.

<a id="M-law-oracles"></a>
## M-law-oracles — 0.6.0

Entry is the [reviewed 0.5.0 baseline](../gap_audit.md#incremental-release-baseline).
Exit requires passing the two reproduced numerical regressions, qualifying the
existing gradient boundary, and proving the Coeus 0.16 registry release graph
and package migration. Publication requires release authority.

<a id="M-gates-docs"></a>
## M-gates-docs — 1.0.0-alpha.1

Entry requires M-law-oracles. Exit requires the final public-surface decisions,
independent published anchors, executable documentation, compatibility and
performance evidence, and coherent provider identities.

<a id="M-beta"></a>
## M-beta — 1.0.0-beta.1

Entry requires M-gates-docs. Exit requires the frozen contracts, reviewed
migration, and real Helios and Kwavers qualification on the beta archives.

<a id="M-rc"></a>
## M-rc — 1.0.0-rc.1

Entry requires M-beta. Exit requires the full release dossier for the exact
candidate SHA and archives, including independent review, downstream qualification
and no unresolved correctness gaps.

<a id="M-1.0"></a>
## M-1.0 — 1.0.0

Entry requires M-rc. Exit requires exact final checks, authorized dependency-order
publication, verified registry receipts, and successful fresh-consumer and
downstream replays against the published pair.
