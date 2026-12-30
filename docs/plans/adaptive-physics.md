# Unified physics with adjustable accuracy

> **Reference only.** The [current plan](README.md) replaces this document as working instructions.

| Item | Decision |
|---|---|
| Scope | Technical research for Q12 and CAP-6, feasibility review pending under T11 |
| Owner | Science lead, independent verification and V4 review. Coordinator records each decision in the [tracker](etat.md) |
| Product target | [F-ADP-001](../PRODUCT.md#413-adaptive-accuracy-model), conditional first delivery in D4a. Under consideration |
| Dependencies | [D1 reference](archive/d1.md#adaptive-physics), [R0 results](../science/precision-adaptable.md), [V11 and V13](decisions.md) |
| Budget | At most two working days per technical trial. Set a smaller decision-specific budget first. Record an inconclusive result at the cap and retain the reference path |

## Feasibility review before the next trial

The next deliverable is a written decision on which requirements can hold
together. Use the [working method](conventions.md#feasibility-and-cost-before-implementation).
Read the questions below before following any earlier experimental proposal.

1. For each requested output, list its regime, tolerance, time horizon and
   the information needed to bound its error. Separate depth and arrival
   from pressure and phase. Use the [curved-current pair](../science/curved-shear.md)
   to challenge claims based on coarse moments. Which extra observations
   or explicit restrictions could distinguish the relevant states?
2. Specify how one state can exchange mass and momentum across a change
   of resolution. Identify assumptions needed for stability and a reliable
   error estimate on both outward and returning waves. State which cases
   must be refused. Keep the engineer in control of refinement.
3. Compare predicted end-to-end costs at equal accuracy with the fastest
   qualified uniform alternative. The [Q12-N median ratio](../science/mixed-results.md)
   was 5.719 against a limit of 0.90. With that baseline fixed, meeting
   the limit requires about 6.35 times the measured throughput. Include
   setup, pressure solves, transfers, diagnostics and output. Distinguish
   algorithmic cost from implementation differences.

For each output, recommend proceeding in a stated domain, restricting it
or deferring it. Identify one observation that could reverse the decision.
Allow small checks of a derivation. Defer a new solver or campaign until
the review establishes a credible path. Earlier failures and the D6 gate stand.

## 1. What would count as one model?

The engineer specifies an output, a location or area, a time window and a tolerance
in physical units. Start with one saved peak depth at a named point in a smooth,
fully wet case. Distinguish the maximum over saved samples from a continuous peak.
Later outputs such as arrival time and pressure need their own error evidence.

Derive the coarse and enriched updates from one set of balances. They must advance
one study state with conservative exchanges between neighbouring regions. Vary
horizontal resolution, time step or vertical detail only with a recorded rule.
A common interface, a shared flux function or a second local simulation driven
by a one-way replay cannot establish this property.

The first candidate is a velocity representation with adjustable vertical detail
and a non-hydrostatic pressure correction. Compare a layered basis with a signed
shear mode and a depth-averaged dispersive control. Recover the D1 update by
**explicit hydrostatic closure** with the corresponding velocity assumptions.
One non-hydrostatic layer can still be dispersive.

## 2. Research sequence

[U1](https://github.com/Improba/hydroflow/pull/71) is complete. U1a revises
the schedule. The next three trials ran in sequence alongside D2. They
had a combined cap of six trial days, excluding review and CI waits.
Actual dates depend on review and trial outcomes. Each has a separate branch, evidence
and review. Stop a dependent trial if its input is rejected or inconclusive.

| Trial | Lead | Time cap | Decision artefact |
|---|---|---|---|
| U2 | Science and independent verification | Two days | Equations, signed profiles, frozen tests and residual controls |
| U3 | Science, independent verification replay | Two days | Error and cost by vertical order, one surviving candidate at most |
| U4 | Numerical development, independent reduction | Two days | Fixed-patch time history, balances, returning signal and cost at matched error |

U3 can identify a useful vertical approximation. Only U4 tests a shared
state over time. Waiting until D3 for that test would leave the first GPU
layout decision without interface or pressure evidence. Moving all of D4a
forward would commit to a solver and screens before demonstrating benefit.
Instead, review U2 to U4 at D5-3 and record the disposition before D5-4.
A pending, failed or inconclusive result permits a D1-only backend behind a reversible
boundary. It cannot justify a common layout. D5-1 can use the merged examples while
[Studio is on hold](conventions.md#studio-last). On the measurements-only or deferred branch, record the same
research disposition at the D5 decision without waiting for a GPU trial. Observe V5 and keep scored usage sessions isolated.

### U1. Determine what information is missing

1. Science and verification start from the D1 review and the published
   linear wave equations. Freeze the [signed shear question](../science/signed-shear.md).
2. Run the sign-erased negative control before the correct signed modes.
   Compare phase and independent pressure residuals. Use the existing synthetic
   one-eighth-cycle request, without fitting it to a numerical candidate.
3. Keep the [program](../../scripts/research/shear_modes.py), its
   [record](../../validation/reports/research/shear-modes.json) and the scope of
   the counterexample. Pass the need for signed information or abstention to U2.

### U2. Specify a family and freeze the tests

1. After U1, science derives the column variables and updates in `docs/science/`.
   State the pressure boundary conditions at bed, surface and lateral boundaries.
   Give the shear closure, hydrostatic reduction, energy budget, reconstruction
   assumptions, and the domain of stable, real propagation modes.
2. Verification independently specifies test inputs, units, norms, thresholds,
   sampling, adverse controls and held-back combinations in a versioned protocol
   before any prototype. Separate algebraic tolerances from physical requests.
   The reviewer derives residuals directly from the papers. Require the
   sign-erased, hydrostatic-pressure and shared-bias controls to fail their
   respective tests. Compare shear signs and the zero-shear limit.
3. Freeze the baseline commit, a reference generator and adverse-control report.
   Reject a candidate that needs unknown input without an explicit refusal path,
   cannot recover the hydrostatic limit or produces unexplained unstable modes.
   Record the reason and the simplest remaining candidate, if any.

The [uniform column proposal](../science/vertical-closure.md) and
[verification protocol](../science/vertical-protocol.md) define the initial
test. The [reference report](../../validation/reports/research/vertical-reference.json)
checks the analytical solution only. Candidate results belong to U3.

### U3. Test vertical resolution before specialising the GPU

1. After U2 approval, science builds an isolated, small CPU prototype under
   `scripts/research/`. Compute the linear modes at 1, 2, 4 and 8 layers or
   corresponding declared orders. Vary wavelength and shear independently.
   Compare phase, bed pressure and computational cost with U2 references.
2. Use a uniform enriched run and D1 as separate controls. Hold the horizontal
   grid fixed while changing vertical detail, then reverse the experiment.
   Include the cost of pressure iterations, memory, transfers and estimation.
   Compare like outputs at like error. Report cases where no level suffices.
3. Save the table, failures and command in `validation/reports/research/`.
   Recommend one candidate for U4 only if it passes the frozen tests.
   At [D5](archive/d5.md) design review, document which arrays and pressure operations
   may be required. Avoid baking a fixed layer count into study or GPU contracts.
   Report D1 throughput separately. No production GPU pressure solver is due here.

[U3 results](../science/uniform-modes.md) admit the piecewise-linear column
at uniform order four for this test set. Local transitions remain unverified.

### U4. Test whether local detail pays for itself

See the [shared-state equations](../science/patch-physics.md) and
the [prospective verification protocol](../science/patch-protocol.md).
See also the [trial procedure](../science/patch-trial.md).

1. Immediately after U3, verification freezes a finite wave packet, two
   patch positions, probe locations on both sides, a time step, saved times,
   observation windows and limits for reflection, phase, amplitude, pressure,
   balances and cost. Use the same forcing and output cadence in every run.
   Include a deliberately dropped return signal and a mismatched face flux.
2. In an isolated CPU prototype, advance **one state** in a fully wet flat
   channel. First disable enrichment and compare a complete step with D1.
   Compare coarse everywhere, enriched everywhere and a fixed patch. First
   let the outgoing wave cross the patch without a physical reflection.
   Then add a downstream reflector. Repeat with the second fixed placement.
   Do not move the interface during a run. Replaying a boundary file fails
   the shared-state requirement.
3. Science tests restriction, reconstruction and a common face flux. Track
   volume, both horizontal momenta including source impulses, pressure work,
   energy losses and reflected and transmitted waves in both directions.
   Close budgets against independent reductions, including the return signal.
   Test whether coarsening destroys signed information on re-entry.
4. Record phase, amplitude, upstream reflection, peak error and end-to-end
   time relative to uniform enrichment. Reject an artificial source, lost
   return signal, unacceptable reflection or lack of benefit at equal accuracy.
   A fixed patch precedes any moving boundary. D3 one-way nesting remains a
   separate control. This work does not enable two-way coupling of two solvers.

**Outcome on 30 December 2026.** [U4 rejected this fixed patch](../science/patch-trial.md#decision-on-30-december-2026).
The balances closed. The transmitted and returning wave histories failed,
including a return failure at uniform order four. A placement also missed
the timing target. Keep D1 and the reversible D5 path. Defer U5 until a
shared-state trial succeeds. No moving patch follows from this result.

Before reconsidering a local transition, require evidence of accurate
uniform broadband propagation over the full journey. Isolate horizontal,
time and vertical errors. A candidate with fewer vertical unknowns must
still reproduce pressure, preserve signed information or refuse, and
identify unsupported short waves. Freeze new independent challenges
before judging any change. Keep the failed packet as a regression case.

#### Uniform diagnostic

Q12-D is a technical follow-up to the failed U4 experiment. Its scope is
a mathematical explanation, with a two-day cap. The coordinator requested
an independent modal derivation in response to the owner's question about
mathematical improvements. The original measurements are known. This
diagnostic is retrospective and cannot qualify a new solver or start U5.

1. Science derives a closed-form uniform discrete replay of the same
   packet, including the initial face averages, wall image, counter-travelling
   component and pressure at saved instants. Independent verification checks
   both uniform orders against the archived evidence. Reject an explanation
   that cannot reproduce the actual traces. Never fit a phase shift.
2. Separate vertical, horizontal and time errors at the same probes. Check
   the complete band and compare pressure with and without propagation
   error. Examine nested odd polynomials as an exploratory alternative.
   Test short waves for erroneous signs even at small absolute amplitude.
   Preserve known adverse cases. No timing, placement or extrapolation
   claim follows from a uniform frequency calculation.
3. Save the program in `scripts/research/`, a replayable report under
   `validation/reports/research/` and a linked note in `docs/science/`.
   Obtain independent review and record the next falsifiable question.
   Retain raw U4 evidence outside Git and remove disposable replay files.

[Q12-D results](../science/uniform-packet.md#reconstruction-of-the-failed-return)
reproduce the uniform histories. The four-interval column alone can
exceed the return error limit. Both polynomial alternatives reduce
that error but give an incorrect sign on a short-wave check for at least
one quantity. No change to U4, U5 or the D5 decision follows.

#### Uniform wave bounds

Q12-B is a technical analysis of the [short-wave sign failures](../science/uniform-packet.md#exploratory-alternatives)
under Q12-D, capped at two days. The question is whether any continuous
band of linear, progressive waves admits useful guarantees at the earlier
time horizon. This does not reopen U4 or authorise U5. Keep D1 unchanged.

1. Science derives sufficient bounds for the uniform odd cubic and quintic
   columns at zero shear. Use the existing horizontal step 1/16, time step
   1/32 and dimensionless horizon 224. Test bands up to dimensionless
   wavenumbers 2.1 and 2.7 respectively, chosen after exploration. Preserve
   signs at the bed and check the phase and pressure requests. Derive a
   separate bound of 0.35 on normalised complex harmonic errors. Never
   transfer this number to a relative point history without evidence.
2. Certify the inequalities with rational arithmetic. Independent
   verification checks individual modes by direct assembly. Retain the
   known adverse case at 2.5 and sign reversals at discrete wavenumber 6.
   Distinguish an inconclusive certificate from a counterexample.
3. Save the scripts under `scripts/research/`, generated evidence in
   `validation/reports/research/` and the proof in `docs/science/`.
   Check the proof and replay independently under V4. Archive logs,
   remove disposable caches and state what remains untested.

The [continuous proof](../science/wave-band.md) covers individual harmonics
and one-way spatial norms. It cannot certify relative histories at a probe.
A separate sampled calculation checks the signs and retains a case where
phase and pressure gain alone miss a large waveform error.

#### What would change the decision?

1. **Uniform propagation.** Freeze a new packet spectrum, travel distance,
   probes, time windows and independent reference checks before replaying
   the unchanged cubic and quintic from `078c7eb`. Require the existing U4
   signal limits on the outgoing and reflected histories, pressure and
   spurious reflection. Retain the old packet for regression. A success
   admits a representation for further study only.
2. **Local benefit.** Before another shared-state trial, justify the
   transition mathematically and freeze independent tests. Use the same
   pressure and return requirements at both placements. Close all U4
   budgets and refuse unknown shear. Compare the complete cost with the
   cheapest qualifying uniform option, including the cubic if eligible.
   Stop if uniform propagation already achieves the request more cheaply.
   Only a successful shared-state trial opens U5.
3. **Output decision.** Require the U5 error and refusal evidence below.
   In parallel, identify laboratory records with compatible forcing,
   geometry, synchronised observations and documented uncertainty.
   Keep imposed data separate from scored quantities. Plan independent
   comparisons on HydroFlow cases with a qualified external solver.
   Freeze numerical tests before implementation. At D6 apply V11 per
   output. Delivery still requires D4a validation and the product checks
   in section 3.

#### Uniform packet challenge

[Q12-C](../science/packet-challenge.md) tests the unchanged polynomial columns from `078c7eb` at a new
spectrum and travel distance. This two-day diagnostic can run alongside
the Q12-B proof. Use the existing U4 signal gates and no solver timings.

1. Verification freezes the Airy reference, inputs, scorer, adverse
   checks and eligibility decision before any candidate replay. Use
   modes 18 to 38 centred on 28, launch at 10 m, probes at 20 and 48 m.
   Save the periodic case through 128 s and the wall case through 240 s.
   Preserve tails. If the windows fail independent checks, abstain.
2. Science replays the original cubic and quintic symbols without fitting.
   Independently verify all three fields and both directions, including
   the complete return. Keep failed U4 results intact.
3. Save scripts, protocol, reports, digests and independent V4 review.
   A successful diagnostic permits study of a transition only. It cannot
   justify an interface, speedup, production change or U5.

[Both uniform columns passed](../science/packet-results.md) on the new
packet. The cubic is a necessary cost comparator. Study the mathematical
transition and identify a regime where the cheaper representation
loses accuracy before spending time on another fixed-patch experiment.
Keep U4 rejected and U5 deferred.

#### Sharp junction

Q12-J is a two-day mathematical study of an isolated interface. It can
proceed independently of packet scoring. It tests a necessary property
of a proposed transition without reopening the rejected U4 experiment.

1. Science derives the scattering problem for a stationary sharp change
   from cubic faces through a common cubic face to quintic faces. Use
   odd cumulative discharge polynomials, unit depth and gravity, horizontal
   step 1/16, midpoint step 1/32, still water and no shear. Include all
   evanescent modes. Establish whether reflection can vanish at an
   interior propagating frequency even with exact work balance.
2. Independent verification checks both directions, interface residual,
   flux conservation, reciprocity and an identical-space control. Test the
   21 prescribed cubic incident wavenumbers `2πj/128` for `j=18..38`.
   Use the same temporal frequency on both sides. Require relative
   residuals and flux errors at most `1e-10` in the declared scaling.
   Reject a missing evanescent component on a nontrivial control. Report
   the reflection magnitudes without using a packet threshold.
3. Save the derivation, program and generated evidence. Seek a counterexample
   in independent review. An isolated junction cannot predict a finite
   patch, an error at a probe, wave pressure validation or a speed benefit.
   No U5, D5 or production decision follows from this analysis alone.

The [single-junction derivation](../science/wave-junction.md) rules out
perfect transmission at an isolated sharp change of degree strictly
inside the common band. The [computed reflected amplitudes](../../validation/reports/research/wave-junction.json)
are small at the sampled frequencies. Their size at one interface does
not determine a packet's return across two interfaces.

#### Higher wavenumber packet

[Q12-H](../science/detail-protocol.md) tests whether vertical degree matters for a return when the packet
occupies the whole difference between the two certified bands. This is a
two-day research diagnostic. Use [Q12-C](../science/packet-challenge.md)
as the low-frequency control. Both uniform orders passed there.

1. Verification takes every positive mode on the same 128 m period with
   `2.1 < kH ≤ 2.7`. This gives indices 43 through 55 and midpoint 49.
   Retain the Gaussian width, launch, probes, depth, time step, cell size,
   pressure and observation operators. Multiply Q12-C window edges and
   horizons by the ratio of exact group speeds at indices 28 and 49,
   rounding to the nearest save. Retain tails and images. Freeze the
   reference, coverage, scoring and adverse checks before candidate work.
   Abstain on an unobservable passage or a missing control.
2. Science tests both degrees on the unchanged signal criteria. Compare
   independent native histories and direct probe reductions. Preserve
   Q12-C as a regression and record the precise cause of any rejection.
   Do not infer the result from single harmonics or extrapolate the
   previous proof beyond its duration.
3. Only a cubic miss and a quintic pass would motivate testing whether
   a patch can achieve this request. A shared failure calls for error
   attribution first. A shared pass leaves the cubic as cost comparator.
   No interface, error estimator, timing or delivery claim is due here.

[Only the uniform quintic passes this packet](../science/detail-results.md).
Even with ideal horizontal and time operators, the cubic misses the
upstream return history limits. This justifies investigating two
interfaces with the prescribed packet and both fixed placements. The
Q12-C control still requires comparison with a qualifying uniform cubic
in its own regime. Do not select placements from measured errors or
assume savings. A new U4 decision needs the full shared-state protocol.

#### Finite region with two transitions

[Q12-P](../science/region-protocol.md) tests the two transitions together before considering a new U4
trial. Use the same high-band packet and its scorer. This is a two-day
technical screen. Its only positive outcome would be a reason to run
the full balance and cost experiment.

1. Verification freezes the two layouts, launch, observations, signal
   gates and consistency checks before evolving any mixed state. Both
   probes must be outside the enriched region. Use the original first
   placement and its mirror about the midpoint of the two new probes.
2. Science advances a single linear state with a cubic or quintic
   cumulative discharge on each face. Use [the same work law](../science/wave-junction.md)
   at both transitions. Run the entire outgoing and returning experiments.
   Compare the two uniform controls against the Q12-H probe archives and
   check residuals in independent coordinates. Test the unchanged
   passage, reflection and pressure requests for both placements.
3. Reject the layout hypothesis on a reproducible signal miss. Abstain
   if checks or controls fail. Even if both pass, require a separate
   preregistration of all U4 structural, budget and economic tests.
   No physical qualification, U5 or solver change follows directly.

[Both placements miss the return histories](../science/region-results.md)
at both probes even though every outward signal passes. Keep U4 rejected.
First assess the accumulated phase error in the lower-degree portions
against the observed shortfall. No new layout or timing trial follows
from this result alone.

#### Propagation along the return path

Q12-L is a retrospective, two-day diagnostic of the Q12-P return
failures. An exploratory calculation already suggested that a phase
correction alone approximates the measured change in elevation. It
leaves a larger residual in pressure. This motivates an independently
checked calculation. The eight saved outcomes are already known.

1. Reproduce the pinned Q12-P report and probe hashes. Work at the
   13 cubic temporal frequencies. Find the matched quintic wavenumbers
   using the discrete horizontal and time operators. Explain uniqueness
   on the relevant branch. Keep the two launch branches, wall image,
   probe filters and actual saved observation windows.
2. Starting with the uniform cubic, change only the phase of the main
   returning wave over the geometric enriched path. Use 20 m to D and
   40 m to U for both placements. No fitting. Compare whole histories
   against each measured signal and against the analytical reference.
   Report residuals in reference units and relative to the observed
   change. Check the zero-length and wrong-sign controls.
3. Examine the phase-only prediction over every enriched length between
   the probes, up to 28 m on departure and 56 m on return. Account for
   between-sample variation. State what is numerical and what is proved.
   Independent verification must check the frequency match and the
   complex history reduction. Preserve any discrepancy. This approximation
   cannot bound scattering or qualify or rule out a physical layout.
   Stop before any layout optimisation or new U4 campaign.

[The phase-only prediction](../science/path-results.md) tracks most of
the change in returning elevation, with larger discrepancies in pressure.
Its numerical length sweep remains above the original limits. Do not
spend another shared-state trial on moving the same region. First
investigate whether a lower-cost column can reduce the propagation
error over the full journey. Retain the uniform quintic as a control.

#### Reduced vertical space

[Q12-R](../science/reduced-protocol.md) is a prospective, two-day **uniform** screen. Use just one new
two-coefficient subspace of the [junction basis](../science/wave-junction.md).
Keep the same balances, launch, pressure recovery and observations.
Choose span {b₀, b₁ + λ b₂} with λ = 1287/8870. This ratio comes from
the last free row of the quintic kinetic stationarity equations at
X = 117/20. Use the mean of the squared numerical values 2.1 and 2.7
as a design convention for X. Those original cuts were physical kH,
not staggered κH. Use this same constant for every mode and experiment.
Do not optimise the coefficient or fit a pressure correction.

1. Verification freezes the candidate, eligibility and all signal
   controls before scoring. Retain the lower and higher packet experiments,
   including their original cubic and quintic results. Add one challenge
   with disjoint frequencies. Take period 130 m, walls at 0 and 65 m,
   modes 37 to 49 centred on the index nearest kH = 2.1. Preserve all
   other physical inputs, mesh, times between saves, launch and probes.
   Scale the original Q12-C windows and horizons by the ratio of exact
   carrier group speeds. Add the travel time of the extra two metres
   at the new group speed for both W return windows, the W spurious
   reflection window and W horizon. Round once to the nearest save.
   Confirm observability, clean replays and adverse controls first.
2. Science derives the reduced dispersion and endpoint pressure, checks
   exact agreement at the anchor and identifies the long-wave penalty.
   Establish positivity of pressure and horizontal bed velocity transfers
   through kH = 2.7. Report the adverse κH = 6 control and refuse unknown
   or nonzero shear. Check the original U4 packet as a regression.
3. Compare against both uniform controls with independent column matrices
   and probe histories. Require all three packet journeys in both
   geometries to pass all original signal gates for the reduced column.
   A failed consistency check or ineligible reference means abstention.
   Reject any signal or sign miss in scope. Retain adverse results.
   No speed claim follows from counting coefficients. Do not retry
   different anchors, tune placements, reopen U4 or start U5 from this
   experiment. Record a decision on whether a useful cost test remains.

[The reduced and quintic spaces passed](../science/reduced-results.md)
on all three uniform packets. The reduced space lost some accuracy
on the lower band. Measure total native cost against all qualifying
uniform alternatives before considering any further local candidate.
These results do not open U5.

#### Uniform cost at matched requirements

[Q12-T](../science/cost-protocol.md) is a two-day technical trial. Measure the reduced, cubic and
quintic columns from Q12-R in the same native physical-space solver.
Keep the three packets and the original regression separate. Run
both geometries with the same full histories, time steps, endpoint
pressure and archived fields. Preserve all Q12-R observations and
misses. Keep the zero-shear restriction and the adverse sign check.

1. Before timing, freeze the protocol, solver, external checks and
   environment. Require complete native replay against Q12-R to
   `1e-10` in its natural scales, exact saved times, repeatable bytes,
   the same signal decisions and deliberate corruption detection.
2. Follow the [paired cost rule](../science/patch-protocol.md#sentinels-timing-and-decision)
   on one pinned CPU. Count setup, physical-space solves, diagnostics
   and complete result writes. Compare the reduced space with every
   qualifying alternative for each packet, including the cubic where
   eligible. Require a median ratio at most 0.90 and a strict win in
   four of five rounds for each comparator in both geometries.
3. Restrict conclusions to the successful requests. Keep a miss on
   any primary request as a failure of a general saving. Missing or
   inconsistent evidence leaves the conclusion open. Neither a cost
   advantage nor agreement on these waves qualifies an adaptive
   region, reopens U4 or starts U5.

[The reduced space saves time](../science/cost-results.md) on the higher
and crossing packets. It offers no useful saving over a qualifying
cubic. Do not retry a local patch on these uniform requests. Require
a demonstrated local need and a cheaper qualifying representation
elsewhere before the next independently frozen transition experiment.

### Laboratory load eligibility

Q12-F checks whether an external measurement can challenge the wave
pressure response before any score is computed.

1. Register the FloWave source and its licence. Verify the archive and
   inventory, including quiet controls. Report missing timing information,
   count discrepancies and exceptional runs without repairing them.
2. Derive the observation for a finite plate independently. Separate
   incident forcing, surface observations and loads. Identify assumptions
   about sign, direction, phase, alignment and measurement uncertainty.
3. Withhold scores where inputs, uncertainty or independence are missing.
   Freeze a separate prospective protocol before any numerical comparison.
   This check cannot qualify a wall return, reopen U4 or start U5.

[The plate observation](../science/plate-observation.md) is a spatial
integral. Keep the experiment unscored pending independent calibration,
timing and uncertainty evidence. A conditional load test could use a
measured surface wave as input. Such a test cannot qualify propagation
or a return from a rigid wall.

### Spatial need

Q12-S asks whether two requests on one two-band launch justify different
vertical detail. Limit this analytical screening to two days.

1. Preregister the spectrum, window, probes and controls. Verify the
   independent Airy reference and bound the short component across the
   entire distant region. Abstain on failed or inconclusive eligibility.
2. Freeze the scoring rules and adverse controls independently of the
   candidate implementation. Obtain independent review before scoring.
3. At identical initial elevation and discharge, test one, two and three
   coefficients in uniform space, with analytical horizontal propagation
   and time evolution. Require one coefficient to fail near and pass far
   while the same two-coefficient choice passes both. Retain all outcomes.
   A positive result permits a subsequent cost test only. Otherwise stop
   without adjusting the launch or windows. Leave D1, U4 and U5 unchanged.

[The analytical comparison](../science/spacing-results.md) met the
preregistered pattern. Next compare the measured cost of one coefficient
with **every** qualifying uniform alternative on this launch. Recheck
both probes under the numerical discretisation used for timing. Stop if
the accuracy pattern disappears or no saving survives against the
cheapest qualifying uniform control. Keep any transition out of this test.

### Cost of the far request

[Q12-E](../science/distant-cost.md) is a two-day numerical test on the unchanged Q12-S launch.

1. Before looking at numerical results, freeze one grid, step, point
   observation rule, independent discrete solution and controls. Keep the
   continuous Airy target, both windows and all signal limits. Verify the
   full-field calculation before measuring elapsed time.
2. Abstain on invalid evidence. Stop if one coefficient no longer fails
   near and passes far, or no common two-coefficient choice passes both.
   Keep every result and do not retune the discretisation.
3. For the far request only, apply the [paired cost rule](../science/cost-protocol.md#decision-per-request)
   against every other far-qualified uniform space. Include both probes
   and identical field output in all runs. Report joint qualifications
   separately. Stop on any missed comparison.

Even a win only establishes a uniform cost difference on the far
request. The one-coefficient run still misses the joint task. No local
switch, U4 reopening, U5 indicator or production change follows.

[The measured comparison](../science/distant-results.md) confirms the
accuracy split and a saving on the far request. Both two-coefficient
spaces meet both requests. Use the faster qualifying joint strategy
as a control in any future study. Require independent preregistration
of an actual coupling and its costs before drawing a local conclusion.

### Energy bound at a fixed transition

[Q12-M](../science/transition-bound.md) screens a sufficient error
bound for one fixed restriction of the cubic column to one coefficient.
Use Q12-E's common launch, scoring window and qualifying cubic reference.
Cap the comparison at two working days.

1. Review the projected weak form and energy argument independently.
   Pin the exact discrete comparison, the evaluator and adverse controls.
2. Bound the contribution of one interface residual. Verify the scalar
   history and both point observations against the earlier uniform code.
   Require controlled rounding for any strict mathematical decision.
3. Stop if that contribution alone exhausts the elevation error budget.
   If inconclusive, retain the incomplete evidence. A surviving bound
   would still require an independent cost review before further work.

Do not infer a failure or success of the mixed equations. Keep the U4
decision and U5 deferral. No production change follows.

[The screen](../science/transition-results.md) ruled out the sufficient
energy estimate at the near probe. Mixed accuracy remains unknown.

### Direct fixed mixed response

[Q12-N](../science/mixed-response.md) tests the fixed Q12-M equations
against the two Q12-E requests. Freeze the equations, physical checks,
adverse controls and cost rule before implementation. Verify a separate
native solution independently before scoring. A signal miss skips
timing. Keep the U4 rejection and U5 deferral. No production change.

[Both probes passed](../science/mixed-results.md). The mixed implementation
lost all five timing pairs against uniform cubic. Stop this fixed-layout
trial. The point at 170 m samples the entrance to the simplified region.
A future proposal needs an independent reason to expect a cost advantage,
a transmitted signal and a measurable return before another shared-state trial.

#### Curved background currents

The [curved-current counterexample](../science/curved-shear.md) extends
U1 to two profiles outside the prescribed affine family. A signed first
moment does not identify their modal phase. This retrospective diagnostic
informs the D6 output review. Keep U4 rejected and U5 deferred.

Separate the open or periodic shear question from a wall test at rest.
A steady parallel background current crossing a closed end would violate
impermeability. For a future transmission and return case require a
known reflector, a reflection-free comparison, directional observations
on either side of the variable-detail region and independent synchronized
bed pressure. The [plate measurement](../science/plate-observation.md)
integrates force and cannot by itself meet these conditions.

For the periodic example, one mixed factor stores 14,847 rows with
four band, two border and two correction coefficients, plus a two by
two block. At eight bytes per coefficient this gives 950,240 bytes.
A uniform cubic factor stores 8,192 rows with two gains and four
propagation coefficients, or 393,216 bytes. See the [mixed matrix](../../scripts/research/mixed/model.rs),
[mixed solver](../../scripts/research/mixed/factor.rs) and [uniform solver](../../scripts/research/cost/factor.rs).
These counts describe coefficient arrays only. Neither memory traffic
nor time per operator has been measured. No GPU extrapolation follows.

Before a new mixed prototype, budget the full pressure and propagation
solves against the fastest qualifying uniform case. One candidate worth
costing is exact elimination within uniform segments, retaining a small
system at their interfaces. Include condensation, the interface solve,
back substitution, storage, field writing and diagnostic recovery.
Reuse factors only for fixed operators. This is an untested alternative.
First isolate solver cost on identical matrices and right-hand sides,
then compare representations with matched kernels and a common writer.
The decision must use equal requested outputs and full elapsed times.
The [Q12-N cost result](../science/mixed-results.md) stands.

### U5. Make the accuracy decision falsifiable

1. Immediately after U4 passes, verification reserves independent cases before science tunes an
   indicator. Include smooth flows, coarse and fine runs sharing a bias,
   unknown profiles, dry fronts, shocks and sparse output times. Use the
   [D1 false acceptance](../../validation/reports/gates/d1/evidence/adaptive.md)
   as a required adverse control.
2. Estimate horizontal, vertical, temporal and output-sampling effects separately.
   Report uncertain inputs and missing physics separately from discretisation.
   Check the chosen output against independent solutions or qualified data.
   Report false acceptances, unnecessary enrichment, refusals and cost.
   Require zero false acceptances on the frozen set and a successful, useful
   decision on supported cases. Abstaining everywhere fails. Retain the
   existing CAP-6 limits for A12. Do not extrapolate them to other outputs.
3. Publish the evidence as soon as it exists. At [D6](d6.md) closeout, review the table for each candidate output.
   If a test is missing or fails, keep the relevant claim unavailable. The
   alpha ships only established capabilities. Record the decision separately
   from the alpha verdict.

## 3. D4a implementation decision

At the D6 technical review, consider F-ADP-001 for D4a under V11 only for outputs backed
by U2 to U5. Recheck the decision at [D4a](d4a.md) entry before selecting
the model family. Record one outcome and its evidence in the architecture
decision, even if a trial did not finish.

- **Proceed within a declared envelope.** Schedule a common-state implementation
  behind the existing engine contract. First verify a full D1 step, bed sources,
  rest, friction and wet/dry regression with enrichment disabled. Then verify
  the enriched study against the frozen interface tests, laboratory observations
  and independent software. Include wave phase, pressure and applicability.
- **Restrict.** Retain useful uniform multilayer or separate local calculations
  under F-LOC-001 and F-LOC-003 if qualified. Leave unsupported adaptive
  outputs unavailable and record what evidence would reopen the question.
- **Defer.** Preserve failures and D1. Reopen only on new evidence addressing
  the failed hypothesis. Do not lower thresholds or represent a separate
  local replay as adaptive delivery.

For a successful candidate, first expose a preview of the proposed refinement
areas with reasons, uncertainty, run cost and unsupported regions. Require
engineer approval or adjustment. Re-evaluate the edited proposal before
execution. Save the approved map, inputs, level history, achieved estimate,
limits and refusals. Replay through CLI, API, MCP and Studio. Test that changing
Plan or Relief cannot alter physics. Verify interpretation in fresh usage
sessions before marking F-ADP-001 delivered.

## 4. Limits and housekeeping

The initial domain is a single-valued free surface over a fixed bed.
Overturning sheets, entrained air and impact loads require separate evidence.
[D4b](d4b.md) remains a bounded investigation. No general CFD product, hidden
model switch, automatic approval or safety qualification follows from this work.

The coordinator [selects local checks by risk](../testing.md#checks-on-every-change) and obtains independent written V4
review. Follow [shared controls](conventions.md) for engine changes, frozen
evidence and mandatory failures. Remove only disposable runs and caches after
archiving commands, inputs, scripts, hashes, counterexamples and decisions.
A failed research hypothesis closes that branch of research. It cannot waive
a delivery gate or prevent independent work on the validated reference.
