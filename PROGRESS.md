# Camphore progress

This file says what is done, what is in progress and what comes next. It is the first thing to read on any PC and with any tool (Claude Code, Codex or your own eyes). The spec is [docs/PRD.md](docs/PRD.md).

## Now

| | |
| --- | --- |
| Current phase | 0: Foundations and feasibility |
| In progress | CAL-002: the DNG reader is written, `camphore-cli render` is next, see step 3. |
| Last finished | TEST-002: golden tests. `cargo test` compares renders of an invented burst with the files in `testdata/golden/`. |
| Waiting on the maintainer | OnePlus 13 needed to run the probe and benchmarks. A device that uses 16 KB pages needed to finish PLAY-001. |
| Last updated | 2026-12-27 |

## Next steps

In order. Steps 1 and 2 are from PRD 24.4 and need the OnePlus 13. The others are Phase 1 work that needs no phone. The maintainer asked to go on with such work on 2026-12-24, its order is a proposal. Remove a step when it is done.

1. **CAL-001, run it:** `./tools/camera-probe/run.sh docs/probe/oneplus13` on the OnePlus 13, as described in [its README](tools/camera-probe/README.md). Commit both JSON files and use them for Gates A and B, and as input for Gate C. Needs the phone.
2. **E0.4:** Vulkan compute benchmark and Halide-Vulkan comparison for align and merge. Needs the phone.
3. **CAL-002, continue:** write `camphore-cli render`, from a DNG burst to a JPEG. The reader `core/camphore-dng` is ready (`Dng::read`, `burst`). Then try it with RAW photos of the OnePlus 13, which the maintainer will take. They stay outside of the repo.

## How to update this file

Update it in the same commit as the work, so the next PC sees it after a `git pull`.

- Change the first word of the row to the new status.
- Keep **Now** and **Next steps** true. Add one line to the [Log](#log).
- When a PRD decision is made, record it under [Decisions](#decisions) and write an ADR.

| Status | Meaning |
| --- | --- |
| `todo` | Not started |
| `doing` | Being worked on. Also name it under **Now**. |
| `part` | Some of it is done, the rest is left or belongs to a later phase. Say what is left in the row. |
| `blocked` | Cannot continue. Say why in the row. |
| `done` | Meets the definition of done in PRD 20.6 |
| `deferred` | Moved to a later phase or release. Say why in the row. |

Count rows by phase and status:

```bash
awk '/^## /{p=$2" "$3} /^\| (todo|doing|part|blocked|done|deferred) \|/{n[p" "$2]++} END{for(k in n) print k, n[k]}' PROGRESS.md | sort
```

## Phases

| Phase | Goal | Ships | Status | PRD |
| --- | --- | --- | --- | --- |
| 0 | Foundations and feasibility | Nothing public | in progress | 23.2 |
| 1 | Walking skeleton | Internal alpha | not started | 23.3 |
| 2 | Core image quality | Public beta | not started | 23.4 |
| 3 | Multi-lens and zoom | Beta update | not started | 23.5 |
| 4 | Portrait and selfie | Beta update | not started | 23.6 |
| 5 | Video | Beta update | not started | 23.7 |
| 6 | Community, polish and release | v1.0 | not started | 23.8 |

## Phase 0: Foundations and feasibility

PRD 23.2. Ships: Nothing public.

| Status | ID | Priority | Requirement | Epic |
| --- | --- | --- | --- | --- |
| done | OSS-001 | P0 | Repository scaffolding: license, README, CONTRIBUTING, code of conduct, security policy, templates | E0.1 Repository |
| done | OSS-002 | P0 | ADR process and first ADRs for the stack decisions in section 6.4 | E0.1 Repository |
| done | SEC-007 | P0 | `SECURITY.md` and disclosure process | E0.1 Repository |
| done | PLAY-009 | P0 | DCO sign-off and `THIRD_PARTY_NOTICES` process | E0.1 Repository |
| part | PLAY-001 | P0 | Target API and 16 KB compliance (Phase 0 and 1). The build is done: Gradle, `cargo-ndk`, CMake, Halide and JNI. CI checks the alignment (TEST-004). Left: run the app once on a device that uses 16 KB pages. | E0.2 Toolchain spike, E1.8 |
| part | E0.2 | - | Toolchain spike: one build with Gradle, `cargo-ndk`, Halide AOT and CMake. A hello-pipeline runs on the device. Done on another arm64 device. Left: run it on the OnePlus 13. | E0.2 Toolchain spike |
| part | CAL-001 | P0 | Probe app with JSON output. The capability report, the stream-combination checks and the tests for A1 to A11 and A13 are done. Left: run it on the OnePlus 13. | E0.3 Probe |
| todo | E0.4 | - | Compute benchmark: Halide-Vulkan, hand-written Vulkan and CPU for align and merge. LiteRT on the NPU. Thermal and hint-session test. Answers A12 and A14. | E0.4 Compute benchmark |
| todo | E0.5 | - | Video spike: ten minutes of 4K30 HLG through a GPU pass-through to the encoder. Decides Gate C. | E0.5 Video spike |
| todo | CAL-005 | P0 | Reference scene library started in Phase 0 and extended each phase (Phase 0 onward) | E0.6 Desktop baseline |
| todo | E0.6 | - | Desktop baseline: capture RAW bursts, run a reference merge, demosaic and tone mapping on a desktop | E0.6 Desktop baseline |
| todo | E0.7 | - | Decisions: Gates A, B and C, Halide or Vulkan per kernel, budgets confirmed, PRD updated | E0.7 Decisions |

### Probe results (OnePlus 13)

Tests, pass criteria and fallbacks are in PRD 5.1. Raw output goes to `docs/probe/oneplus13/`.

| ID | Question | Result |
| --- | --- | --- |
| A1 | Can third-party apps open or address each physical rear lens? | not run |
| A2 | Does the logical rear camera expose the full zoom range? | not run |
| A3 | Can two physical streams run at once from one logical device? | not run |
| A4 | Is `RAW_SENSOR` offered on each camera? | not run |
| A5 | Is full-resolution (50 MP) RAW available? | not run |
| A6 | Is manual sensor control honored? | not run |
| A7 | Is per-frame RAW metadata complete? | not run |
| A8 | Are noise reduction and edge enhancement really off when requested? | not run |
| A9 | Can a continuous RAW ring buffer run alongside the preview? | not run |
| A10 | Can Ultra HDR and 10-bit still images be encoded and displayed? | not run |
| A11 | What video capabilities are available? | not run |
| A12 | Is GPU compute fast enough? | not run |
| A13 | Does zero-copy from the camera to Vulkan work? | not run |
| A14 | Do thermal and performance APIs behave? | not run |

### Gates

| Gate | Decided by | Outcome |
| --- | --- | --- |
| A: lens access | A1, A2, A3 | not decided |
| B: RAW | A4, A5, A6, A7 | not decided |
| C: video | A8, A11 | not decided |

### Exit criteria

- [ ] A1 to A14 answered and committed
- [ ] Gates A, B and C decided and recorded
- [ ] Budgets in PRD section 19 confirmed or revised
- [ ] A signed debug build with 16 KB aligned native libraries runs the hello-pipeline on the device
- [ ] ADRs merged

## Phase 1: Walking skeleton

PRD 23.3. Ships: Internal alpha.

Continues here from rows in an earlier phase: CAL-005, PLAY-001.

| Status | ID | Priority | Requirement | Epic |
| --- | --- | --- | --- | --- |
| done | TEST-001 | P0 | CI pipeline for build, lint, unit and schema checks. Also checks that every commit has a DCO sign-off (PLAY-009). The other checks of PRD 20.5 have their own rows: golden tests (TEST-002), licenses and advisories (TEST-005), fuzzing (TEST-006). | E1.1 Build and CI |
| done | TEST-002 | P0 | Golden test framework with metric tolerances: `camphore-cli golden check` and `update`, with PSNR, SSIM and CIEDE2000. It runs in `cargo test`, so in CI too. The input is an invented burst until CAL-005 brings real ones. | E1.1 Build and CI |
| todo | TEST-003 | P0 | Camera simulator that replays recorded bursts | E1.1 Build and CI, E1.7 |
| done | TEST-004 | P0 | Native library 16 KB alignment check in CI | E1.1 Build and CI |
| part | TEST-005 | P0 | Dependency license and advisory checks. Done: Rust crates, with `cargo-deny`. Left: the Gradle libraries. | E1.1 Build and CI |
| todo | CAP-001 | P0 | Build a `CapabilityReport` at startup and expose it to the core | E1.2 Camera layer |
| todo | CAP-002 | P0 | Identify the device and load its device pack, or run in generic mode | E1.2 Camera layer |
| todo | CAP-003 | P0 | Photo session builder with preview, analysis and RAW streams, validated against the report | E1.2 Camera layer |
| todo | CAP-004 | P1 | Use stream use cases and templates where supported | E1.2 Camera layer |
| todo | CAP-005 | P0 | Memory-bounded RAW ring buffer with pinned frames | E1.2 Camera layer |
| todo | CAP-006 | P0 | Persist per-frame metadata with each burst | E1.2 Camera layer |
| todo | CAP-007 | P0 | Job journal: write burst inputs to disk before processing, resume after a crash | E1.2 Camera layer |
| todo | CAP-008 | P0 | Recover from camera errors (disconnect, in-use, interruption) without losing queued jobs | E1.2 Camera layer |
| todo | CAP-019 | P1 | Orientation, multi-window and fold or tablet posture handling | E1.2 Camera layer |
| todo | PERF-001 | P0 | Budgets stored in the repository and enforced by the bench harness | E1.3 Core |
| todo | PERF-002 | P0 | Trace markers in every stage and in the capture flow | E1.3 Core |
| todo | PERF-003 | P0 | Startup optimizations (baseline profiles, lazy initialization) | E1.3 Core |
| todo | CTL-001 | P0 | Deterministic controller framework driven by recorded statistics | E1.3 Core |
| done | PIPE-001 | P0 | Stage registry, graph executor, typed stage interfaces, bypass and intermediate capture, in `core/camphore-pipeline` | E1.4 Pipeline v0 |
| part | PIPE-002 | P0 | CPU reference implementation of every stage, used for golden tests (Phase 1 to 2). Done: `preProcess`, a `merge` that takes the mean without alignment (PRD 8.6), a bilinear `demosaic`, a basic `whiteBalance`, and the global part of `tone`. An invented burst tests all of them together (TEST-002). Left: the other stages, each with its own task, and golden tests on real bursts (CAL-005). | E1.4 Pipeline v0, E2.2, E2.3 |
| part | PIPE-004 | P0 | Pre-process stage with shading, black level and defect handling. The CPU reference is done, with unit tests. Left: golden tests on two reference bursts, which need the phone (CAL-005), the time in `bench`, and the inspector (PIPE-018). Nothing fills in the data of a real shot yet. | E1.4 Pipeline v0 |
| part | PIPE-005 | P0 | Demosaic: simple in Phase 1, high quality in Phase 2 (Phase 1 to 2). The simple version is done: bilinear, as CPU reference, with unit tests. Left: the high-quality version, and golden tests on real bursts (CAL-005). | E1.4 Pipeline v0, E2.3 |
| part | PIPE-010 | P0 | Color pipeline: AWB gains, two-illuminant matrices, working space. Basic in Phase 1, full in Phase 2. (Phase 1 to 2). The basic version is done as CPU reference, with unit tests. Left: temperature and tint offsets, which need the white points of each lens in the pack format, the recovery of clipped highlights, and golden tests on real bursts (CAL-005). | E1.4 Pipeline v0, E2.3 |
| part | PIPE-016 | P0 | Encoders: JPEG (Phase 1), Ultra HDR, HEIC or AVIF 10-bit and DNG (Phase 2) (Phase 1 to 2). JPEG works, with color profile and dither. The golden tests cover the JPEG output. Left: the other formats. EXIF and XMP are PRO-010. | E1.4 Pipeline v0, E2.6 |
| todo | PIPE-019 | P1 | YUV fallback path, only if Gate B fails (Phase 1 to 2) | E1.4 Pipeline v0, E2.2 |
| part | PIPE-020 | P0 | Determinism tests: CPU golden outputs and GPU tolerance tests (Phase 1 onward). Done: golden outputs of the CPU stages, from an invented burst. Left: bursts of a real phone (CAL-005), and the GPU tests, which come with PIPE-003. | E1.4 Pipeline v0 |
| part | COL-001 | P0 | Per-lens two-illuminant color matrices from the device pack. The format and the use in the pipeline are done. Left: the app chooses the matrices of the lens that took the shot, and a pack with real ones (DEV-004). | E1.4 Pipeline v0 |
| part | COL-002 | P0 | Working and output color spaces as in 9.1. The working space, Display P3 and sRGB are done in the pipeline. Left: the choice in the settings of the app. | E1.4 Pipeline v0 |
| part | LENS-001 | P0 | Multi-lens model in the device-pack schema. Done: camera IDs, zoom ratio and color per lens. Left: the measured values of PRD 11.4 (CAL-009, CAL-010). | E1.5 Data formats |
| part | DEV-001 | P0 | JSON Schemas for pack files, versioned. Done: `device.json`, `capabilities.json`, `lenses/`, `calibration/color/` and profiles. Left: the other files of PRD 16.1, each with the task that needs it. | E1.5 Data formats |
| done | DEV-002 | P0 | Rust loader and validator, and `camphore-cli verify-pack`. Files without a format are listed as not checked. | E1.5 Data formats |
| done | DEV-003 | P0 | Matching by model strings and camera fingerprint, plus the generic pack in `devices/generic`, which has no profile yet. Rules in [ADR 0009](docs/adr/0009-matching-a-phone-to-its-pack.md). The app uses it with CAP-002. | E1.5 Data formats |
| todo | DEV-004 | P0 | OnePlus 13 pack: draft in Phase 1 (probe data), calibrated in Phase 3, verified in Phase 6 (Phase 1, 3, 6) | E1.5 Data formats, E3.7, E6.3 |
| done | TUNE-001 | P0 | Profile data model and JSON Schemas generated from Rust types. | E1.5 Data formats |
| part | TUNE-002 | P0 | Per-stage parameter schemas with ranges, defaults, units and descriptions (Phase 1 to 2). Done: `preProcess`, `tone`, and the names of all stages. Left: the other stages, each with the task that builds it. Their `params` are listed as not checked. | E1.5 Data formats, E2.8 |
| done | TUNE-003 | P0 | Layered resolution as in 17.1. The caller gives the layers. `Mode::stage_defaults` is the lowest one. The app does not use it yet. | E1.5 Data formats |
| todo | UI-001 | P0 | Camera screen layout, gestures and aspect ratios | E1.6 UI shell |
| todo | UI-002 | P0 | Design tokens module and theming | E1.6 UI shell |
| todo | UI-003 | P0 | Motion system with shared specs | E1.6 UI shell |
| todo | UI-004 | P0 | GPU viewfinder with overlays drawn on its surface | E1.6 UI shell |
| todo | UI-005 | P0 | Shutter, thumbnail and processing ring | E1.6 UI shell |
| todo | UI-006 | P0 | Onboarding, permission flow and device status notice | E1.6 UI shell |
| todo | UI-007 | P0 | Basic settings | E1.6 UI shell |
| todo | UI-018 | P0 | Macrobenchmark jank tests in CI (Phase 1 onward) | E1.6 UI shell |
| doing | CAL-002 | P0 | `camphore-cli render` from DNG bursts, matching on-device output within tolerance. Done: the reader `core/camphore-dng` for files that are not compressed. Left: the command itself, broken pixels, orientation and exposure compensation of the files, and the comparison with the output of the phone. | E1.7 Tooling |
| done | CAL-003 | P0 | `camphore-cli verify-pack` and profile validation. Parameters without a schema are listed as not checked (TUNE-002), and `.camprofile` archives come with TUNE-004. | E1.7 Tooling |
| todo | CAL-004 | P0 | Bench harness with stage timings and thermal logging | E1.7 Tooling |
| todo | PRO-010 | P0 | EXIF and XMP metadata with profile and device-pack IDs, and a privacy setting | E1.8 Security, Play and metadata |
| done | SEC-001 | P0 | No `INTERNET` permission in v1.0, enforced by a CI check on the merged manifest | E1.8 Security, Play and metadata |
| todo | SEC-002 | P0 | Minimal permissions, requested at first use | E1.8 Security, Play and metadata |
| done | SEC-005 | P0 | Lockfiles, dependency verification, `cargo-deny` and SBOM in CI. The SBOM comes from the two lockfiles, so it does not name the Halide runtime, the Rust standard library and libunwind. They are in `THIRD_PARTY_NOTICES`. | E1.8 Security, Play and metadata |
| todo | PLAY-003 | P0 | Foreground service type decision and declaration | E1.8 Security, Play and metadata |
| todo | OSS-003 | P0 | CODEOWNERS and review rules | E1.8 Security, Play and metadata |
| todo | OSS-004 | P0 | Initial documentation set (architecture, building, testing) | E1.8 Security, Play and metadata |

### Exit criteria

- [ ] A shutter press saves an image from a frame at or before the press, with full metadata
- [ ] A killed app resumes unfinished jobs
- [ ] `camphore-cli render` on a recorded burst matches the on-device output within tolerance
- [ ] The OnePlus 13 draft pack loads and validates
- [ ] The UI holds the display refresh rate in the jank test
- [ ] The manifest has no network permission
- [ ] The 16 KB check passes
- [ ] An internal alpha is installed on the reference device

## Phase 2: Core image quality

PRD 23.4. Ships: Public beta.

Continues here from rows in an earlier phase: PIPE-002, PIPE-005, PIPE-010, PIPE-016, PIPE-019, PIPE-020, UI-018, TUNE-002, CAL-005.

| Status | ID | Priority | Requirement | Epic |
| --- | --- | --- | --- | --- |
| todo | CAP-009 | P0 | Pre-roll reference-frame selection (sharpest frame near the press) | E2.1 Capture planning |
| todo | CAP-010 | P0 | Burst planner with the scene classes in 7.4 | E2.1 Capture planning, E2.5 |
| todo | CAP-011 | P0 | Exposure bracketing for HDR | E2.1 Capture planning |
| todo | CAP-012 | P0 | Gyroscope and OIS recording aligned to frame timestamps | E2.1 Capture planning |
| todo | CAP-013 | P0 | Take the next shot while earlier jobs are still processing | E2.1 Capture planning |
| todo | CAP-014 | P1 | Tripod detection and a long-exposure plan | E2.1 Capture planning, E2.5 |
| todo | CAP-015 | P1 | Flash and torch support with pre-flash metering | E2.1 Capture planning |
| todo | PIPE-003 | P0 | GPU implementations of the hot-path stages (align, merge, demosaic, denoise, tone, LUT, detail) | E2.2 Merge |
| todo | PIPE-006 | P0 | Tile-based alignment with gyro prior | E2.2 Merge |
| todo | PIPE-007 | P0 | Robust merge with ghost rejection | E2.2 Merge |
| todo | PIPE-008 | P0 | Multi-exposure HDR merge | E2.2 Merge |
| todo | PIPE-022 | P0 | Bounded-memory tiling | E2.2 Merge |
| todo | PIPE-009 | P0 | Noise-aware luma and chroma denoise | E2.3 Render |
| part | PIPE-011 | P0 | Local tone mapping and global curve. Exposure bias, shadow lift and highlight roll-off are done as CPU reference, because Phase 1 needs them (PRD 8.6). Left: the exposure of the scene, local tone mapping, local contrast, the S-curve, and golden tests on real bursts (CAL-005). | E2.3 Render |
| todo | PIPE-012 | P0 | Look stage with 3D LUT and per-hue controls | E2.3 Render |
| todo | PIPE-013 | P0 | MTF-aware detail stage with bounded overshoot | E2.3 Render |
| todo | PIPE-017 | P0 | Instant preview render | E2.3 Render |
| todo | COL-003 | P0 | Look stage: 3D LUT, shaper, intensity | E2.3 Render |
| todo | COL-004 | P1 | At least eight built-in original looks, including two monochrome | E2.3 Render |
| todo | COL-005 | P0 | Skin-tone protection bounded by mask | E2.3 Render |
| todo | COL-006 | P1 | Per-hue hue, saturation and lightness controls | E2.3 Render |
| todo | COL-007 | P1 | Import `.cube` LUTs with validation | E2.3 Render |
| todo | COL-008 | P0 | Viewfinder look preview using the same LUT shader | E2.3 Render |
| todo | COL-009 | P0 | Ultra HDR gain-map generation tuned for the device display | E2.3 Render |
| todo | COL-012 | P1 | Skin-tone chart test suite in CI | E2.3 Render |
| todo | CTL-002 | P0 | AE controller with manual-sensor backend, and HAL-assisted backend as fallback | E2.4 Control loops |
| todo | CTL-003 | P0 | Smooth exposure transitions (log domain, deadband, slew limit, asymmetric speeds) | E2.4 Control loops |
| todo | CTL-004 | P0 | Flicker-safe exposure quantization | E2.4 Control loops |
| todo | CTL-005 | P0 | Motion-aware exposure program | E2.4 Control loops, E2.5 |
| todo | CTL-006 | P0 | AWB controller with illuminant prior and camera-independent chromaticity output | E2.4 Control loops |
| todo | CTL-007 | P0 | AWB temporal smoothing, scene-change handling and shutter lock | E2.4 Control loops |
| todo | CTL-008 | P0 | AF regions, tap to focus, lock, face and subject priority | E2.4 Control loops |
| todo | CTL-009 | P0 | Scene analyzer with hysteresis | E2.4 Control loops |
| todo | CTL-010 | P0 | Manual controls mapped to device ranges, with calibrated focus marks | E2.4 Control loops |
| todo | CTL-012 | P1 | Viewfinder exposure simulation | E2.4 Control loops |
| todo | CTL-013 | P1 | Replay tool: record statistics and gyro, run controllers offline | E2.4 Control loops |
| todo | PRO-004 | P0 | Single-frame RAW DNG with full metadata | E2.6 Outputs |
| todo | PRO-005 | P0 | Merged Bayer DNG with corrected noise profile | E2.6 Outputs |
| todo | PRO-007 | P0 | DNG validation in CI with `dng_validate` and LibRaw | E2.6 Outputs |
| todo | PRO-008 | P0 | Processed plus DNG pair and naming pattern setting | E2.6 Outputs |
| todo | PRO-009 | P0 | Formats: JPEG, Ultra HDR, HEIC | E2.6 Outputs |
| todo | PRO-001 | P0 | Manual controls mapped to device ranges, with auto-assist modes | E2.7 Pro and viewer |
| todo | PRO-002 | P0 | Histogram, peaking, magnifier, level and grid | E2.7 Pro and viewer |
| todo | PRO-003 | P1 | Zebras and clipping warnings | E2.7 Pro and viewer |
| todo | PRO-013 | P1 | Pro presets | E2.7 Pro and viewer |
| todo | PRO-014 | P1 | Bypass processing mode | E2.7 Pro and viewer |
| todo | PRO-015 | P1 | Negatives store with retention settings | E2.7 Pro and viewer |
| todo | PRO-016 | P1 | Re-develop with versions | E2.7 Pro and viewer |
| todo | PRO-017 | P0 | Minimal viewer | E2.7 Pro and viewer |
| todo | UI-008 | P0 | Tap to focus, EV handle, lock | E2.7 Pro and viewer |
| todo | UI-009 | P0 | Pro mode control strip and aids | E2.7 Pro and viewer |
| todo | UI-010 | P0 | Viewer and re-develop screens | E2.7 Pro and viewer |
| todo | UI-012 | P0 | Capture intents and secure camera | E2.7 Pro and viewer |
| todo | UI-013 | P1 | Haptics | E2.7 Pro and viewer |
| todo | UI-014 | P0 | Accessibility requirements in 15.9 | E2.7 Pro and viewer |
| todo | PIPE-018 | P1 | Inspector hooks: stage outputs, timings and histograms | E2.8 Tuning system |
| todo | PIPE-021 | P1 | Re-develop: render again from stored merged RAW with another profile | E2.8 Tuning system |
| todo | PIPE-023 | P1 | Model stage interface with CPU fallback for ML stages | E2.8 Tuning system |
| todo | UI-011 | P0 | Inspector and tuning editor | E2.8 Tuning system |
| todo | DEV-005 | P1 | Pack inheritance with `extends` | E2.8 Tuning system |
| todo | DEV-006 | P0 | Quirk vocabulary and engine | E2.8 Tuning system |
| todo | DEV-007 | P0 | Schema migrations | E2.8 Tuning system |
| todo | DEV-008 | P1 | Pack status levels in the UI | E2.8 Tuning system |
| todo | DEV-009 | P0 | CI validation for submitted packs | E2.8 Tuning system |
| todo | TUNE-004 | P0 | `.camprofile` import and export with archive safety | E2.8 Tuning system |
| todo | TUNE-005 | P0 | Schema-driven tuning editor | E2.8 Tuning system |
| todo | TUNE-006 | P0 | Validation, clamping, size limits and hash checks | E2.8 Tuning system |
| todo | TUNE-007 | P0 | Profile library UI and per-mode defaults | E2.8 Tuning system |
| todo | TUNE-008 | P1 | Diff view and `camphore-cli profile diff` | E2.8 Tuning system |
| todo | TUNE-009 | P0 | Share intent and file type registration | E2.8 Tuning system |
| todo | TUNE-010 | P1 | Built-in profiles | E2.8 Tuning system |
| todo | TUNE-011 | P1 | Preview generation on export | E2.8 Tuning system |
| todo | TUNE-012 | P1 | Provenance display on import | E2.8 Tuning system |
| todo | TUNE-013 | P0 | Schema version migration | E2.8 Tuning system |
| todo | COL-010 | P1 | `tools/look-fit` for fitting looks to reference captures | E2.9 Calibration |
| todo | CAL-006 | P0 | Calibration wizard: color and noise steps | E2.9 Calibration |
| todo | CAL-007 | P0 | Analyzer for color and noise | E2.9 Calibration |
| todo | CAL-008 | P1 | Replay tool for controllers | E2.9 Calibration |
| todo | PERF-004 | P0 | Tiled processing with a memory bound (see PIPE-022) | E2.10 Performance |
| todo | PERF-005 | P0 | Thermal policy as in 19.3 | E2.10 Performance |
| todo | PERF-006 | P0 | Adaptive quality ladder | E2.10 Performance |
| todo | PERF-007 | P0 | Low-memory handling and trimming | E2.10 Performance |
| todo | PERF-008 | P1 | Performance hint sessions for worker threads | E2.10 Performance |
| todo | PERF-009 | P1 | Power test against the stock camera | E2.10 Performance |
| todo | PERF-010 | P1 | Nightly device benchmarks with regression alerts above 10% | E2.10 Performance |
| todo | TEST-006 | P1 | Fuzzing of parsers | E2.11 Quality program |
| todo | TEST-007 | P0 | Image-quality lab protocol and chart metric tooling | E2.11 Quality program |
| todo | TEST-008 | P0 | Text and OCR test set | E2.11 Quality program |
| todo | TEST-009 | P0 | Ghosting test set | E2.11 Quality program |
| todo | TEST-010 | P1 | Blind comparison tool and protocol | E2.11 Quality program |
| todo | TEST-011 | P1 | Nightly device benchmark runner | E2.11 Quality program |
| todo | SEC-003 | P0 | Hardened and fuzzed parsers, with archive safety | E2.12 Beta readiness |
| todo | SEC-004 | P0 | Intent validation and secure-camera storage rules | E2.12 Beta readiness |
| todo | SEC-006 | P1 | Sanitizer builds in CI and on the benchmark device | E2.12 Beta readiness |
| todo | PLAY-002 | P0 | Privacy policy and Data safety form | E2.12 Beta readiness |
| todo | PLAY-004 | P0 | Policy review of listing, names and screenshots | E2.12 Beta readiness |
| todo | PLAY-005 | P0 | Closed testing track | E2.12 Beta readiness |
| todo | PLAY-006 | P1 | `play` and `foss` flavors | E2.12 Beta readiness |
| todo | OSS-005 | P0 | Pull request templates with checklists per contribution type | E2.12 Beta readiness |
| todo | OSS-006 | P0 | Issue templates including device support request and bug report with diagnostics | E2.12 Beta readiness |
| todo | OSS-007 | P0 | Release channels, versioning and changelog | E2.12 Beta readiness |
| todo | OSS-008 | P1 | Community channel and triage process | E2.12 Beta readiness |

### Exit criteria

- [ ] Blind comparison, at least 30 scenes and 10 reviewers: Camphore preferred for natural detail in at least 60% of comparisons against the stock camera
- [ ] Text and ghosting sets meet the targets in PRD 20.2
- [ ] The exposure-transition protocol in PRD section 10 passes
- [ ] Merged DNG files validate and open in common editors
- [ ] Budgets in PRD section 19 are met, or each deviation is documented
- [ ] The beta is live on the Play closed testing track

## Phase 3: Multi-lens and zoom

PRD 23.5. Ships: Beta update.

Continues here from rows in an earlier phase: PIPE-020, UI-018, DEV-004, CAL-005.

| Status | ID | Priority | Requirement | Epic |
| --- | --- | --- | --- | --- |
| todo | LENS-002 | P0 | Backend L (logical camera) with active-lens tracking and per-lens compensation | E3.1 Lens backends |
| todo | LENS-003 | P0 (conditional) | Backend P (physical streams) with pre-warm and handoff scheduler, only if Gate A-full | E3.1 Lens backends |
| todo | LENS-004 | P0 | Backend M (main only) with crop and super-resolution zoom | E3.1 Lens backends |
| todo | CTL-011 | P0 | Exposure, white balance and focus continuity across lens switches | E3.2 Cross-lens matching |
| todo | LENS-005 | P0 | Shared AE and AWB across lenses using photometric ratios and chromaticity decisions | E3.2 Cross-lens matching |
| todo | LENS-006 | P0 (conditional on P) | Geometric alignment warp from calibration | E3.2 Cross-lens matching |
| todo | LENS-007 | P0 (conditional on P) | Blend over a few frames at the handoff | E3.2 Cross-lens matching |
| todo | LENS-008 | P0 | Quality-aware lens selection with hysteresis | E3.2 Cross-lens matching |
| todo | LENS-009 | P0 | Focus distance handoff | E3.2 Cross-lens matching |
| todo | PIPE-015 | P0 | Super-resolution merge | E3.3 Super-resolution zoom |
| todo | LENS-011 | P0 | Super-resolution zoom integration | E3.3 Super-resolution zoom |
| todo | PIPE-014 | P1 | Lens correction stage | E3.4 Lens correction and per-lens tuning |
| todo | LENS-012 | P1 | Per-lens denoise and detail parameters | E3.4 Lens correction and per-lens tuning |
| todo | CAP-016 | P1 | Full-resolution RAW path with reconfiguration | E3.5 High resolution |
| todo | PRO-006 | P1 | LinearRaw DNG | E3.5 High resolution |
| todo | PRO-011 | P1 | Resolution option: 12 MP and 50 MP | E3.5 High resolution |
| todo | PRO-012 | P1 | Bracketing, timer and intervalometer | E3.5 High resolution |
| todo | LENS-010 | P0 | Zoom UI: pinch, chips, dial, easing, haptics | E3.6 Zoom UI |
| todo | UI-015 | P0 | Zoom chips, dial and animated zoom | E3.6 Zoom UI |
| todo | CAL-009 | P0 | Wizard steps and analyzers for geometry, blur, photometry and timing | E3.7 Calibration |
| todo | CAL-010 | P1 | Wizard steps and analyzers for shading, defects, focus map and flicker | E3.7 Calibration |
| todo | CAL-011 | P0 | Consistency rig scripts and report | E3.7 Calibration |
| todo | COL-011 | P0 | Cross-lens and cross-scene color consistency check tool | E3.8 Consistency |
| todo | LENS-013 | P0 | Cross-lens consistency rig, scripts and report | E3.8 Consistency |

### Exit criteria

- [ ] The consistency report meets the targets in PRD 11.3 for the backend chosen by Gate A
- [ ] A zoom sweep from the widest to the longest lens shows no visible jump
- [ ] Each unmet target is listed with its reason

## Phase 4: Portrait and selfie

PRD 23.6. Ships: Beta update.

Continues here from rows in an earlier phase: PIPE-020, UI-018, CAL-005.

| Status | ID | Priority | Requirement | Epic |
| --- | --- | --- | --- | --- |
| todo | PORT-001 | P0 | Subject segmentation | E4.1 Models |
| todo | PORT-002 | P0 | Hair-detail matting with guided full-resolution refinement and foreground color estimation | E4.1 Models |
| todo | PORT-003 | P0 | Depth estimation anchored to subject distance | E4.1 Models |
| todo | TEST-012 | P0 | ML hallucination checks | E4.1 Models |
| todo | PORT-004 | P0 | Bokeh renderer: gather blur, highlight handling, occlusion-aware | E4.2 Bokeh |
| todo | PORT-005 | P0 | Aperture and focus-point adjustment at capture and after capture | E4.2 Bokeh |
| todo | PORT-006 | P1 | Depth and matte sidecar, and re-render from it | E4.3 Portrait data |
| todo | PORT-007 | P0 | Low-confidence fallback behavior | E4.3 Portrait data |
| todo | PORT-008 | P0 | Portrait lens preference and distance guidance | E4.3 Portrait data |
| todo | CAP-017 | P0 | Front camera session | E4.4 Selfie |
| todo | SELF-001 | P0 | Front camera pipeline with HDR bursts | E4.4 Selfie |
| todo | SELF-002 | P0 | Face-aware tone mapping with skin protection | E4.4 Selfie |
| todo | SELF-003 | P0 | Screen flash | E4.4 Selfie |
| todo | SELF-004 | P0 | Night selfie | E4.4 Selfie |
| todo | SELF-005 | P1 | Mirror options and group-selfie crop | E4.4 Selfie |
| todo | SELF-006 | P1 | Face edge-stretch correction | E4.4 Selfie |
| todo | SELF-007 | P1 | Portrait mode on the front camera | E4.4 Selfie |
| todo | UI-016 | P0 | Portrait and selfie UI (aperture slider, focus point) | E4.5 UI |

### Exit criteria

- [ ] The hair-edge review and failure-rate targets in PRD 12.3 are met
- [ ] Model cards and licenses are complete
- [ ] The hallucination checks pass
- [ ] Portrait render times meet the budget

## Phase 5: Video

PRD 23.7. Ships: Beta update.

Continues here from rows in an earlier phase: PIPE-020, UI-018, CAL-005.

| Status | ID | Priority | Requirement | Epic |
| --- | --- | --- | --- | --- |
| todo | VID-001 | P0 | Video session: 1080p and 4K at 24, 30 and 60 fps, SDR | E5.1 Capture and encode |
| todo | VID-002 | P0 (conditional) | 10-bit HLG recording with HEVC, if A11 passes | E5.1 Capture and encode |
| todo | VID-003 | P0 | GPU processing path from camera to encoder with correct color tagging | E5.1 Capture and encode |
| todo | VID-015 | P0 | Bitrate and format settings | E5.1 Capture and encode |
| todo | VID-004 | P0 | Video AE and AWB profiles with slow smoothing and flicker safety | E5.2 Look and denoise |
| todo | VID-005 | P0 | Temporal denoise | E5.2 Look and denoise |
| todo | VID-006 | P0 | Looks in video | E5.2 Look and denoise |
| todo | VID-009 | P0 | Night video profile | E5.2 Look and denoise |
| todo | VID-007 | P0 | OIS on and HAL stabilization modes | E5.3 Stabilization |
| todo | VID-008 | P1 | Camphore EIS with gyro, OIS data and rolling-shutter correction | E5.3 Stabilization |
| todo | VID-010 | P1 | Lens switching during recording | E5.4 Audio and modes |
| todo | VID-011 | P0 | Audio recording with microphone selection | E5.4 Audio and modes |
| todo | VID-012 | P1 | Timelapse and slow motion | E5.4 Audio and modes |
| todo | VID-013 | P0 | Video benchmarks: stability, noise, color, dropped frames | E5.5 Robustness |
| todo | VID-014 | P0 | Thermal-aware processing: reduce processing cost before dropping frames | E5.5 Robustness |
| todo | PERF-011 | P0 | Sustained recording thermal tests | E5.5 Robustness |
| todo | TEST-013 | P0 | Video benchmarks | E5.5 Robustness |
| todo | UI-017 | P0 | Video UI and recording state | E5.6 UI |

### Exit criteria

- [ ] The acceptance test in PRD 14.7 passes
- [ ] The stabilization default is chosen by measurement
- [ ] Night video noise is measured against the HAL default and reported

## Phase 6: Community, polish and release

PRD 23.8. Ships: v1.0.

Continues here from rows in an earlier phase: PIPE-020, UI-018, DEV-004, CAL-005.

| Status | ID | Priority | Requirement | Epic |
| --- | --- | --- | --- | --- |
| todo | DEV-010 | P1 | Local pack import, flagged unverified | E6.1 Contributor experience |
| todo | DEV-011 | P0 | Contributor guide and extension-point documentation | E6.1 Contributor experience |
| todo | TUNE-014 | P1 | Community profile folder, CI check and contribution template | E6.1 Contributor experience |
| todo | CAL-012 | P0 | Calibration guide with equipment list and photos | E6.1 Contributor experience |
| todo | OSS-009 | P0 | Complete documentation set from 22.5 | E6.1 Contributor experience |
| todo | OSS-010 | P1 | Localization pipeline and Hindi translation | E6.1 Contributor experience |
| todo | OSS-011 | P1 | Curated good-first-issue backlog | E6.1 Contributor experience |
| todo | CAP-018 | P2 | Astro and very long exposure mode | E6.2 Stretch features |
| todo | CTL-014 | P2 | Spatially varying white balance for mixed light | E6.2 Stretch features |
| todo | LENS-014 | P2 | Depth-aware warp for near subjects | E6.2 Stretch features |
| todo | PORT-009 | P2 | Stereo disparity cue when physical streams are available | E6.2 Stretch features |
| todo | PORT-010 | P2 | Depth-aware file export | E6.2 Stretch features |
| todo | PRO-018 | P2 | Motion photo (a short clip around the shutter) | E6.2 Stretch features |
| todo | PRO-019 | P2 | Waveform and false color | E6.2 Stretch features |
| todo | PRO-020 | P2 | AVIF output | E6.2 Stretch features |
| todo | VID-016 | P2 | Hyperlapse | E6.2 Stretch features |
| todo | VID-017 | P2 | Video bokeh | E6.2 Stretch features |
| todo | VID-018 | P2 | Focus pulling | E6.2 Stretch features |
| todo | UI-019 | P1 | Left-handed, tablet and foldable layouts | E6.2 Stretch features |
| todo | UI-020 | P1 | App shortcuts and Quick Settings tile | E6.2 Stretch features |
| todo | TUNE-015 | P2 | QR export for small profiles | E6.2 Stretch features |
| todo | CAL-013 | P2 | Optional per-unit quick calibration (white point) | E6.2 Stretch features |
| todo | EXT-001 | P2 | Document mode with perspective crop, text-optimized rendering (high resolution, lighter denoise, edge-aware straightening, contrast control) and export to image | E6.2 Stretch features |
| todo | TEST-014 | P0 | Release checklist and pre-launch review | E6.4 Release engineering |
| todo | TEST-015 | P1 | Reproducible build metadata | E6.4 Release engineering |
| todo | SEC-008 | P0 | Signed releases | E6.4 Release engineering |
| todo | PLAY-007 | P1 | F-Droid metadata | E6.4 Release engineering |
| todo | PLAY-008 | P1 | Developer verification readiness for sideloaded builds | E6.4 Release engineering |

### Exit criteria

- [ ] All P0 and P1 requirements of every phase are done, or deferred with a written reason and a target release
- [ ] The second device is working
- [ ] The release checklist passes
- [ ] v1.0 is tagged and published

## Decisions

From PRD 25.1. The default applies if nothing is recorded by the date shown.

| ID | Question | Default | Decide by | Outcome |
| --- | --- | --- | --- | --- |
| OQ-1 | Rust or C++ for the core (decided: Rust) | Rust | Decided December 21, 2026 | Decided 2026-12-21: Rust. See [ADR 0001](docs/adr/0001-rust-core.md). |
| OQ-2 | Code license (decided: Apache-2.0) | Apache-2.0 | Decided December 22, 2026 | Decided 2026-12-22: Apache-2.0. See [ADR 0006](docs/adr/0006-apache-2-license.md). |
| OQ-3 | Package ID `com.vipuljha.camphore` or a neutral namespace such as `app.camphore` | `com.vipuljha.camphore` | Before the first Play upload. It cannot be changed afterwards. | Open |
| OQ-4 | Trademark and name availability check for Camphore (Play Store, GitHub, domain, trademark databases) | Not yet checked | Before the Play listing | Open |
| OQ-5 | Halide or hand-written Vulkan, per kernel | Halide | Phase 0 benchmark | Open |
| OQ-6 | Gate A, B and C outcomes | Pending probe | End of Phase 0 | Open |
| OQ-7 | UI style: custom minimal, or an existing design language for the chrome | Custom minimal, built on tokens so another language can be applied later | Phase 1 | Open |
| OQ-8 | Foreground service type for background rendering | Media processing type | Phase 1 | Open |
| OQ-9 | Matting and depth models to adopt (quality, speed and license) | Chosen after evaluation | Phase 4 | Open |
| OQ-10 | Reference phones available for color and detail matching (an iPhone, a Pixel) | iPhone assumed, Pixel not | Phase 2 | Open |
| OQ-11 | 12 MP or 50 MP as the default output on the main lens | 12 MP | Phase 3 | Open |
| OQ-12 | Release cadence for beta and stable | Set when the beta begins | Phase 2 | Open |
| OQ-13 | Hosted catalog for community profiles and device packs | After v1.0 | After v1.0 | Open |
| OQ-14 | Tablet and foldable support level | Basic layouts only | Phase 6 | Open |

## PRD points to settle

Found while building this tracker. Each needs a small PRD edit or a decision.

| Point | How this tracker treats it |
| --- | --- |
| `allowBackup="false"` stops cloud backup. On some phones Android still copies app data to a new phone when the owner moves to it. | Allowed for now. Decide in SEC-002 whether to exclude it in `data_extraction_rules.xml`. |
| The Claude Doc has suggestions nobody has accepted | Out of scope. Listed in [docs/PRD-pending-suggestions.md](docs/PRD-pending-suggestions.md). |
| PRD 8.2 lists format, quality and color space as parameters of the stage `output`, so they belong in a profile. PRD 9.1 puts the color space in the settings. | `encode_jpeg` takes them from its caller. No profile key yet. Decide with the settings screen (UI-007) or the first render from a profile (CAL-002). |
| The PRD puts the stage order (8.1), the maximum HDR boost (9.5), the ISO limit (10.2) and LUT files (17.2) in a profile, but 17.2 has no keys for them | Not in the format yet. Each can be added as an optional key by the task that needs it. See [ADR 0007](docs/adr/0007-profile-format-rules.md). |

## Log

One line per session, newest first. Git history has the details.

| Date | What happened |
| --- | --- |
| 2026-12-27 | CAL-002, part 1: new crate `core/camphore-dng`. It reads DNG files as the DNG writer of Android makes them, with levels, exposure, white balance, color matrices and lens shading, and turns a burst into the input of the pipeline. Pixels, levels and white balance are the same as in LibRaw for one file each of a OnePlus 6 and a Mi 9 Lite. Compressed files, like those of the Pixel 7 Pro, are refused. The color temperature and the lens shading are only tested with made-up files. No file of a OnePlus 13 is tested yet, and nothing uses the crate yet. No new third-party crate, because the RAW readers found are LGPL or AGPL. |
| 2026-12-26 | TEST-002, and PIPE-020 in part: `camphore-cli golden check` renders an invented burst through all five CPU stages and the JPEG output, and compares the result with two files in `testdata/golden/`. These first files are the output of today, checked by eye, not a proof that the colors of a real camera are right. The limits come from measurements: another rounding of the last digits passes, 0.0001 EV more exposure does not. No new crate. |
| 2026-12-26 | PIPE-016, COL-002: the color profile of the JPEG output is right now. The tag `chad` holds the matrix from D65 to D50. The other tags were compared with ICC.1:2022, which showed a second error: tags did not start at a multiple of 4 bytes, because `moxcms` does not pad them. Two new tests cover both. LittleCMS gives the same colors as before the change, because it does not use `chad` for them. Not tested: such a file on a phone. This was the first work on the Windows PC of the maintainer. The setup, all three APKs and `check.sh` work there. With Smart App Control of Windows 11 on, the setup fails, because it blocks programs that the PC has compiled itself. |
| 2026-12-26 | Two scripts for Linux, macOS and Windows (Git Bash): `./scripts/setup.sh` lists the tools that are missing, asks once and installs them, and `./scripts/build.sh` builds the debug, release and probe APKs. The build guide in the README starts with them. Both, and `check.sh`, passed on Ubuntu 22.04 and 24.04, Debian 13, macOS 26 and Windows machines of GitHub that did not have the tools. Not tested: a phone, Android Studio, and a Mac with an Intel processor. The Rust tests now ran on macOS too. |
| 2026-12-26 | The NDK is now r30, 30.0.16248370, the newest stable one. Every PC must install it: `android sdk install ndk/30.0.16248370`. All checks and builds that need no phone pass with it. |
| 2026-12-26 | The project builds on Windows, for the maintainer's second PC, and on macOS. `.gitattributes` keeps the line endings, the build finds Halide in the packages for both systems, the setup script works without `python3`, the kernels set Halide's error handler in a way that Windows can link, and the lint script runs with the bash and `sha256sum` of macOS. The README has a build guide for each system. Tested once on Windows and macOS machines of GitHub, without a phone. The Rust tests did not run on macOS, because GitHub had no free machine. CI still runs on Linux only. |
| 2026-12-26 | PIPE-016, COL-002, not finished: `encode_jpeg` writes the image of the pipeline as JPEG in Display P3 or sRGB. The tag `chad` of the color profile is still wrong, and programs that read it can show wrong colors. LittleCMS turned the Display P3 file into nearly the same colors as the sRGB file. No phone has shown such a file yet. New crates: `image` with only its JPEG part, and `moxcms` for the color profiles. |
| 2026-12-24 | PIPE-011, global part: the stage `tone` uses the three parameters that profiles already had. The PRD names no strength for them, so the constants in [ADR 0010](docs/adr/0010-pipeline-stages.md) are a choice of this project, not yet judged on a real photo. |
| 2026-12-24 | PIPE-010, COL-001, COL-002: the stage `whiteBalance` in its basic version. It applies the gains, mixes the two color matrices of the lens by color temperature, and gives linear Rec.2020. Clipped highlights come out white. Tested with invented numbers only, not with the colors of a real sensor. |
| 2026-12-24 | PIPE-005, PIPE-002: the stages `merge` and `demosaic` in their simple versions. A burst now runs from the numbers of the sensor to one linear RGB image. The merge takes the mean of the frames with the exposure of the first one and does not align them, so a handheld burst blurs. Tested with small invented images only. |
| 2026-12-24 | PIPE-004: the stage `preProcess` corrects black level, defects, lens shading and exposure. Stages can now read the data of the shot. The new parameter `defectThreshold` searches for defects that nobody has listed. Its default of 1 searches for none, which is a choice of this project, the PRD names no value. Tested with small invented images only. |
| 2026-12-24 | PIPE-001, TUNE-002: the maintainer accepted [ADR 0010](docs/adr/0010-pipeline-stages.md) as it is. |
| 2026-12-24 | PIPE-001: new crate `core/camphore-pipeline`. It checks that stages fit together, runs them with the settings of a camera mode, and gives their times and outputs. No real stage yet. The design is in [ADR 0010](docs/adr/0010-pipeline-stages.md), still proposed. |
| 2026-12-24 | TUNE-002, first part: a profile accepts only the stages of PRD 8.2. The parameters of `tone` have a schema in `schemas/stages/`, and values outside their range are clamped. Proposed [ADR 0010](docs/adr/0010-pipeline-stages.md). |
| 2026-12-24 | DEV-003: [ADR 0009](docs/adr/0009-matching-a-phone-to-its-pack.md) accepted, with the details of the camera fingerprint added. `Phone` and `Packs` in `core/camphore-devicepack` find the pack of a phone from its capability report. A Rust test checks all packs in `devices/`. Tried only with an invented phone. |
| 2026-12-24 | SEC-005: the maintainer synced the project in Android Studio with the checksums on and reported no problem. |
| 2026-12-24 | DEV-003: proposed [ADR 0009](docs/adr/0009-matching-a-phone-to-its-pack.md). No code yet. |
| 2026-12-24 | TUNE-003: `Mode::resolve` in `core/camphore-profile` merges the settings of one camera mode from all layers of PRD 17.1. |
| 2026-12-24 | CAL-003: `camphore-cli profile validate` checks a `profile.json`. Output and exit codes are the same as for `verify-pack`. |
| 2026-12-24 | SEC-005, part 3: `app/gradle.lockfile` lists the libraries that ship in the app. A CI job makes an SBOM (CycloneDX) from it and from `Cargo.lock` with `syft`, and keeps it as the artifact `sbom` of the run. The SBOM also names crates that only tools and tests use. |
| 2026-12-24 | SEC-005, part 2: `gradle/verification-metadata.xml` holds the checksum of every Gradle library and plugin, and a file with another checksum stops the build. After a version change, run `scripts/update-dependency-checksums.sh`. Tried from an empty Gradle cache on Linux, and with the device tests on an emulator. Not tried: a sync in Android Studio, macOS and Windows. |
| 2026-12-24 | TEST-005 and SEC-005, Rust part: `deny.toml` lists the allowed licenses. CI runs `cargo-deny` with it and fails on another license, a known vulnerability, a withdrawn version or a crate that is not from crates.io. |
| 2026-12-24 | SEC-001: `scripts/check-permissions.sh` reads the manifest inside the APKs of the app and the probe and fails if one asks for `INTERNET`, also when a library adds it. CI runs it. |
| 2026-12-24 | TEST-001, part 2: `scripts/lint-kotlin.sh` runs ktlint 2.0.0 and detekt 1.23.8, on a PC and in CI. All Kotlin files got the `intellij_idea` format of ktlint, and the compiled code does the same as before. `detekt-baseline.xml` holds the 24 older findings, nearly all in the probe. `scripts/check.sh` runs all checks that need no device. |
| 2026-12-24 | TEST-001, part 1: CI now runs the Rust format, lint and tests (which also compare `schemas/` with the Rust types), the Kotlin tests, Android lint, the probe build and the build of all instrumented tests. `scripts/check-dco.sh` checks the sign-off of every new commit. How it picks the commits of a pull request is tested on a PC only, because the repo has had no pull request yet. |
| 2026-12-24 | The maintainer accepted [ADR 0007](docs/adr/0007-profile-format-rules.md) (profile format) and [ADR 0008](docs/adr/0008-device-pack-format-rules.md) (device pack format). |
| 2026-12-23 | DEV-001, DEV-002, LENS-001: new crate `core/camphore-devicepack` with the types, schemas and loader of a device pack, and `tools/camphore-cli` with `verify-pack`. Tested with an invented phone. No real pack exists yet (DEV-004). |
| 2026-12-23 | TUNE-001: new crate `core/camphore-profile` with the model of `profile.json`, its loader and the generated `schemas/profile.schema.json`. The app does not use it yet. CI does not run `cargo test` yet (TEST-001), so the check of the committed schema runs only on a PC. |
| 2026-12-23 | CAL-001, part 4: the probe now answers A13 (camera frames in Vulkan without a copy). YUV works on an arm64 device with a Mali GPU: 0.5 ms per import, and the same pixels as on the CPU. The emulator imports YUV too, but its scene has too little detail to compare. RAW works on neither: the Mali driver refuses the buffer, and the emulator gives no RAW frames that the GPU may read. If the OnePlus 13 refuses RAW too, the pipeline needs one copy per frame. |
| 2026-12-23 | CAL-001, part 3: the probe now answers A10 (Ultra HDR and 10-bit stills, HDR display) and A11 (10-bit HLG video, stabilization, OIS). The emulator records HLG with AV1. A 10-bit HEVC encoder, an HDR display and OIS are not seen yet, because no test device has them. For PIPE-016: on the Android 15 emulator, `MediaMuxer` writes a 10-bit AVIF without its HLG tag, and `ImageDecoder` opens even a tagged one as sRGB. |
| 2026-12-23 | CAL-001, part 2: the probe now runs the tests for A1 to A9 and the stream-combination checks, and saves `stream-tests.json`. Tried on an arm64 device with one front camera and on an emulator with a logical front camera. Neither has three rear lenses, so a PASS for A1, A2, A3 and A5 is not seen yet. Some limits are a first guess, marked in the probe README. |
| 2026-12-23 | CAL-001, part 1: new modules `camera/` (`CapabilityReport` and its reader) and `tools/camera-probe/` (app and `run.sh`). Ran on an arm64 Android 15 device with one camera, and on an Android 15 emulator that has a logical camera with two physical ones. CI does not build these modules yet (TEST-001). |
| 2026-12-22 | The NDK is now the stable r29, 29.0.14206865. The earlier pin was r29 beta 4. Every PC must install the new one. |
| 2026-12-22 | TEST-004: `scripts/check-16kb.sh` builds both APKs and checks their native libraries. `.github/workflows/ci.yml` runs it on `master` and on pull requests. The other CI jobs are TEST-001. |
| 2026-12-22 | PLAY-001, part 2: Halide 22.1 from its Python package, pinned in `kernels/requirements.txt`. The test kernel `add_offset` runs on the desktop (x86-64) and on an arm64 Android 15 device. CPU only, Vulkan comes with E0.4. |
| 2026-12-22 | PLAY-001, part 1: Cargo workspace, `core/camphore-jni`, `kernels/` with CMake, and a Gradle task that runs `cargo-ndk`. Tests pass on an arm64 Android 15 device with 4 KB pages. All native libraries in the APK are aligned for 16 KB, not yet run on a 16 KB device. |
| 2026-12-22 | Added the ADR process and ADRs 0001 to 0006 in `docs/adr/` (OSS-002). |
| 2026-12-22 | Added the contributing guide, code of conduct, security policy, governance, third-party notices, issue and PR templates, and the PRD 6.2 folders (OSS-001, SEC-007, PLAY-009). Turned on private vulnerability reporting on GitHub. |
| 2026-12-22 | Fixed the PRD inconsistencies in the Claude Doc and `docs/PRD.md` (epic lists, phases, root Cargo workspace, budgets file). Added the Apache-2.0 `LICENSE` (OQ-2). Turned off cloud backup in the manifest. |
| 2026-12-22 | Added the PRD, this tracker, README, `AGENTS.md` and `CLAUDE.md`. Debug build and unit tests of the template pass. |
| 2026-12-21 | Created the repo from the Android Studio Compose template. PRD version 0.1 written. |
