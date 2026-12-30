# D6-2 packaging and service preflight

**Partial result, 30 December 2026.** The staged Linux service passed.
The original inventory below was taken at `0af37b0`. See the
[decision](../../../../docs/architecture/adr/packaging.md) and
[guide](../../../../docs/guides/packaging.md).

## Observed staged trial

One offline release build at `2048eb3787e8406b7744c222f4091e8a44970fb8`
on Ubuntu 24.04.5 x86-64 used Rust 1.93.1 and GCC 13.3.0. The first
sandboxed attempt was denied permission to bind a port. A fresh directory
(`check2`) received the same AppDir and manifest. The preflight verified
all five hashes, observed only the loopback listener, checked disallowed
hosts, origins and paths, and compared the CLI and HTTP resolved study
and field hashes. The cancelled worker exited without forced cleanup.
The server terminated on SIGTERM and its listener closed. The
[preflight log](packaging-linux.json) records the observations. This run
predates the integration of #101. It makes no claim about later binaries.

SHA-256 of the staged files from `scripts/software/packaging/linux.sh first`

```text
080158a795694d00b38e088d8498502e1f5719a994876ac4f28b278857c94e3e  AppRun
e8bdb4f3230a192d113881e2ce2ed6be11dcd03e8d38c06d7008586d39296f3a  usr/bin/hydroflow
115eb209f232bf3aa3e53496e7261eccd58cbcf8a79c7cb777615c5dab76aaf8  usr/bin/hydroflow-server
9b936bf07427a3b4bb5f2145dbf72357e4389329652ea9bec36b7bc41582e7a9  usr/bin/hydroflow-runner
4ccf7b7c8a8dafcdcd89045e7b4f8bbe70a0d0b0e3a8fb099260a95495a0752e  usr/bin/hydroflow-mcp
```

## Scope

Prepare the F-DIS-003 and F-DIS-004 non-UI handoff. Use the existing CPU
execution path and the [synthetic lake-at-rest example](../../../../crates/hydroflow-model/examples/hydraulic.json).
The [D1 report](../d1/interfaces/logiciel.md#hydraulic-parity) documents the
extended parity case derived from the same example. Keep the Tauri
experiment in a separate workspace under the project's disposable
`.work/packaging/` root. Build the application binaries from the
existing Rust workspace. The packaging launcher exercises installed sidecars
without creating a window. Assemble a minimal AppDir and a per-user NSIS
recipe around the same payload layout. Evaluate the Tauri build prerequisites
separately. Shell integration, Studio assets in the delivered desktop app,
navigation permissions, usage testing and installed alpha qualification
belong to final integration under T10.

Keep the trial local, account-free, unsigned (V17), free of new spending
(V3), and native at installation and runtime. Use available, verified inputs
without downloads, system installs or CI dispatch in the local trial.
Keep operating-system security protections enabled. The owner retains
licensing, visibility, external naming, publication, distribution, spending,
account and customer data decisions under X. Use only repository fixtures and
disposable per-user paths. See the [D6 plan](../../../../docs/plans/d6.md)
and [decisions](../../../../docs/plans/decisions.md).

## Observed tool and cache inventory

| Area | Observation | Consequence |
|---|---|---|
| Reference OS | Ubuntu Desktop 24.04.5 LTS, x86-64, Linux `7.0.0-44-generic`, Wayland session. Desktop metapackages are installed | Matches the Ubuntu OS and architecture target. Record the actual runtime path in any installer result |
| Root build | Rust and Cargo 1.93.1, installed target `x86_64-unknown-linux-gnu` only. GCC 13.3.0. All 144 registry archives named in the root Cargo lock are present | A frozen Linux build is worth attempting. Cache presence alone leaves registry metadata and compilation unverified |
| Frontend | Node 24.22.3 and npm 11.19.1. The npm cache reports stored content for 196 of 196 applicable Linux x64 glibc integrity entries (265 entries across all platforms). No `front/node_modules`, `front/dist` or root `target/` in this worktree | The frontend lock is available for the build record. A locked offline install and Studio build remain untested |
| Linux native tooling | `mksquashfs` and `unsquashfs` 4.6.1, `file`, `readelf`, `objdump`, `sha256sum`, `ss`, `curl` and Python 3 on PATH. `libfuse2t64` 2.9.9-8.1build1 and fusermount tools installed. `/dev/fuse` absent in this session | Exercise an extraction-based launch only if supported by the identified runtime. A FUSE mount remains an open check |
| AppImage cache | Standalone `appimagetool` and `linuxdeploy` absent from PATH. The Tauri cache contains both linuxdeploy AppImages, an AppRun binary and GTK and GStreamer helper scripts. Artifact inspection identified x86-64 ELF binaries. Cache origin, version and licences are unverified | Compare these files with a trusted source record and verify licence terms before execution. If the cache cannot be verified, stop AppImage execution at the staged AppDir |
| Tauri prerequisites | GTK pkg-config 3.24.41 and WebKitGTK 4.1 pkg-config 2.52.6. No pkg-config results for `ayatana-appindicator3-0.1` or `librsvg-2.0`. Cached Tauri crate archives include 2.11.5, 2.12.7 and 2.13.1. No `cargo-tauri` on PATH or Cargo archives for `tauri-cli` or `tauri-bundler` found | Scope the Tauri trial to one pinned configuration and confirm the requirements and complete dependency closure before any build |
| Windows | No native Windows target host available for this trial. No Windows Rust target, MinGW x64 compiler or objdump, NSIS, Wine or PowerShell found. Ubuntu's local apt index lists NSIS 3.09-4ubuntu1 and x64 MinGW GCC 13.2.0-6ubuntu1+26.1 without installed or matching cached apt packages | A local NSIS build and native installation are pending. A future cross-build can check PE and installer assembly. Qualification requires the exact Windows 11 Pro 25H2 x64 environment |

Inventory commands included `uname -smr`, `/etc/os-release`,
`dpkg-query -W`, `apt-cache policy`, `pkg-config --modversion`,
`command -v`, `rustc -Vv`, `rustup target list --installed`,
`node --version`, `npm --version`, `file` and `sha256sum`.
Cargo presence was checked by matching registry archive names to each
registry entry in `Cargo.lock`. The npm check queried `cacache.get.hasContent`
by lockfile integrity after filtering OS, CPU and libc for Linux x64 glibc.

| Input | SHA-256 |
|---|---|
| `Cargo.lock` | `6b8daf67aea8c4eb16f2ebd0760a319bed4d5d6f6cbf2a158cba93041d9cf2eb` |
| `front/package-lock.json` | `3895ec2e8cf717643a11c9ec4f4f099ff5bbe85e4932e38f1d5d1a8e9690f836` |
| `rust-toolchain.toml` | `7134cca955184c22a7374bda78be176b570e6d8b69ee92dc02d5efc3044212e8` |
| Cached `AppRun-x86_64` | `f30140a43a0a59e46db21bdefdf749b9e9f2c6946e92afabbacf98b8ae73fb4f` |
| Cached `linuxdeploy-x86_64.AppImage` | `20eebde3c18ae2e44279bd624fc72482503aece216d5d77f10932235342f71c1` |
| Cached `linuxdeploy-plugin-appimage.AppImage` | `e0129b8070e0c7b37151027e46e9fa44fe97ea29e3692705a2c5cff3771d3121` |
| Cached `linuxdeploy-plugin-gtk.sh` | `cb379f9b0733e9ad9f8bd78f8c2fa038aef2478523bb7d4c8e64ff6a1ea3501a` |
| Cached `linuxdeploy-plugin-gstreamer.sh` | `c107b49d84edbffc6ab226ed1007e0626a4f7aa2c3a36b7782bef62351d49e94` |

The cached tool hashes are local fingerprints. Authenticity and permission to
use or redistribute those files require a separate source and licence record.

## Existing application boundary

The `hydroflow` CLI, `hydroflow-server`, and `hydroflow-mcp` are launch
surfaces. `hydroflow-runner` is the worker binary provided by
`hydroflow-app`. The CLI and local HTTP service derive the worker path from
their current executable. The HTTP service accepts `--root` and `--port 0`,
prints its actual URL on stdout, binds IPv4 loopback and checks Host and
Origin. A headless harness can use that contract with no `--studio-dir`.
The worker for a directly launched HTTP run can use its own process group on
Unix. Exercise shutdown with an active run and observe the actual worker
lifetime. The existing campaign shutdown hook handles hosted campaigns.

The Windows checkpoint must compile the real binaries and exercise installed
sibling resolution. Current code uses POSIX filesystem and signal APIs, and
the sibling path is constructed as `hydroflow-runner` without an explicit
extension. These are inspection leads, with the Windows build and process
lifetime still unverified. Keep platform portability fixes separate if they
exceed the packaging trial. See the [HTTP contract](../../../../docs/contracts/http.md),
[host shutdown](../../../../crates/hydroflow-app/src/campaign/hosted.rs)
and [worker path](../../../../crates/hydroflow-app/src/repository.rs).

## Trial sequence

1. **Freeze inputs and bound the run.** Wait for the coordinator's local
   execution slot after the scientific checks. Cap the technical trial at two
   days, with one long reference-machine check at a time (V5). Record the clean
   checkout revision, the locks, toolchains and native versions, the verified
   tools and fixture digest, and the intended CPU-only release profile. Put
   disposable stages, isolated homes, install paths and separate study roots
   under the project-labelled work area. Install, run and remove as a regular
   user. Stop a platform at its first unavailable prerequisite and retain the
   evidence.
2. **Build and stage the headless payload.** On Linux use
   `cargo build --frozen --release --target x86_64-unknown-linux-gnu -p hydroflow-app -p hydroflow-cli -p hydroflow-server -p hydroflow-mcp --bins`
   with a fresh `CARGO_TARGET_DIR` under the trial. Place the four executables
   together and include build information and applicable notices. Record the
   staged file inventory, modes and SHA-256 digests, and inspect ELF
   architecture, dynamic loader and dependencies. For Windows propose the
   native `x86_64-pc-windows-msvc` build and inspect the actual PE machine and
   runtime imports where tooling is available. Record toolchain and native
   runtime prerequisites per platform, including GTK/WebKitGTK and WebView2
   considerations for the eventual shell.
3. **Trial each available install route.** On Linux stage the AppDir with a
   headless `AppRun` and the real sibling binaries. Use pinned, verified tools
   to assemble an AppImage. The per-user install script places it under a
   project-owned subdirectory of `${XDG_DATA_HOME:-$HOME/.local/share}`.
   Its removal script deletes only the recorded app files and owned launcher.
   Use isolated XDG paths for the trial. On Windows the NSIS recipe uses
   `RequestExecutionLevel user`, per-user files under `%LOCALAPPDATA%` and
   uninstall registration in HKCU. Scope deletion to installed files.
   Independently verify the installer hash against the trusted build record
   before use, capture ordinary OS prompts, and validate both first install
   and removal. Seed the separate study root with a sentinel and compare the
   study files before and after uninstall. Run from an unrelated working
   directory to prove installed-path lookup. Keep staged-only evidence if
   assembly is unavailable.
4. **Exercise the service and worker controls.** Use a headless supervisor
   with a bounded readiness and shutdown timeout. Start the server from the
   staged or installed path with `--port 0`, a fresh trusted local study root
   and no Studio option. Record the first-line URL, capture the listeners of
   the launched processes and require exactly the advertised loopback TCP
   listener. Verify a normal contract request and matching browser origin.
   Assert HTTP 403 for disallowed Host and Origin using local test values.
   Assert contract rejection for invalid study paths and references outside the
   selected root using disposable fixtures, and verify that the independent
   outside-root sentinel is preserved. Launch a verified 2D study and record
   the actual worker path and archived result. For the shutdown check start
   another run and prove a worker is alive before requesting exit. Cancel any
   in-flight run through the contract and wait for its terminal state before
   stopping the server on normal exit. Exercise supervisor failure cleanup for
   processes owned by the trial. Verify that every recorded server and worker
   has exited and that the listener closes. Record controlled exit, any
   forced cleanup and the app's behavior as distinct outcomes. On Linux
   record the lot tag and process identity per the project-label ADR.
5. **Compare independent builds and preserve evidence.** Use two clean staging
   and build roots at the same revision. Pin packaging tools, inputs,
   `SOURCE_DATE_EPOCH` derived from the commit, file ordering, time zone and
   locale. Normalize supported packaging metadata and record any path remaps.
   Compare exact SHA-256 digests of every shipped binary and installer on each
   platform, and retain mismatches. Compare the installed run archive's field
   and resolved-study digests against the repository CLI on the same platform
   using separate roots. F-DIS-004 qualification for that target requires
   matching builds and the exact alpha gate. For a scoped preflight, record
   which comparisons were possible with the tools available.
6. **Prepare the review.** Retain commands, platform and prerequisite
   inventories, normalized status and preflight logs, digests and cleanup
   details in this report and linked evidence. Add the build and service
   preflight under `scripts/` and a manual-only `desktop.yml` recipe outside
   PR CI. Pin per-platform workflow images, record their actual editions and
   versions, and keep each hosted job within the five-minute cap. The local
   trial leaves workflow dispatch for the coordinator's later decision.
   Document verified install and removal steps, and outstanding checks, in a
   short independently reviewed ADR and guide. Remove the trial packages,
   installations, stores and services after preserving evidence. Use the
   scoped cleanup preview at work-item closeout.

## Local commands

Run the following from the clean worktree in the assigned reference-machine
slot. Each run label creates a fresh work directory. The scripts stage the
headless AppDir and produce the input, payload and preflight evidence on
Ubuntu 24.04 x86-64. The stage lacks the desktop metadata, branding and
notices required for distribution.

```sh
scripts/software/packaging/linux.sh first
python3 -B scripts/software/packaging/preflight.py .work/packaging/first
scripts/software/packaging/linux.sh second
diff -u .work/packaging/first/payload.sha256 .work/packaging/second/payload.sha256
```

[The manual workflow](../../../../.github/workflows/desktop.yml) prepares
the same Rust toolchain and locked dependencies, then runs the offline build
and staged preflight on the Ubuntu 24.04 hosted image. It records that
runner's actual OS and native versions. Native desktop qualification,
AppImage assembly and Windows installation require separate evidence.
The second clean build and the manual workflow remain unrun.

### Per-user installer trial preparation

The [AppImage installer and removal command](../../../../scripts/software/packaging/appimage.py)
uses an isolated XDG data directory under the selected `.work/packaging` label
and requires the SHA-256 from the trusted build record. It verifies the copied
bytes and the x86-64 Type 2 format, refuses an existing installation, and
removes the two recorded files only when their checks still pass. The study
root is separate. A real AppImage and provenance-verified tooling are still
needed. The current headless AppDir provides payload staging. Its metadata and
the packaging runtime remain to be selected before assembly. On the local
host without `/dev/fuse`, exercise extraction-based launch only if supported
by the identified runtime and record that mode explicitly.

Once a trusted trial AppImage exists, run the following in a fresh trial.
Replace the digest and artifact path with values from its build record.
Keep the study sentinels in the trial, outside `xdg-data`.

```sh
mkdir -p .work/packaging/installer/studies
python3 -B scripts/software/packaging/appimage.py installer install "$artifact" "$sha256"
# Run the installed AppImage with --root pointing into the disposable studies directory.
python3 -B scripts/software/packaging/appimage.py installer remove
```

The [NSIS recipe](../../../../scripts/software/packaging/trial.nsi) confines
the unsigned trial to the current user's `%LOCALAPPDATA%\HydroFlowPackagingTrial`
and an HKCU uninstall key. Removal enumerates the application's own filenames.
It does not recursively remove directories. Run on a disposable standard-user
Windows profile when the native payload is available. The recipe is still
uncompiled and its Windows behavior is unverified. With a trusted NSIS
installation, run this from PowerShell after setting `$stage` to the verified
absolute directory of the four x64 executables and `$installer` to a
disposable output path.

```powershell
makensis.exe "/DPAYLOAD_DIR=$stage" "/DOUTPUT_FILE=$installer" scripts/software/packaging/trial.nsi
Get-FileHash -Algorithm SHA256 $installer
```

The native Windows portability checkpoint is a locked build of all four
real binaries, starting with the following compile check after the pinned
Rust target and MSVC build tools are available. Record the actual Windows
edition, display version, OS build and machine architecture. Windows 11 Pro
25H2 x64 is the direct qualification target.

```powershell
cargo check --locked --target x86_64-pc-windows-msvc -p hydroflow-app -p hydroflow-cli -p hydroflow-server -p hydroflow-mcp --bins
```

Static inspection found these specific porting boundaries.

- Preserve handle-relative open, no-follow and regular-file checks across
  terrain publication, exported files, verification and static serving.
  The current app and server use unconditional `rustix` calls and Unix
  metadata traits, for example in
  [terrain artefacts](../../../../crates/hydroflow-app/src/terrain/artefacts.rs)
  and [server file handling](../../../../crates/hydroflow-server/src/files.rs).
  Give these operations a Windows implementation that treats reparse points
  and paths outside the trusted root explicitly, then replay the same negative
  controls. The [store publication](../../../../crates/hydroflow-store/src/staging.rs)
  code already has a Windows directory rename branch, which still needs
  native contention and failure checks.
- Resolve the installed `hydroflow-runner.exe` from the package location for
  CLI, HTTP and stdio MCP. Cover an unrelated working directory and paths
  with spaces. The existing [worker path](../../../../crates/hydroflow-app/src/repository.rs)
  has no explicit executable suffix.
- Adapt POSIX signal handling in [worker stop](../../../../crates/hydroflow-app/src/worker/stop.rs),
  [hosted campaigns](../../../../crates/hydroflow-app/src/campaign/hosted.rs)
  and the [CLI entry point](../../../../crates/hydroflow-cli/src/main.rs).
  Preserve cooperative cancellation and use native process lifetime ownership
  for forced exit. Treat real Slurm submission as a platform capability with
  an explicit refusal where it cannot run. Keep Linux controls in place.
- After compilation, inspect PE machine and imports, build and launch the
  installer, repeat archive replay and process and listener shutdown, and
  verify per-user removal with unchanged study bytes. Record required native
  runtimes separately from WebView2, which belongs to the later Tauri shell.

The inert Linux fixture checks passed for install and removal, digest and
format rejection, protection of changed or unrelated files, symlink refusal,
and preservation of study bytes. Run them with
`python3 -B scripts/software/packaging/test_appimage.py`. These checks use
only generated fixtures under `.work/packaging`.

## Outstanding qualification

AppImage assembly and installation, Windows NSIS build and native install,
installed process lifetime and reproducible installer hashes are pending.
The full clean-clone `logiciel` checks and
rehearsal belong to the technical handoff. Desktop and Studio integration,
per-user installs of the frozen alpha, four-surface parity and usage evidence
remain due under D6-3 and D6-7.
