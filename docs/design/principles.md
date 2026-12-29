# Interface principles

The [product catalogue](../PRODUCT.md) defines scope. These principles apply its
constraints to the [personas](personas.md), [journeys](journeys.md) and
[mockups](mockups/README.md). They guide review before any production screen is built.

## Design direction

Combine **Instrument** and **Relief**. Keep the study tree, properties, readings,
time controls and evidence in stable positions around the main view. The engineer
chooses **Plan** for a lightweight view from above or **Relief** for a view of the
same field on the terrain. Opening another quantity, moving the time cursor or
selecting a probe must never trigger a change of view.

Keep the selected quantity, time, probe, section, variants, units, scale, warning
state and hatching when the view changes. Label Relief as a terrain view of a 2D run.
Show vertical exaggeration when it applies. Plan remains available without a graphics
accelerator. The visual choice does not determine the rendering library or alter
the catalogue status of F-STU-008, currently under consideration.

## 1. Leave decisions to the engineer

Every value affecting the outcome needs an explicit choice or a clearly labelled,
editable default. Give the reason and source beside each default. Collapsed advanced
settings show the total and the number changed. Offer assistance on request,
preview its effect and wait for agreement. Never repair data silently.

For example, show the current friction value, explain why it suits a natural
channel without dense vegetation and provide an edit action. A bare prefilled field
does not tell Lucie who made the choice.

**Basis** · Product principle 4, F-STU-003 and F-2D-003. F-PRJ-012 and F-1D-005 are excluded.

## 2. Show every result with its limits

Place run state, applicable range and the nature of the data next to each result.
Use hatching outside the valid range. Keep a consistent legend for measured,
calculated and assumed values. Make the model description and validation matrix
reachable in one action.

When a run fails, stops early or does not converge, preserve that state on maps,
curves, comparisons and exports. For example, show a muted map with a visible
non-convergence notice and open the failed diagnostic. Hélène and Nadia should
see the reason before reading the number.

**Basis** · Product principle 3, F-QUA-004, F-QUA-006 and F-QUA-007.

## 3. Trace numbers to calculations

Every value must come from an input or a calculation. Link a probe maximum to its
variant, run record and input data. Label estimates of runtime and resource use explicitly (F-EXE-005).
Identify missing values as unavailable. An agent must never fill a gap with a guess.
Fictional values in a mockup must be labelled wherever they appear.

**Basis** · Product principles 2 and 3, F-QUA-001, F-MCP-004 and F-PRJ-007.

## 4. Identify every source

Show the source, licence, date, hash and transformations for each input.
Map gaps and state how the calculation handles them. A survey may miss the bed
under the water. Keep the engineer’s bed assumption visible on the result, with
a direct route back to its definition. This matters both to Karim during preparation
and to Nadia during review.

**Basis** · Product principle 3, F-PRJ-004, F-PRJ-006 and F-PRJ-007.

## 5. Show what changed

Creating a variant leaves the original intact. Keep the table of changed assumptions
visible during comparison, even if it has just one row. Give the original and new
values together. Before an agent edits a study or launches a run, its plan must
identify the changes. Afterward the comparison must let Thomas verify them.

**Basis** · Product principles 3 and 4, F-PRJ-009, F-CMP-002 and F-MCP-005.

## 6. Keep the same study across interfaces

The Studio, CLI, API and MCP share one study file and calculation contract. Use
consistent terms and show where to find the study file and run record. Another
engineer should be able to repeat the run. Displaying an equivalent command
in the Studio remains under consideration.

**Basis** · Product principle 1, F-PRJ-001, F-CLI-003, F-QUA-002, F-API-001 and F-MCP-001.
F-STU-014 is under consideration.

## 7. Respect the resolution and physics of the calculation

Signal interpolation between cells or recorded times. Avoid reflections, foam and
photorealistic water. Changing the view cannot create new physical information.
A 2D run cannot answer a structural load question. Keep the separate local 3D
scene distinct from Relief.

**Basis** · F-STU-005 and the product goals in section 1.5. F-STU-008 is under
consideration and F-STU-011 is excluded.

## 8. Use the language of hydraulic engineering

Use SI units for axes, legends and readings. Keep number formatting consistent
with the selected language. Use water depth, velocity, discharge, hydrograph,
longitudinal profile, cross-section, friction, wave front and wetted area.
For example, label a plot “Discharge at the gorge section (m³/s)”.
Pair colour with text, line style, shape or lightness. Instrument uses tabular
numbers so adjacent readings align. Keep keyboard focus visible in both views.

**Basis** · F-STU-004, F-STU-006 and F-STU-007.

## 9. Keep state and recovery visible

Show actual progress in simulated time. Use words and distinct symbols for queued,
running, completed, failed, cancelled and interrupted runs. A completed calculation
can still produce a result that did not converge. Keep those two states separate.

Every error names the location, problem and expected value or action. For a missing
downstream condition, invite the engineer to specify a water level in metres or
choose free outflow. Cover empty, loading, partial, failed, non-converged and
offline states for every screen. Explain when a state does not apply and provide
a route back.

**Basis** · F-EXE-001, F-EXE-002, F-PRJ-002, F-STU-003, F-QUA-003 and F-QUA-006.

## 10. Work locally by default

Keep the Studio usable without external services. Make the base map optional.
Before requesting public terrain, identify the area to be sent and ask permission.
Cache retrieved data locally and show when it is reused. Local calculations
require no account. A network failure must leave local files accessible.

**Basis** · Product principle 5, F-DIS-001, F-DIS-002, F-STU-010 and F-PRJ-005.

## Resolving conflicts and reviewing changes

Preserving judgment and showing limits come first. A quieter layout cannot justify
hiding a warning. A shorter workflow cannot justify an unexplained default.
Document any deliberate exception and its reason on the mockup.

Review orientation, terminology, state feedback, error prevention and visibility
of evidence and limits using the [review plan](../plans/r0-produit.md).
Change a principle through a pull request citing the product entry or persona
that motivates the change.
