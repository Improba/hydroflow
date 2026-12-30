# D2 newcomer screenshot assessment

Verdict: pass for the displayed segmented-boundary states, with a minor orientation improvement and explicit evidence limits. Reviewed outlet at `651c710`; no implementation or other review reports inspected.

Basis: `AGENTS.md`, `docs/PRODUCT.md`, interface principles, D2-6 and the screenshot rubric in `docs/testing.md` (orientation, terminology, feedback, error prevention, quality and limitations). The Checks and Plan mockups provide the relevant condition explanations and stable-view pattern; neither specifies an exact segmented editor.

Coverage: visually inspected all three 1440 x 960 images in `.work/outlet-browser-2DOhUD/`.

- `outlet-north-wall.png`: West visibly has two segments. The selected rows 1 to 4 are a mirror wall. The explanation states that rows increase north to south, gives northings 6,600,000.75 to 6,599,960.75 m and a 40 m edge length. This makes the northern segment understandable without knowing an array convention.
- `outlet-south-free-outflow.png`: rows 5 to 12 explicitly identify the southern segment, with northings 6,599,960.75 to 6,599,880.75 m and an 80 m length. The two displayed ranges are consecutive and the endpoints meet. The selected condition and segment summary both say Free outflow.
- `outlet-reopened-north-free-outflow.png`: rows 1 to 4 retain their displayed position and 40 m length while both condition labels now say Free outflow. This is visually consistent with editing the selected segment.

The side selector, segment selector and condition selector establish a clear editing hierarchy. Mirror wall and free outflow each have a visible explanation and Prefilled label. Initial depth remains labelled as a per-cell grid in all three images. Plan, units, initial time and research-model wording stay visible. The working-copy label, Back to original and Save as new study communicate preservation of the original. These support the mockups' explicit assumptions and engineer control.

Minor finding: the selected segment is not visibly highlighted on the map. A reader can locate it using West, the north arrow and row-direction text, but a map marker would make the relationship faster to grasp. This does not block understanding in the supplied states.

Limits: screenshots establish displayed state, not successful interaction or persistence. The reopened filename alone does not prove a reload occurred. The southern segment is not shown after editing the northern segment, so its preservation cannot be verified visually. Original-study bytes, per-cell values, keyboard behavior, dropdown contents, validation errors, contrast measurements, target-size measurements and other viewport sizes were not tested. No holdouts or network were accessed. This is an agent screenshot critique, not an isolated timed usability test or a complete D2 conformance gate.
