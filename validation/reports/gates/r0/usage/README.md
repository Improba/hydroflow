# R0 reading and mockup reviews

**Review open.** The third and final iteration of this wave has one blocking finding.
The fictional bridge peak is displayed without establishing whether the probe lies
in an excluded region. Treat its applicability as unknown. Do not use the example
to support an engineering claim.

## Reading the README

The [static checks](static.json) cover controlled terms, sentence length and the
public mission schema. Three fresh readers each scored 10/10 against the
[preregistered rubric](../../../../usage/readme/rubric.toml). See the
[responses and rationale](readers.json). These are agent results. The three
models share one provider, so coverage remains incomplete under fallback V4.

## First clicks and critique

Two models reviewed screenshots in new isolated sessions on each pass.
They saw six prompts and six screenshots in order. The queue screenshot appeared
twice for different goals. Each model supplied a first-click coordinate for
each task or abstained, then evaluated orientation, terminology, feedback,
error prevention and the visibility of evidence and limitations. Scoring used
the target destinations selected in advance and measured link rectangles.
These results measure intended first clicks in layout sketches. The six public
missions have yet to run end to end.

| Iteration | New engineer | Safety reviewer | Finding |
|---|---:|---:|---|
| [1](review-1.json) | 5/6 | 5/6 | Both opened results first to judge reliability. The missing bridge series blocked reading the peak. |
| [2](review-2.json) | 6/6 | 6/6 | Explicit offline entry, bridge series, quality action and warning added. Reviewers noted unequal warning prominence and unclear launch readiness. |
| [3](review-3.json) | 4/6 | 5/6 | Both runs now show warnings. One reader opened results instead of diagnostics. Both abstained on bed provenance because they saw the assumption directly on the screen. Neither abstention scores as a target hit. |

[Layout measurements](layout.json) cover nine pages, three window sizes, six
alternative states per page and the projection switches. The 198 observations
passed the stated contrast, size and fit checks. The [separate Reyran trial](../field/README.md)
checks rendering and synchronisation. Neither trial covers human usability.

## Before closing R-D3

- Resolve the blocking finding by relating each probe to the exclusion mask. Show
  applicability beside each peak and in the comparison. If the mask is absent,
  label the value unverified at the point of use. Check locations inside, outside
  and on the edge of an excluded area. Do not infer this from distance alone.
- Recheck access to diagnostics, the bed source record and explicit acceptance of
  assumptions before launch. The final review lists the remaining minor findings.
- Follow the three-iteration limit in the [product plan](../../../../../docs/plans/archive/r0-produit.md).
  Carry the blocker into the next review. Obtain an independent second provider
  for both the screen critique and the README. No approval is implied.
