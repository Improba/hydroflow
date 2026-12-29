# What HydroFlow can reuse from GazFlow

E0 inventory of GazFlow revision `1ca02397`, 29 December 2026. Paths are relative to the GazFlow root. The [inventory report](../../validation/reports/gates/r0/e0-inventaire.json) contains the machine-generated counts. The recommendations reflect a code review.

## Summary

- **Reuse with minimal changes.** The desktop shell, its protocol with the engine and local server protection worked in a trial.
- **Adapt.** Installer builds, installed application checks, CPU budgeting and the performance benchmark.
- **Study without copying.** The job queue, progress stream, contracts, map and styling.
- **Little of the frontend is reusable.** It contains 17,786 lines excluding tests and generated types. Of its 45 components, 39 depend on Quasar and nearly all use gas network concepts.

## Components

The domain column gives the percentage of nonblank lines containing a gas or network study term. This vocabulary measure misses coupling expressed without those terms. The minimum edit count includes lines with domain terms or the product name.

| Component | Main paths | Lines | Domain | Minimum edits | Estimated effort | Recommendation |
|---|---|---|---|---|---|---|
| Desktop shell (Tauri 2) | `desktop/src/`, `desktop/tauri.conf.json`, `desktop/capabilities/` | 684 | 1.1% | 29 | low | **reuse** |
| Local server protection | `back/crates/gazflow-server/src/api/site.rs`, `origin.rs` | 535 | 0.6% | 14 | low | **reuse** |
| UI to desktop bridge | `front/src/services/desktop.ts`, `front/src/utils/downloadBlob.ts` | 164 | 2.0% | 5 | low | adapt |
| CPU budget | `back/crates/gazflow-server/src/cpu_budget.rs` | 374 | 0% | 5 | low | adapt |
| Alternating performance benchmark | `scripts/compare-bench.py`, `scripts/bench-ci.sh` | 567 | 2.0% | 13 | low | adapt |
| Linux and Windows installers | `deployment/desktop/`, `.github/workflows/desktop.yml` | 563 | 10.4% | 76 | medium | adapt |
| Installed application checks | `deployment/desktop/try_app.py` | 263 | 11.4% | 27 | low | adapt |
| Server entry point and router | `back/crates/gazflow-server/src/main.rs`, `api/mod.rs` | 436 | 6.7% | 58 | low | study |
| Job queue and progress | `store/jobs.rs`, `api/v2/transient/stream.rs`, `queue.rs` | 980 | 5.7% | 54 | underestimated | study |
| Local database and backup | `store/mod.rs`, `store/backup.rs` | 709 | 7.1% | 48 | underestimated | study |
| Contracts | `docs/contracts/`, `scripts/check-openapi-v2.py`, `front/src/services/apiV2.ts` | 6,161 | 14.3% | 949 | high | study |
| Map | `front/src/components/CesiumViewer.vue`, `front/src/utils/mapCamera.ts`, `mapLod.ts` | 1,714 | 21.4% | 336 | high | study |
| Plots | `front/src/components/transient/AnalysisChart.vue` | 948 | 13.0% | 117 | medium | study |
| Styling and application shell | `front/src/css/app.scss`, `front/src/layouts/StudiesLayout.vue` | 491 | 4.6% | 28 | underestimated | study |
| CI and scripts | `.github/workflows/ci.yml`, `scripts/ci.sh` | 405 | 15.4% | 79 | medium | study |
| Web deployment | `deployment/web/`, `docker/` | 193 | 5.8% | 48 | low | study |
| Timeline | `front/src/components/transient/TransientTimeline.vue`, `useReplayDay.ts` | 458 | 14.5% | 64 | medium | omit |
| Accounts and access control | `api/access.rs`, `store/access.rs` | 1,169 | 1.9% | 25 | N/A | omit |
| Native gas simulation libraries | `deployment/desktop/ipopt-windows.Dockerfile`, `python-windows.json` | 128 | 23.5% | 28 | N/A | omit |

“Underestimated” indicates a low vocabulary count where code review found structural dependencies on gas simulation or Quasar. These components require a rewrite.

## Reuse trial

The trial copied and renamed the desktop shell and both protection modules, then connected them to a stub engine that performed no simulation. Details are under `essai_de_reprise` in the inventory report.

- Both server modules compiled independently with their original logic. All six server tests and three desktop tests passed.
- In a clean Ubuntu 24.04 container, the shell started the engine, received its port, opened the UI and called the API. Closing the window stopped the engine.
- Recent versions of a Tauri plugin require Rust 1.94. Keep GazFlow's separate compiler and dependency lockfile for the desktop shell so the engine remains independent of Tauri.

The trial did not build an installer or run on Windows.

## Component notes

**Desktop shell.** The shell starts the same server as the web version on the loopback interface. The engine announces its port on stdout and stops when stdin closes, even if the shell crashes. A random secret restricts access to the shell. Remove the environment variables for gas simulation libraries and the step that copies the example gas network.

**Local server protection.** `site.rs` serves the UI and verifies the secret. `origin.rs` rejects cross-site requests and unknown hostnames. HydroFlow needs these safeguards as soon as the API listens locally, even before a desktop shell exists.

**Installers.** Keep the older build image to support more systems, generated license notices and the installation and removal test. Remove IPOPT, the Python interpreter and the downloaded example from `build.py`. The workflow takes well over five minutes, so keep it outside PR checks.

**Queue and progress.** Retain time-limited job leases with recovery after interruption, deduplication of repeated requests and progress replay from the archive. GazFlow stores every message in memory and each message contains a complete time step. For 2D results, stream only progress and retrieve fields separately.

**Contracts.** GazFlow derives types from a handwritten API description of 4,966 lines. HydroFlow plans to generate contracts from a single Rust definition (E4). Keep the check that compares actual server responses with the contract.

**Map.** The component draws network points and lines and reads the gas data stores directly. HydroFlow needs field rendering. Keep the precautions for disposal and resizing. Split the implementation into smaller files than the original 672-line component.

**Plots.** `AnalysisChart.vue` includes a generic 100-line SVG chart with keyboard-accessible points. Its keyboard interactions provide a useful model, but the chart cannot support dense series.

**CI.** GazFlow budgets 60 to 90 minutes for some stages. These stages exceed the five-minute limit. Keep the comparison between generated types and tracked files, and run alternating performance measurements outside PR checks.

## Conditions to verify before reuse

This inventory estimates technical effort. It grants no permission to reuse code.
Before reusing a component, verify rights to the component and its dependencies,
check WebKitGTK distribution terms for the chosen package format and record the
source and revision. Gas simulation libraries remain out of scope. The deliverable
contains no GazFlow files.
