# D2-11 second public assessment

**Failed, with two incorrect peak readings and incomplete evidence.**
The [recorded outcomes](round-two.json) include all scheduled positions
on `14e07b9`. Unknown values for unfinished trials are omitted. No result
was transferred from the [first assessment](baseline.md).

The panel, budgets, scoring and guide were unchanged. A generic typed
command envelope replaced plain JSON. This prevents a clean attribution
of changes to the interface alone. A full local check replayed 392 usable
decisions over 22 scored attempts in A and 370 over 27 in B. Counts
exclude rejected tool requests. The two local trace hashes are in the
outcome file. A is the complete saved directory at interruption, B is
the runner's normal archive.

## Findings

- Both main models completed the README exercise three times each. All
  six main-model readings of bridge depth matched the archive. A stopped
  at the process time limit during attempt 23. Attempts 24 to 27 were
  unexecuted. The comparison evidence is incomplete.
- **Blocking reading error.** In A16 and A17 the small model read 1.08 m
  instead of 1.37 m. The selected cell showed the depth at zero seconds.
  The maximum was below the visible area. The new readout places frame
  depth and saved maximum together, with separate times. It withholds
  the maximum without verified coverage and an admissible location.
- **Blocking measurement defects.** Four quality answers in B lacked
  a recorded opening of the archive. A page could finish loading between
  observation and capture. The runner now verifies matching observations
  before and after the image and records its digest. Five main-model
  terrain submissions lacked proof that the corrected inspection was
  visible. The interface now brings its heading and file name into view.
  The other main-model terrain attempt passed within the original budget.
- **Disruptive navigation.** In B21 the browser stopped responding while
  a native dialog requested confirmation of discarded edits. Studio now
  asks inside the page. Keyboard focus starts on keeping the changes.
- **Blocking isolation failures.** The coordinator rejected tool requests
  in A07, A09, A18, B08, B09, B16 and B17. Their replies were discarded.
  The isolation guard remains in effect.

## Follow-up controls

A [checkpoint](../../../../usage/runner.md) may now separate complete
attempts. A paused series must retain every original score, including
failures. Only the next scheduled attempt can start. Abruptly interrupted
series such as A remain ineligible.

Before the next trial a separate, preregistered command check used an
unrelated static number image. Each of GPT-6 Luna and GPT-5.6 Luna passed
three independent sequences of file isolation, observation, click and
integer submission. The rule retained the incumbent when it passed.
The small tester therefore remains GPT-6 Luna. This screen tests command
handling only. It cannot certify reliability on a multi-step study.
