# Vascular response for research simulations

[Zhou et al.](https://doi.org/10.1177/0271678X261521769) used laser speckle
contrast imaging in C57BL/6J mice after focused ultrasound with microbubbles.
The [indexed abstract](https://www.citedrive.com/en/discovery/express-cerebral-blood-flow-dynamics-following-focused-ultrasound-mediated-blood-brain-barrier-opening/)
reports transient ipsilateral CBF depression, a minimum by 30 minutes and
recovery by 120 minutes. Diameter followed a similar course. Pressure and
cavitation were associated with the response. The study did not detect a
strategy effect within the tested range. It also reports focal erythrocyte
extravasation at higher pressures. Recovery cannot establish safety.

The abstract supplies no calibrated emission scale, fitted diameters, recovery
threshold or equivalence margin. Parallel timing cannot identify causality.
These simulations describe hypotheses. They have no clinical validation and
must not determine patient exposure, safety or permeability.

## Assumptions and composition

For local increments z at times s, sum z u exp(-u) over s <= t with
u = (t-s)/tau. This is tone y. The auxiliary state is the sum of z exp(-u).
One event therefore has a delayed peak at tau and an asymptotic tail.
With limiting diameter b, relative diameter is (1 + b y)/(1 + y).
The fixed floor bounds repeated responses. The linear filter before saturation
assumes no adaptation or refractory period. A single shape parameter ties onset
to recovery. Later exposures can shift the nadir and prolong recovery.

Use one Segment per target on the same absolute clock. Deliver a dose increment
at the end of each represented window. Sample before delivering future events.
A read never changes the state. Split coincident increments add within a vessel.
Do not multiply independent cell-kill probabilities or add doses across targets.
Exposure and sampling take constant time and space per segment. Regional reads
take two passes and constant auxiliary space.

Set relative segment flow to the fourth power of relative diameter. This is
steady laminar tube flow at constant length, pressure drop and viscosity.
A 10% diameter decrease then implies 0.6561 times baseline flow. If that vessel
accounted for only half the initial resistance in series, unchanged remaining
resistance gives 1/(0.5 + 0.5/0.6561), about 0.792. A parallel region instead
uses the baseline-flow-weighted mean of individual flow ratios. Do not raise
a mean diameter to the fourth power. Diameter-dependent apparent viscosity,
hematocrit, network pressure redistribution and autoregulation could change the
result ([rheology](https://pmc.ncbi.nlm.nih.gov/articles/PMC4117233/),
[flow regulation](https://pmc.ncbi.nlm.nih.gov/articles/PMC2593747/)).
There is no spatial transport or speckle measurement model.

## Synthetic qualification

Tests choose b = 0.84 and tau = 12 minutes. They use the three pressure labels
0.25, 0.35 and 0.45 MPa divided by 0.35 MPa solely to impose an ordered drive.
This does not reconstruct measured cavitation. Agreement within 2e-14 absolute
in f64 for identical local histories follows from parallel normalization.
That tolerance tests implementation consistency. It has no statistical meaning.
With two equal-weight targets two minutes apart at the highest input, regional
flow at the second event is 0.952649 while the second target alone is still
at baseline. Even in this simple model, strategy agreement depends on timing
and the chosen region.

| MPa label | Minimum d/d0 | Minimum Q/Q0 | Q/Q0 at 120 min |
| --- | ---: | ---: | ---: |
| 0.25 | 0.966705 | 0.873327 | 0.999793 |
| 0.35 | 0.956969 | 0.838672 | 0.999710 |
| 0.45 | 0.948623 | 0.809793 | 0.999627 |

Both minima occur at 12 minutes. Recovery means within 0.001 of baseline
in either ratio. Doubling tau to 24 minutes leaves a 2.63% flow deficit at
120 minutes for the highest input. The time criteria constrain the fixture,
not all admissible parameters. A fit would require time-resolved paired
diameter and flow, calibrated local dose, timing, uncertainty, and held-out
validation by animal and strategy.

Run `cargo test --locked -p asclepius --test vascular --test allocation_instrument`
and `cargo bench --locked -p asclepius --bench vascular`. The latter compares
median event plus read time against direct convolution of the same prefixes.
It checks numerical agreement and relative scaling, without a machine-specific
latency bound. The allocation window excludes receiver trace construction.

## Kwavers boundary

The standalone interop package uses the public Kwavers cumulative emission
integral. Its legacy Aequitas and Asclepius versions remain isolated. The
adapter differences consecutive totals and divides by a positive reference
for one channel in matching emission-power times seconds units. The resulting
typed increment is local only if the caller has supplied spatial attribution.
Receiver power is not a wall dose. Reject invalid raw inputs upstream since
the receiver clamps negative powers and can return zeros for invalid timing.
Do not infer stable/inertial weights or reuse BBB closure times.

To reproduce, check out ryancinsight/kwavers at
`f38051c6141e5803c88d310dc530e724bab1fd97` beside Asclepius in `../kwavers`.
In `interop/kwavers`, copy `../../../kwavers/Cargo.lock` to `Cargo.lock` and run
`cargo run`. Only the standalone harness resolves the additional dependencies.
The published core has no dependency on Kwavers.
