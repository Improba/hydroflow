# D2-11 public baseline

**Both batches failed.** The two main models met the reference minimum.
That does not establish usability. The panel missed a numerical cause and
eight attempts were incomplete or unverifiable. No uncaught console error
was observed. These were isolated model decisions, with no human testing.

| Task | GPT-6.2 Sol | GPT-6.1 Terra | GPT-6 Luna (small) |
|---|---:|---:|---:|
| First study from the README | 3/3 | 2/3 | 0/3 |
| Bridge peak | 3/3 | 3/3 | 0/3 |
| Compare depths | 3/3 | 1/3 | 0/3 |
| Review quality | 3/3 | 3/3 | 0/3 |
| Recover terrain | 0/3 | 0/3 | 0/3 |
| Bed source | 3/3 | 3/3 | 0/3 |

## Trace history

The following local trace archives were recorded outside Git. Keep these
distinct from the clean gate. The [public protocol](../../../../usage/README.md)
and all budgets are unchanged. The executor used Chrome 159.0.8154.107 on Linux.
OpenAI provided all three models. Each screen decision used an ephemeral,
isolated medium-effort session. The only memory was the tester's previous
responses in that attempt. The clock included the model calls and waits.

- On `1b96f8f` the launcher captured the page while Chrome was still
  scrolling. An accurate click missed a moving link. One tester abandoned,
  one attempt was interrupted, and 25 were unexecuted. Archive
  `8c326d289911f870fe646b4f2ae419084140f1158cd28f1daf3b0f89e20cacf7`.
  On replay the link moved from 683 to 365 px between the immediate frame
  and a delayed observation. With smooth scrolling disabled both were 365 px.
  The independent [delayed click control](../../../../usage/runner/scroll.test.mjs)
  passed three times before restarting the full panel.
- At `cd1bf73` the first batch stopped when the coordinator rejected a tool
  request in attempt 16. The original trace is
  `3694c879e5f4318ee96c9593639e26cb5ae6fd8578b8f52ee2cb7ad3a47828ff`.
  A separate reconstruction verified the original 15 scores, retained attempt
  16 as an execution error and ran exactly attempts 17 to 27 from the same
  approved fixture copies. The [first batch](baseline-a.md) is a failed
  reconstruction for diagnosis only. No rejected reply was used.
- The [second batch](baseline-b.md) used the same revision and testers.
  The coordinator terminated only the affected attempt for a tool request
  and retained an execution failure. Empty or malformed replies in the
  baseline were recorded as abandonments. These are format failures,
  not reliable evidence of voluntary abandonment. An audit replayed all
  scores and checked 406 and 280 recorded responses respectively against
  the assigned prompts and frame digests. The coordinator rejected tool
  events before processing replies. It retained no usable reply for them.

## Findings and changes

| Severity | Observation | Change to test |
|---|---|---|
| Blocking | In B08 the small model read the incomplete simulated time as a time limit. The actual solver exhausted the accepted step count. | Show the recorded step count and cause together with the unconverged status. Keep the saved diagnostic warning. |
| Blocking | All six main-model recoveries used the 30-action limit. Both models repeatedly tried the native date picker. | Accept an edition date as a single pasted string. Reject ambiguous and impossible dates. Keep the original survey and metadata checks. |
| Blocking for measurement | Tool requests, invalid gestures, empty replies and missing evidence prevented qualification. | Use the same typed response envelope for every model in a new series. Keep the isolation check and all failures. The change in transport precludes attributing any improvement solely to the UI. |
| Disruptive | A06 exhausted 42 actions. PageDown changed the focused observation selector. Two peak readings took 11 actions apiece. | Expose saved points directly and focus the requested summary when it loads. |
| Disruptive | A23 abandoned and A24 exhausted 21 actions. The available runs were hidden behind two selectors. | Show recent runs, with explicit A and B choices. Keep all runs accessible and require explicit comparison. |
| Disruptive | A04 took 40 actions and reported unclear startup instructions. | Separate the real calculation, storage test and fictional mockups in the README. |
| Minor | Chrome requested a missing site icon in each session. Four other HTTP errors were intentional rejections of incomplete terrain. | Supply a local icon. Retain the expected rejection evidence. |

The score denominators include every planned attempt. The two main models
and the small model have different failure patterns. No result here establishes
human performance or scientific accuracy.
