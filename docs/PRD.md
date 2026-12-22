<!--
Exported from the "Camphore PRD" Claude Doc, revision 90, on 2026-12-22.
- Accepted text only. Unaccepted suggestions are in PRD-pending-suggestions.md.
- The three diagrams are redrawn in Mermaid. The rest is the export as is.
- Code work follows this file. If a decision changes the PRD, update this file and the Claude Doc.
-->

# Camphore PRD

Dec 21, 2026 · Vipul Jha

## 1. Overview and vision

Camphore is an open-source Android camera app that replaces the OEM’s image processing with its own pipeline. It captures RAW bursts, aligns and merges them, and renders the result with natural detail and natural color. Every stage of the pipeline is configurable data, so users can tune it and contributors can add devices without touching code.

**Vision:** natural by default, controllable by design.

### 1.1 Problem

OEM camera apps run hardware-specific processing (multi-frame HDR, denoise, night mode, AI detail enhancement) that improves noise and dynamic range. It often overshoots: oil-painting textures, synthetic-looking text when zoomed, oversharpened edges, color that differs between lenses, and exposure or white-balance jumps during zoom. Users cannot change any of it.

No third-party app offers a device-tuned alternative with a transparent pipeline. GCam ports bring Google’s HDR+ to other phones, but they are tuned for Pixel sensors, partly closed, and frequently break on ultrawide and telephoto lenses.

### 1.2 Product summary

| Item | Decision |
| --- | --- |
| Name | Camphore |
| Package ID | `com.vipuljha.camphore` |
| First target device | OnePlus 13 (Snapdragon 8 Elite, main 50MP, 3x periscope, ultrawide) |
| Minimum OS | Android 15 (API 35); target the newest stable API |
| Languages | Kotlin (app, UI), Rust (core), Halide (image kernels), C++ only where an NDK or vendor API requires it |
| License | Apache-2.0 (default; confirm in section 22) |
| Distribution | Google Play, GitHub Releases, F-Droid / IzzyOnDroid |
| Business model | Free and open source; donations later |

### 1.3 What v1.0 contains

All features in this document are part of v1.0. They are delivered in phases (section 23) so there is a usable camera early and the riskiest work is tested first. Intermediate builds:

- **Alpha:** after Phase 1. A working camera on the main lens with a minimal pipeline.
- **Public beta:** after Phase 2. Core image quality on the main lens, Pro mode, tuning import and export.
- **v1.0:** after Phase 6. Everything in this document.

### 1.4 Success criteria for v1.0

These are proposed targets. Re-validate them at the end of Phase 0, once the device’s camera access is known.

| Area | Target |
| --- | --- |
| Image quality | In a blind A/B test on at least 30 scenes with at least 10 reviewers, Camphore is preferred over the stock camera for natural detail in at least 60% of comparisons |
| Text rendering | Zoomed text crops show no synthetic strokes or oil-painting texture in the reviewer panel’s judgment |
| Shutter lag | Perceived zero lag: the frame captured is the one from the moment of the press or earlier |
| Shot-to-shot | A new shot can be taken while the previous one is still processing |
| Cross-lens color | Median color difference between lenses on a standard chart is within the threshold set in section 11 |
| UI smoothness | No dropped frames in the viewfinder and UI during zoom and lens switching at the display’s refresh rate |
| Extensibility | A new device can be added by a contributor with a device pack and calibration data only, no code change |

### 1.5 How to read this document

- **Requirement keywords:** MUST, SHOULD and MAY carry their usual meanings.
- **Requirement IDs** (for example `CAP-012`, `PIPE-031`) are stable. Reference them in issues, commits and tests.
- **Priorities:** P0 blocks its phase. P1 is expected in the phase but may slip one phase. P2 is stretch within v1.0.
- **Phases and acceptance criteria** are in section 23. Instructions for Claude Code are in section 24.
- **Unverified assumptions** are marked *(assumption)*. They are resolved in Phase 0.

## 2. Goals, non-goals and design principles

Camphore optimizes for natural-looking, consistent images and a camera that never makes the user wait. Where goals conflict, section 2.4 says which wins.

### 2.1 Goals

| ID | Goal |
| --- | --- |
| G1 | Natural rendering: real detail without oversharpening, no oil-painting texture, natural-looking text when zoomed in |
| G2 | Natural, consistent color across scenes, lenses and exposure changes |
| G3 | Real computational photography: multi-frame stacking, superior HDR, strong night mode, super-resolution zoom |
| G4 | Instant capture: no perceived shutter lag, shot-to-shot without waiting for processing |
| G5 | iPhone-grade interaction: continuous lens transitions, smooth exposure transitions, fluid animation at the display refresh rate |
| G6 | Full control: every pipeline stage is inspectable and adjustable; Pro mode and RAW for advanced users |
| G7 | Device-agnostic core with per-device packs, so supporting a new phone is data work, not code work |
| G8 | Shareable tunings: import and export pipeline profiles without code changes |
| G9 | Point-and-shoot reliability: the default mode produces a good, consistent photo with no setup |
| G10 | Open source that outside contributors can extend: small modules, documented interfaces, automated quality tests |

### 2.2 Non-goals for v1.0

- Copying proprietary OEM algorithms, assets or trademarked looks. No Leica, Hasselblad, Canon or Apple names or LUTs. Looks are original and named by Camphore.
- Generative imaging. ML is used only for restoration, segmentation and depth, with fidelity-preserving training. The app does not invent content.
- A gallery or full photo editor. v1.0 has a minimal viewer and non-destructive re-develop only.
- Cloud processing, accounts or telemetry. The app works fully offline.
- Root, system privileges, hidden or private OEM APIs, or reflection into vendor libraries.
- Identical output across devices. Each device gets its own tuning toward the same look.
- Reproducing iPhone video exactly. Video targets a similar look and feel within what the camera HAL allows.
- Android versions below 15.
- An in-app marketplace for tunings. v1.0 shares tunings as files and links. A hosted community repository is a post-1.0 item.

### 2.3 Design principles

1. **Natural over impressive.** A photo that looks real beats one that looks processed in a thumbnail.
2. **Data over code.** Tunings, looks, device packs and calibration are data files validated by schemas. Code is shipped only in the app.
3. **Measure, do not guess.** Every quality claim is backed by a chart capture, a metric or a blind comparison.
4. **One decision, many lenses.** Exposure, white balance and tone decisions are made once per scene and applied to every lens.
5. **Never block the shutter.** Capture is separate from processing. Processing runs in the background and never drops a shot.
6. **Transparent and reproducible.** The same inputs and the same profile produce the same output. Every stage can be shown, bypassed and compared.
7. **Fail soft.** If a stage, lens or model is unavailable, fall back to a simpler path and keep the capture.
8. **Fast by default.** Every feature has a latency, memory and thermal budget (section 19).
9. **Private by default.** Offline, no telemetry, minimal permissions.
10. **Easy to contribute to.** Small modules with narrow interfaces, golden-image tests, and documentation for each.

### 2.4 Conflict rules

When requirements conflict, the earlier rule wins.

1. Never lose a capture.
2. Natural look beats sharpness or noise reduction.
3. Shutter responsiveness beats processing completeness. Finish processing later, in the background.
4. Determinism beats cleverness.
5. User control beats automation, but the defaults must work without any control.

## 3. Users, personas and use cases

Camphore serves people who care about how photos look, from casual shooters who want a better default to tuners who want to change it.

### 3.1 Personas

| ID | Persona | Needs | Main surfaces |
| --- | --- | --- | --- |
| P1 | Everyday shooter | A photo that looks good and natural without settings. Fast shutter, no surprises, consistent color. | Photo mode, selfie, intents from other apps |
| P2 | Enthusiast | Manual control, RAW and merged DNG, histogram and focus aids, predictable output. | Pro mode, RAW, re-develop |
| P3 | Tuner | Change tone, color, sharpening, noise and look; compare against stock; export the result for others. | Tuning editor, pipeline inspector, profiles |
| P4 | Device maintainer | Add or improve support for a phone with calibration data and a device pack, no code changes. | Calibration wizard, device-pack tools, CI |
| P5 | Social sharer | Open the camera from WhatsApp or Instagram and get a good image back quickly. | Capture intents |
| P6 | Video shooter | Stable, clean video with a good look and HDR. | Video mode |

### 3.2 Core use cases

| ID | Persona | Scenario | Expected outcome |
| --- | --- | --- | --- |
| UC-01 | P1 | Snap a photo of a moving child outdoors | The shot is from the moment of the press or earlier, sharp, no ghosting |
| UC-02 | P1 | Backlit portrait with bright sky | Face exposed correctly, sky detail preserved, natural skin tone |
| UC-03 | P1 | Indoor dim restaurant | Night mode engages automatically, low noise, no waxy texture |
| UC-04 | P1 | Zoom from 0.6x to 6x while framing | No visible jump in color or exposure at lens changes, no UI jitter |
| UC-05 | P1 | Photograph a menu or sign at 3x and crop in | Text strokes are clean and natural, no synthetic edges |
| UC-06 | P1 | Walk from a dark room into sunlight with the viewfinder open | Exposure shifts smoothly, no flashes or pumping |
| UC-07 | P1 | Portrait of a person with fine hair against a bright background | Clean edge, hair strands retained, natural bokeh |
| UC-08 | P1 | Selfie in backlight | Face lit naturally, background not blown out |
| UC-09 | P2 | Shoot a merged RAW (DNG) in Pro mode with manual exposure | A linear DNG with correct metadata that opens in Lightroom |
| UC-10 | P2 | Take a photo, then re-render it later with another look | Re-develop produces a new image from stored merged RAW without recapturing |
| UC-11 | P3 | Adjust sharpening and tone, compare with the stock camera, and export the tuning | A profile file other people can import to get the same output |
| UC-12 | P3 | Inspect each pipeline stage for a shot | Stage-by-stage images and timings are visible |
| UC-13 | P4 | Add a new phone | Run the calibration wizard, generate a draft device pack, submit it as a pull request |
| UC-14 | P5 | Another app requests a photo | Camphore opens, captures with default quality, and returns the image |
| UC-15 | P1 | Quick capture from the lock screen | Camera opens fast in secure mode and saves to the app’s storage until unlock |
| UC-16 | P6 | Record video while walking in dim light | Stable footage, controlled noise, consistent color |
| UC-17 | P3 | Apply a color look (LUT) in the pipeline | The look is applied in the render, not as a post filter, and can be turned off per shot |

### 3.3 Product behaviors that follow from these

- Default mode requires no setup and no decisions. Advanced controls appear only in Pro mode and in settings.
- Output must be predictable. Two shots of the same scene a second apart look alike.
- Everything the app does to a photo can be shown, compared and switched off.

## 4. Platform, constraints and assumptions

Camphore is built on public Android camera APIs only. What the OnePlus 13’s camera HAL exposes to third-party apps decides how much of the vision is reachable. Section 5 lists what to verify first.

### 4.1 Platform baseline

| Item | Decision |
| --- | --- |
| OS | Android 15 (API 35) minimum. Target and compile against the newest stable API. |
| ABI | arm64-v8a only |
| Native memory pages | All native libraries MUST be built and aligned for 16 KB page sizes |
| Camera control API | Camera2 (Kotlin) for sessions, requests and metadata. Evaluate the NDK camera API (`ACameraManager`) in Phase 0 if it lowers latency or copies. |
| Frame transport | `ImageReader` and `HardwareBuffer` with zero-copy handoff to native code through `AHardwareBuffer` |
| GPU compute | Vulkan 1.3 compute as the primary GPU path. Halide generates the kernels where it can target Vulkan or CPU. |
| ML runtime | LiteRT (TensorFlow Lite) with GPU and NPU delegates. Qualcomm’s AI stack is an optional accelerated path on Snapdragon. |
| UI | Jetpack Compose with Material 3 for chrome. Viewfinder on a `SurfaceView` or GL/Vulkan surface, never on the Compose recomposition path. |
| Image output | Ultra HDR JPEG, 10-bit HEIC or AVIF where supported, JPEG, and DNG |
| Storage | MediaStore. No broad storage permission. |
| Permissions | `CAMERA` at first use. `RECORD_AUDIO` on first video use. Location is optional and off by default. |

### 4.2 Reference device: OnePlus 13

These specifications are from public information and MUST be verified on the device in Phase 0 *(assumption)*.

| Item | Value |
| --- | --- |
| SoC | Snapdragon 8 Elite |
| Main camera | 50 MP, Sony LYT-808, 1/1.4 inch |
| Telephoto | 50 MP periscope, about 3x optical |
| Ultrawide | 50 MP |
| Front camera | 32 MP |
| Display | LTPO, up to 120 Hz |

The 50 MP sensors are likely quad-Bayer. The pipeline MUST handle both binned (about 12.5 MP) and full-resolution RAW paths and decide per scene which to use (section 7).

### 4.3 Hard constraints

- **No vendor ISP.** In RAW mode the Qualcomm Spectra ISP’s denoise, multi-frame and tuning are not applied. Camphore replaces them with its own processing.
- **HAL decides access.** Which cameras, resolutions, stream combinations and metadata controls third-party apps may use is set by OnePlus’s HAL and can change with OS updates.
- **Memory.** A 50 MP RAW16 frame is about 100 MB. A burst of 8 to 15 frames needs tiled processing and a bounded ring buffer.
- **Thermals and power.** Sustained burst capture and GPU processing heat the phone. All pipelines MUST respond to thermal state (section 19).
- **No code downloads.** Anything executable (shader and kernel code, native libraries) ships inside the app package. Tunings, device packs, LUTs and model files are data.
- **Vendor features are out of reach.** Proprietary color science, dual-conversion-gain HDR modes, vendor night mode and vendor video pipelines are not available. Camphore builds its own equivalents.

### 4.4 Out of the app’s control

- OEM updates that change camera behavior or remove third-party access.
- Per-unit sensor variation. Calibration data comes from the shared device pack, not each phone. A per-unit calibration option is a P2 item (section 18).

## 5. Feasibility gates and risk register

Phase 0 answers fourteen questions about the OnePlus 13 before any large feature is built. Three of them are gates that change the scope of later phases.

### 5.1 Phase 0 probe: assumptions to verify

The probe is a small app (`tools/camera-probe`) that dumps results as JSON for each question. Results are committed to `docs/probe/oneplus13/` and drive device-pack capability flags.

| ID | Question | How to test | Pass criteria | Fallback if it fails |
| --- | --- | --- | --- | --- |
| A1 | Can third-party apps open or address each physical rear lens? | Enumerate `getCameraIdList()`, `getPhysicalCameraIds()` on logical cameras; try opening each ID and configuring physical-camera output streams | Main, ultrawide and telephoto each deliver frames | Logical-camera mode only, HAL-managed zoom |
| A2 | Does the logical rear camera expose the full zoom range? | Read `CONTROL_ZOOM_RATIO_RANGE`; sweep zoom ratio and record which physical camera is active | Range covers ultrawide to telephoto (about 0.6x to 6x or more) | Separate fixed-lens modes with manual switching |
| A3 | Can two physical streams run at once from one logical device? | Session with two `OutputConfiguration`s using `setPhysicalCameraId` | Both stream together with matching timestamps | Reconfigure on switch, or HAL zoom only |
| A4 | Is `RAW_SENSOR` offered on each camera? | Check `REQUEST_AVAILABLE_CAPABILITIES_RAW` and RAW stream sizes per camera and per physical ID | RAW on main, ultrawide and telephoto. Front is a bonus. | YUV path with noise reduction and edge enhancement off |
| A5 | Is full-resolution (50 MP) RAW available? | Check `SCALER_STREAM_CONFIGURATION_MAP_MAXIMUM_RESOLUTION`, `SENSOR_PIXEL_MODE` and remosaic capability | 50 MP RAW capture works with valid metadata | Binned RAW (about 12.5 MP) only. Super-resolution carries zoom quality. |
| A6 | Is manual sensor control honored? | `MANUAL_SENSOR` capability. Set `AE_MODE_OFF` with fixed exposure, ISO and frame duration. Compare request and result. | Result exposure and ISO match the request within a small tolerance | Use the HAL’s AE with exposure compensation and metering regions |
| A7 | Is per-frame RAW metadata complete? | Read `SENSOR_NOISE_PROFILE`, lens shading map, black and white levels, color matrices, calibration transform, CFA | All present and plausible | Fill gaps from calibrated constants in the device pack |
| A8 | Are noise reduction and edge enhancement really off when requested? | Capture the same static scene with modes off and default. Compare noise and edge profiles on a chart. | Measurable difference matching the request | Accept HAL processing and compensate in the render |
| A9 | Can a continuous RAW ring buffer run alongside the preview? | RAW stream at 30 fps (binned) plus preview for 5 minutes | Sustained 30 fps, no dropped frames, bounded temperature rise | Lower rate, or capture a burst on press with a short pre-roll |
| A10 | Can Ultra HDR and 10-bit still images be encoded and displayed? | Encode Ultra HDR JPEG and 10-bit HEIC or AVIF with platform APIs. View on the device display. | Valid files that display as HDR | Bundle `libultrahdr` and an AVIF encoder |
| A11 | What video capabilities are available? | Check 10-bit dynamic range profiles, HLG, video stabilization modes, preview stabilization, OIS control and OIS sample data | 10-bit HLG recording and at least one stabilization mode on the main camera | SDR 8-bit video, HAL stabilization only |
| A12 | Is GPU compute fast enough? | Vulkan compute benchmark: align and merge 8 frames at 12 MP, then 50 MP in tiles | 12 MP merge under the budget in section 19 | Reduce frame count or resolution, move stages to CPU SIMD |
| A13 | Does zero-copy from the camera to Vulkan work? | Import `AHardwareBuffer` from `ImageReader` into Vulkan and sample it | Import works for RAW and YUV formats | One copy per frame; budget for it |
| A14 | Do thermal and performance APIs behave? | `PerformanceHintManager` sessions, thermal headroom API, five-minute sustained load | Usable headroom signal and stable throughput | Fixed conservative burst limits |

### 5.2 Gates

| Gate | Decided by | Outcome that changes scope |
| --- | --- | --- |
| Gate A: lens access | A1, A2, A3 | **A-full:** physical streams usable, so Phase 3 builds a custom transition with warping and color matching. **A-logical:** only the logical camera works, so Phase 3 relies on HAL zoom and focuses on exposure and color consistency. **A-main-only:** only the main camera is available, so multi-lens becomes fixed-lens digital zoom plus super-resolution, and the lens-switching requirements are marked not achievable on this device. |
| Gate B: RAW | A4, A5, A6, A7 | **B-full:** the RAW pipeline is the main path. **B-binned:** RAW works at binned resolution only. **B-none:** the app uses the YUV path with processing off, with weaker stacking quality, and the quality targets in section 1.4 are re-set. |
| Gate C: video | A8, A11 | Sets the Phase 5 scope: how much of the video look and stabilization can be built on the available stream |

If a gate result makes a goal unachievable, the PRD is updated before the dependent phase starts. Do not silently drop a requirement.

**What GCam ports show.** They prove that a RAW-burst merge pipeline can produce strong images on mid-range phones, which supports the image-quality goals in this document. Third-party apps such as Snapchat and Instagram already get continuous zoom across lenses through the logical camera on many phones, so lens access is often available. What they do not get is a smooth switch: the HAL changes lens internally, and exposure, white balance and field of view jump, often with a brief stall. A closed-source port cannot fix that. Camphore can, by owning the exposure and white balance decisions across lenses and, when the HAL exposes physical streams (backend P), running two lenses during the crossover, matching them and blending. On backend L the HAL still performs the switch, so Camphore can only mask it. Gate A decides which backend the OnePlus 13 gets.

### 5.3 Risk register

| ID | Risk | Likelihood | Impact | Mitigation |
| --- | --- | --- | --- | --- |
| R1 | HAL blocks physical lens access, limiting lens switching | Medium | High | Gate A. Design the multi-lens module with HAL-zoom and custom-blend backends. |
| R2 | OEM OS update changes or removes camera access | Medium | High | Capability probe at startup. Feature flags per capability. Device-pack versioning. |
| R3 | Burst merge is too slow or hot on 50 MP | Medium | High | Tiled GPU processing, binned path by default, adaptive burst length, thermal-aware limits. |
| R4 | Matching an iPhone-like color look is subjective | High | Medium | Reference-capture workflow, blind tests, tunable look profiles. Promise a look, not an exact match. |
| R5 | Hair-strand portrait edges are hard | High | Medium | Matting network plus a trimap-free refinement. Fallback to a softer edge instead of artifacts. |
| R6 | Custom EIS is worse than the HAL’s | Medium | Medium | HAL stabilization remains the default. Custom EIS is opt-in until it beats it in measured tests. |
| R7 | Play Store policy conflicts | Low | High | Data-only tunings, no downloaded code, no trademarked look names, 16 KB-aligned libraries (section 21). |
| R8 | Contributor device packs are low quality | Medium | Medium | Calibration wizard, schema validation, CI checks on submitted packs, maintainer review. |
| R9 | Scope is large for a small team | High | High | Phase structure, walking skeleton first, strict acceptance criteria per phase. |
| R10 | ML model or dataset licenses restrict use | Medium | Medium | Use only permissively licensed models and datasets. Record the license of every model in `docs/models.md`. |
| R11 | Battery and storage cost of merged RAW | Medium | Low | Merged RAW is optional per shot, with storage limits and clear settings. |
| R12 | Camera API changes in future Android versions | Low | Medium | Keep Camera2 usage behind an interface, test on each beta of Android. |

## 6. Architecture and tech stack

Camphore has one image pipeline implementation, written in Rust and Halide, that runs both on the phone and on a desktop command line. The Android app captures and displays. The core decides and renders. Everything device- or taste-specific is data loaded by the core.

*Diagram: One Rust core serves the phone app and the desktop tools (architecture layers · app, camera, core, kernels, data, desktop tools)*

```mermaid
flowchart TB
  subgraph APP["App (Kotlin, Compose)"]
    direction LR
    a1["Viewfinder and UI"] ~~~ a2["Viewer and editors"] ~~~ a3["Intents and jobs"]
  end
  subgraph CAM["Camera layer (Kotlin, Camera2)"]
    direction LR
    c1["Capability probe"] ~~~ c2["Sessions and lenses"] ~~~ c3["Frame delivery"]
  end
  subgraph CORE["Core (Rust)"]
    direction LR
    r1["Burst manager"] ~~~ r2["AE, AWB, AF loops"] ~~~ r3["Pipeline executor"]
  end
  subgraph KERN["Kernels and ML (Halide, Vulkan, LiteRT)"]
    direction LR
    k1["Halide kernels"] ~~~ k2["Vulkan compute"] ~~~ k3["LiteRT ML models"]
  end
  DATA["Data files: device packs, profiles, looks, LUTs, ML models. Checked by JSON Schema"]
  TOOLS["Desktop tools: camphore-cli, calibration analyzer, bench, tests. Same core and kernels"]
  APP <-->|"commands and state"| CAM
  CAM <-->|"frames and metadata, no pixel copies"| CORE
  CORE <-->|"stage and kernel calls"| KERN
  DATA --> CORE
  TOOLS --> KERN
```

The app and camera layer reach the core through handles and hardware buffers only. The desktop tools run the same core and kernels, so a render on a laptop matches the phone.

### 6.1 Layers

1. **App layer (Kotlin, Compose):** UI, settings, viewer, intents, services.
2. **Camera layer (Kotlin, Camera2):** capability probing, sessions, lens management, frame delivery.
3. **Core (Rust):** scheduler, buffer pool, burst manager, control loops (AE, AWB, AF), pipeline graph executor, profile and device-pack loaders, DNG and image writers.
4. **Kernels (Halide, Vulkan compute, NEON):** align, merge, demosaic, denoise, tone map, LUT, sharpen, warp, resize, bokeh.
5. **ML runtime (LiteRT):** segmentation, matting, depth and optional denoise models.
6. **Data:** device packs, tuning profiles, LUTs, model files, JSON Schemas.
7. **Tooling:** desktop CLI, calibration analyzer, probe app, benchmark and regression harness.

### 6.2 Repository layout

A single monorepo. Claude Code and contributors work against this structure.

```
camphore/
  Cargo.toml      Rust workspace: the crates in core/ and tools/
  app/            Android app (Kotlin, Compose)
  camera/         Camera2 layer: probing, sessions, lens manager (Kotlin)
  core/           Rust crates
    camphore-core        scheduler, buffers, burst manager, control loops
    camphore-pipeline    pipeline graph, stage registry, executor
    camphore-profile     tuning profile model, validation, import/export
    camphore-devicepack  device pack model, loader, validation
    camphore-dng         DNG reader and writer
    camphore-jni         JNI and C ABI bindings for the app
  kernels/        Halide generators, Vulkan shaders, NEON fallbacks
  ml/             model conversion, training scripts, model cards
  devices/        one folder per supported device (device packs)
  profiles/       built-in tuning profiles, looks, LUTs
  schemas/        JSON Schemas for device pack, profile, look
  tools/          probe, calibration, cli, bench
  docs/           architecture, ADRs, probe results, guides
  testdata/       reference RAW bursts and golden outputs (Git LFS)
  CLAUDE.md       instructions for Claude Code (section 24)
```

### 6.3 Module responsibilities

| Module | Language | Responsibility | Key interface |
| --- | --- | --- | --- |
| `app` | Kotlin | Screens, gestures, animation, settings, viewer, capture intents, background job service | Observes `CameraState` flows. Sends `UserIntent` commands. |
| `camera` | Kotlin | Open cameras, build sessions, issue requests, deliver frames and metadata, lens management | `CameraController`, `CapabilityReport`, `FrameSink` |
| `camphore-core` | Rust | Burst selection, ring buffer, AE/AWB/AF decisions, job queue, thermal policy | `Engine::submit_burst`, `Engine::on_frame_stats` |
| `camphore-pipeline` | Rust | Build and run the stage graph from a profile. Select CPU or GPU implementations. Record stage timings and intermediates. | `Pipeline::build(profile, device)`, `Pipeline::run(burst) -> Render` |
| `camphore-profile` | Rust | Parse, validate, migrate, merge and export tuning profiles | `Profile::load`, `Profile::export` |
| `camphore-devicepack` | Rust | Load and validate device packs, expose capability flags and calibration data | `DevicePack::load`, `DevicePack::lens(id)` |
| `camphore-dng` | Rust | Read DNG for desktop tests. Write linear and raw DNG with full metadata. | `DngWriter`, `DngReader` |
| `camphore-jni` | Rust | Thin bridge to Kotlin | Generated bindings |
| `kernels` | Halide, GLSL | Compute-heavy stages, with CPU and Vulkan targets | One generator per kernel, stable C ABI |
| `ml` | Python, config | Convert models to LiteRT, document each model | `ml/models/<name>/MODEL_CARD.md` |

### 6.4 Technology decisions

| Decision | Choice | Reason | Revisit when |
| --- | --- | --- | --- |
| Camera API | Camera2 directly, not CameraX | Full control of RAW, physical streams and manual sensor settings. CameraX hides these. | Never for control. CameraX is acceptable for the capture-intent flow only. |
| Core language | Rust | Memory safety in a concurrency-heavy core, good tooling, shared with desktop | Build time or JNI overhead becomes a blocker |
| Image kernels | Halide first, hand-written Vulkan where Halide falls short | Algorithm and schedule are separate, one source for CPU and GPU, runs on desktop for tests | Phase 0 benchmark shows Halide-Vulkan misses the budgets in section 19 |
| GPU API | Vulkan compute | The public NDK path to GPU compute on Android | A new official compute API appears |
| ML runtime | LiteRT with GPU and NPU delegates | Official, supports Snapdragon acceleration | A better supported accelerator path appears |
| Config format | JSON with JSON Schema | Human-editable, diff-friendly, validated, no code execution | Never for logic. Binary data (LUTs, models) stays separate. |
| LUT format | `.cube` 3D LUT, 33 points by default | Industry standard, many existing tools | Higher precision is needed |
| UI toolkit | Jetpack Compose with Material 3 | Modern, supports the planned design systems | Viewfinder performance requires a custom path (already planned) |
| Concurrency (Kotlin) | Coroutines and Flow | Structured, testable | None |
| Build | Gradle with `cargo-ndk`, Halide AOT generation as a Gradle task, CMake for glue | One command builds everything | Build times exceed a workable limit |
| NDK | r28 or newer | 16 KB page alignment by default | None |
| Distribution of executable code | In the app package only | Play policy (section 21) | Never |

### 6.5 Concurrency and data flow

- **Camera thread** receives frames and metadata, and forwards `HardwareBuffer` handles to the core. It never copies pixels on this thread.
- **Ring buffer** holds the last N RAW frames with metadata. Ownership is reference-counted. A frame that is part of a pending burst is pinned.
- **Capture manager** selects frames on shutter press (including pre-roll) and creates a `Burst` job.
- **Processing workers** pull jobs from a bounded priority queue. Preview-affecting work has priority over background renders.
- **GPU queue** is one logical queue per process, with explicit fences between stages.
- **UI thread** is never blocked by the core. State flows to the UI as immutable snapshots.
- **Back-pressure:** if the queue is full, the app shows the state and slows burst length. It never silently drops a capture.

### 6.6 Job durability

Every capture writes its merged RAW inputs and metadata to a job journal before processing begins. If the app is killed or the phone restarts, unfinished jobs resume on next launch. A job is deleted only after its final output is written and verified.

### 6.7 Errors and diagnostics

- Errors are typed (`CameraError`, `PipelineError`, `ProfileError`, `DevicePackError`) with a user-safe message and a developer detail.
- The app keeps a local rolling log. The user can export it from settings to attach to a bug report. Nothing is sent automatically.

### 6.8 Industry context and stack review

OEMs do not publish their camera stacks. What is publicly known, and what it means for Camphore:

| Vendor | Publicly known approach | Available to Camphore? |
| --- | --- | --- |
| Apple | Custom ISP and Neural Engine in its own silicon, with Metal, built as one system | No. Third-party apps get camera and RAW APIs, not the ISP blocks. |
| Google Pixel | HDR+ written in Halide, with an on-chip ML accelerator | The method and the Halide approach, yes. The dedicated hardware, no. |
| Qualcomm-based phones (OnePlus, Oppo, Vivo, Xiaomi, Samsung global models) | Spectra ISP, Hexagon NPU, and a vendor camera HAL with OEM algorithm libraries in C++ | No. Camphore uses RAW, GPU compute and NPU through public APIs. |
| Oppo and Vivo flagships | Some models added dedicated imaging chips | No |
| Samsung | Exynos or Snapdragon ISP with proprietary software and its own sensors | No |

The stack in 6.4 is therefore chosen from the public API surface: Camera2, Vulkan compute, the NDK, and LiteRT or Qualcomm’s AI stack. Three choices stay open until measured:

1. **Core language.** C++ is the camera industry’s norm and more contributors know it. Rust is chosen for memory safety in a concurrent core. Decided: Rust (maintainer decision, December 21, 2026).
2. **Kernel layer.** Halide versus hand-written Vulkan is decided by the Phase 0 benchmark. Kernels sit behind one interface so either can be used per kernel.
3. **NPU path.** LiteRT is the default. Qualcomm’s stack is an optional accelerated path, which may not be redistributable in a fully open-source build. The build has a `play` flavor and a `foss` flavor (section 21).

## 7. Capture subsystem

Capture turns a shutter press into a burst of RAW frames with complete metadata, taken from just before the press, without ever making the user wait. Control decisions (what exposure and how many frames) come from the core. The camera layer carries them out.

### 7.1 Discovery and capability report

At startup the camera layer builds a `CapabilityReport` (JSON) for every camera and physical camera: capabilities, RAW and YUV sizes, maximum-resolution configurations, exposure and ISO ranges, zoom ratio range, stabilization modes, dynamic range profiles, supported stream-combination checks and available metadata keys. The device pack is matched against it. A device without a pack runs in generic mode: main camera, conservative defaults, and a notice that the device is untuned.

### 7.2 Session design

Each mode builds one capture session with these streams (exact combinations are validated in Phase 0):

| Stream | Purpose | Format and size |
| --- | --- | --- |
| Preview | Viewfinder, displayed through the GL or Vulkan preview path | Private or YUV, display size |
| Analysis | Stats for AE, AWB and AF, subject detection, scene classification, motion measure | Small YUV, about 640 px |
| RAW ring | Continuous RAW frames for zero shutter lag | `RAW_SENSOR`, binned resolution |
| Still max-res (optional) | High-resolution capture | `RAW_SENSOR`, maximum-resolution pixel mode |

Stream use cases (`STREAM_USE_CASE_PREVIEW`, `STILL_CAPTURE`, `VIDEO_RECORD`) are set where the device supports them. Requests are issued from the appropriate templates (preview, zero shutter lag, manual).

Maximum-resolution streams use the maximum-resolution sensor pixel mode, and a request cannot mix them with default-mode streams. Switching between the two paths therefore costs a reconfiguration or a separate request type. Phase 0 measures the latency. The default capture path stays binned.

### 7.3 Ring buffer and pre-roll

- The ring buffer holds the last N RAW frames with metadata. N is set by a memory budget from the device pack (for example 256 MB or 8 frames, whichever is smaller). It is not a fixed count.
- Ring-buffer frames use an exposure limited by the **motion-blur budget** (from gyro and scene motion) and by highlight protection from the analysis stream. Bright highlights set the base exposure, like HDR+.
- On shutter press, the capture manager picks the **reference frame** as the sharpest frame near the press timestamp, using gyro motion and a sharpness estimate within a short window. Pre-roll covers the display and touch latency, so the captured frame matches what the user saw when they pressed.
- After the press, extra frames are captured as the burst plan requires (section 7.4).

### 7.4 Burst planning

The burst planner chooses frame count, exposures and sensor mode from the scene class. The values below are initial defaults, tuned in Phase 2.

| Scene class | Detected by | Plan |
| --- | --- | --- |
| Bright, static | Low ISO need, low motion | 6 to 8 equal frames, merged for noise and detail |
| High dynamic range | Highlight and shadow histogram spread | Underexposed base frames to protect highlights. Optionally one longer frame for shadows. |
| Low light, handheld | High ISO need, gyro within limits | 8 to 15 frames, each at the longest exposure the motion budget allows |
| Tripod or very stable | Gyro near zero for a set time | Fewer, longer frames, up to a configured maximum total |
| Moving subject | Optical-flow measure in the analysis stream | Shorter exposures, more frames, stronger per-tile rejection |
| Portrait | Face and subject detected | As above, plus depth and matting inputs from the analysis stream |
| Zoom above optical | Zoom ratio above the lens’s native | Handheld frames with natural shake for super-resolution |

The planner is a pure function of scene statistics and the profile, so it can be tested on desktop with recorded statistics.

### 7.5 Metadata recorded with every frame

Timestamp, exposure time, ISO, frame duration, focus distance and AF state, lens shading map, color correction gains and transform, noise profile, black and white levels, CFA arrangement, zoom ratio and crop region, physical camera ID, orientation, thermal state, gyroscope samples aligned to the sensor timestamp, and OIS samples where available. The burst keeps this metadata so the render can be reproduced later on any device, including a desktop.

### 7.6 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| CAP-001 | Build a `CapabilityReport` at startup and expose it to the core | P0 | 1 |
| CAP-002 | Identify the device and load its device pack, or run in generic mode | P0 | 1 |
| CAP-003 | Photo session builder with preview, analysis and RAW streams, validated against the report | P0 | 1 |
| CAP-004 | Use stream use cases and templates where supported | P1 | 1 |
| CAP-005 | Memory-bounded RAW ring buffer with pinned frames | P0 | 1 |
| CAP-006 | Persist per-frame metadata with each burst | P0 | 1 |
| CAP-007 | Job journal: write burst inputs to disk before processing, resume after a crash | P0 | 1 |
| CAP-008 | Recover from camera errors (disconnect, in-use, interruption) without losing queued jobs | P0 | 1 |
| CAP-009 | Pre-roll reference-frame selection (sharpest frame near the press) | P0 | 2 |
| CAP-010 | Burst planner with the scene classes in 7.4 | P0 | 2 |
| CAP-011 | Exposure bracketing for HDR | P0 | 2 |
| CAP-012 | Gyroscope and OIS recording aligned to frame timestamps | P0 | 2 |
| CAP-013 | Take the next shot while earlier jobs are still processing | P0 | 2 |
| CAP-014 | Tripod detection and a long-exposure plan | P1 | 2 |
| CAP-015 | Flash and torch support with pre-flash metering | P1 | 2 |
| CAP-016 | Full-resolution RAW path with reconfiguration | P1 | 3 |
| CAP-017 | Front camera session | P0 | 4 |
| CAP-018 | Astro and very long exposure mode | P2 | 6 |
| CAP-019 | Orientation, multi-window and fold or tablet posture handling | P1 | 1 |

**Acceptance (Phase 1):** a shutter press produces a saved image from a frame at or before the press time, with a complete metadata sidecar, and a killed app resumes unfinished jobs.

## 8. Processing pipeline

The pipeline turns a RAW burst into a finished image. It merges real frames first and denoises lightly after, so detail comes from the sensor, not from synthesis. Every stage is a registered node with typed inputs, schema-validated parameters, a bypass switch and CPU and GPU implementations.

*Diagram: Frames are merged before any denoising or sharpening (pipeline stages · 12 steps in a serpentine flow)*

```mermaid
flowchart TB
  subgraph ROW1[" "]
    direction LR
    s0["RAW burst<br/>frames and metadata"] --> s1["1 Pre-process<br/>black level, shading"] --> s2["2 Align<br/>tiles, gyro prior"] --> s3["3 Merge<br/>noise-weighted"]
  end
  subgraph ROW2[" "]
    direction LR
    s4["4 Demosaic<br/>edge-aware"] --> s5["5 Denoise<br/>light, noise-aware"] --> s6["6 White balance<br/>shared by all lenses"] --> s7["7 Tone mapping<br/>local and global"]
  end
  subgraph ROW3[" "]
    direction LR
    s8["8 Look<br/>3D LUT, skin guard"] --> s9["9 Lens fixes<br/>distortion, chroma"] --> s10["10 Detail<br/>MTF-aware, bounded"] --> s12["12 Output<br/>encode, write files"]
  end
  ROW1 --> ROW2 --> ROW3
```

The merged RAW can be saved as DNG after stage 3. Portrait mode adds stage 11 (bokeh) before Detail.

Merging in linear RAW comes first, so denoise and detail stay light. The instant preview (stage 13) runs a reduced chain from the reference frame.

### 8.1 Pipeline model

- **Stage registry:** each stage declares its name, inputs and outputs (with pixel format and color space tags), parameters (JSON Schema), halo size for tiling, and implementations (CPU reference, GPU).
- **Graph:** a profile selects stages, their order within allowed rules, and parameters. The executor builds the graph for the device and the shot.
- **Tiling:** stages process tiles with a halo. Memory use is bounded (section 19). Global statistics (histograms, a low-resolution base layer for tone mapping) are computed in a first pass.
- **Precision:** accumulation in float32, intermediates in float16 where verified safe. Internal working space is linear wide-gamut RGB.
- **Determinism:** fixed reduction order, no unseeded randomness. The CPU reference output is the golden result. GPU output must match it within a stated tolerance.
- **Observability:** the executor records per-stage timings and can save any stage’s output for the inspector (section 15.8).

### 8.2 Stages

| # | Stage | What it does | Rules that keep it natural | Exposed parameters |
| --- | --- | --- | --- | --- |
| 1 | Pre-process | Black level, white level, per-frame lens shading correction, hot and defective pixel correction, convert to linear float, normalize exposures across frames | Use the per-frame shading map. Use the device pack’s defect map when metadata is missing. | Defect threshold |
| 2 | Reference and align | Choose the reference frame. Estimate motion per tile on a coarse-to-fine pyramid, initialized from gyro data, with sub-pixel refinement. | Reject frames that cannot be aligned instead of forcing them. | Tile size, search range, minimum frame score |
| 3 | Merge | Robust per-tile temporal merge weighted by the noise model, with ghost rejection. Multi-exposure bracket merge for HDR using well-exposedness weights. Output: merged linear RAW. | Merge strength follows alignment error. Moving regions fall back to the reference. | Merge strength, ghost threshold, bracket weights |
| 4 | Demosaic | Edge-aware demosaic with false-color suppression. With super-resolution, kernel regression onto a denser grid replaces it. | No edge snapping. Preserve fine repeating patterns without moire. | Quality tier |
| 5 | Denoise | Noise-aware luma and chroma denoise using the merged noise estimate. Chroma stronger than luma. | Light luma denoise. Keep fine grain. Never smooth textures into patches. | Luma strength, chroma strength, detail preservation, grain retention |
| 6 | White balance and color matrix | AWB gains, then camera RGB to XYZ using the device pack’s two-illuminant matrices, interpolated by color temperature, then to the working space | One white balance decision per scene shared by every lens (section 11) | Temperature and tint offsets |
| 7 | Exposure and tone | Scene exposure normalization, local tone mapping (multi-scale, highlight-preserving), global S-curve with soft highlight roll-off | Protect faces. Lift shadows modestly. No halos around bright edges. | Exposure bias, shadow lift, highlight roll-off, local contrast, curve |
| 8 | Color rendering and look | Hue-dependent saturation and lightness in a perceptual space, skin-tone protection, then the look LUT | Skin hue range protected. Colors saturate smoothly without clipping. | Look selection and intensity, per-hue adjustments |
| 9 | Lens correction | Distortion, lateral chromatic aberration and, for the ultrawide, edge stretch correction. Applied in one resampling pass with crop and rotation. | One resample only | Strength per lens |
| 10 | Detail | MTF-aware restoration of the measured lens and sensor blur, then gentle multi-scale local contrast. Overshoot limited to local min and max. | Restore measured blur instead of boosting arbitrary contrast. No ringing. No generative sharpening. | Restoration strength, texture, edge, halo limit |
| 11 | Portrait branch | Depth and matte driven bokeh (section 12). Sits between stages 8 and 10 when active. | Soft, physically plausible blur, no cut-out edges | Aperture, bokeh shape, edge softness |
| 12 | Output | Convert to the output color space, dither, create the Ultra HDR gain map, encode to JPEG, Ultra HDR, HEIC or AVIF. Write the merged RAW as DNG when enabled. Write EXIF and XMP, including the profile used. | Dither to avoid banding in skies | Format, quality, color space |
| 13 | Instant preview | A fast render from the reference frame with a reduced stage set, shown within a short time while the full render runs | Marked as preview in the UI and replaced when ready | None |

### 8.3 Naturalness rules

These rules are testable and apply across stages.

1. **Merge before denoise.** Use frame stacking to reduce noise before any spatial smoothing.
2. **Measured noise, not guessed noise.** Denoise strength follows the frame’s noise profile and the effective merge count.
3. **No generative detail.** No GAN-style restoration. Models are trained with fidelity-preserving losses and evaluated for hallucination (section 20).
4. **Residual grain stays fine.** The noise power spectrum after denoise must be fine and uniform, not blotchy.
5. **Text strokes stay straight.** Edge preservation is tested on text charts and real signage at 1x, 3x and 6x.
6. **Sharpening is bounded.** Overshoot is limited, and edge halos are measured with a slanted-edge target.
7. **Skin stays skin.** Hue and lightness changes on skin tones are bounded and tested across a skin-tone chart.

### 8.4 YUV fallback path

If Gate B is not passed (no usable RAW), a reduced path ingests multiple YUV frames from the HAL with noise reduction and edge enhancement set to minimal. It linearizes to RGB, aligns and merges in RGB, then continues from stage 5. Quality targets for this path are lower and set after Phase 0.

### 8.5 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| PIPE-001 | Stage registry, graph executor, typed stage interfaces, bypass and intermediate capture | P0 | 1 |
| PIPE-002 | CPU reference implementation of every stage, used for golden tests | P0 | 1 to 2 |
| PIPE-003 | GPU implementations of the hot-path stages (align, merge, demosaic, denoise, tone, LUT, detail) | P0 | 2 |
| PIPE-004 | Pre-process stage with shading, black level and defect handling | P0 | 1 |
| PIPE-005 | Demosaic: simple in Phase 1, high quality in Phase 2 | P0 | 1 to 2 |
| PIPE-006 | Tile-based alignment with gyro prior | P0 | 2 |
| PIPE-007 | Robust merge with ghost rejection | P0 | 2 |
| PIPE-008 | Multi-exposure HDR merge | P0 | 2 |
| PIPE-009 | Noise-aware luma and chroma denoise | P0 | 2 |
| PIPE-010 | Color pipeline: AWB gains, two-illuminant matrices, working space. Basic in Phase 1, full in Phase 2. | P0 | 1 to 2 |
| PIPE-011 | Local tone mapping and global curve | P0 | 2 |
| PIPE-012 | Look stage with 3D LUT and per-hue controls | P0 | 2 |
| PIPE-013 | MTF-aware detail stage with bounded overshoot | P0 | 2 |
| PIPE-014 | Lens correction stage | P1 | 3 |
| PIPE-015 | Super-resolution merge | P0 | 3 |
| PIPE-016 | Encoders: JPEG (Phase 1), Ultra HDR, HEIC or AVIF 10-bit and DNG (Phase 2) | P0 | 1 to 2 |
| PIPE-017 | Instant preview render | P0 | 2 |
| PIPE-018 | Inspector hooks: stage outputs, timings and histograms | P1 | 2 |
| PIPE-019 | YUV fallback path, only if Gate B fails | P1 | 1 to 2 |
| PIPE-020 | Determinism tests: CPU golden outputs and GPU tolerance tests | P0 | 1 onward |
| PIPE-021 | Re-develop: render again from stored merged RAW with another profile | P1 | 2 |
| PIPE-022 | Bounded-memory tiling | P0 | 2 |
| PIPE-023 | Model stage interface with CPU fallback for ML stages | P1 | 2 |

### 8.6 Phase 1 minimal pipeline

Phase 1 runs a single-frame or simple-average path: pre-process, simple demosaic, AWB and color matrix, a global tone curve, and a JPEG or Ultra HDR encode. It exists to prove the end-to-end flow, the stage registry, the metadata, and the golden-test setup, so Phase 2 can deepen stages without changing interfaces.

## 9. Color science, looks and LUTs

Color is built in layers: a measured, device-specific base (sensor to a standard color space), then a rendering layer that gives the Camphore default look, then optional looks the user picks. The base layer makes lenses agree. The rendering and look layers make the result pleasing.

### 9.1 Color architecture

| Layer | Content | Source |
| --- | --- | --- |
| Sensor to XYZ | Camera RGB to XYZ (D50) using two-illuminant matrices, interpolated by estimated color temperature, per lens | Device pack, refined by chart calibration (section 18) |
| Working space | Linear Rec.2020 RGB in float16 | Fixed |
| Scene rendering | Exposure normalization, tone mapping, hue and saturation rendering, skin protection | Profile |
| Look | 3D LUT with intensity, per-hue and tone offsets | Profile or look file |
| Output | Display P3 by default. sRGB option. Ultra HDR gain map for HDR displays. | Settings |

### 9.2 Reaching an iPhone-like color look

The aim is a similar appearance, not copied processing. Target characteristics, to be confirmed by side-by-side reference captures in Phase 2:

- Neutral to slightly warm white balance in mixed light.
- Natural saturation, with smooth rolloff instead of neon greens and cyan skies.
- Skin tones that stay consistent between scenes and lenses.
- Smooth highlight roll-off and shadows that keep depth without looking crushed.
- Moderate local contrast that does not create halos.

**Look-fit workflow** (`tools/look-fit`):

1. Capture the same scenes and a color chart with the reference phone and with Camphore’s neutral profile. These reference images stay on the tuner’s machine and are never shipped.
2. Fit white balance bias, then a 3x3 matrix and a tone curve by minimizing color difference on the chart and on matched scene patches.
3. Fit a residual 3D LUT under smoothness regularization so it cannot introduce banding or hue twists.
4. Review on a calibrated display and in blind comparisons. Adjust by hand.
5. Save the result as an original Camphore look with its own name.

### 9.3 Looks (color profiles)

A look is a data file: a 3D LUT plus parameters. It is applied in the render (stage 8), not as a filter afterward, and it can be switched per shot or at re-develop time.

| Field | Meaning |
| --- | --- |
| `id`, `name`, `description` | Identity. Names MUST NOT include third-party trademarks or imply endorsement. |
| `lut` | 33-point `.cube` file (17 or 65 also accepted) |
| `shaper` | Optional 1D pre-LUT for better precision in shadows |
| `inputSpace` | Display-referred, Display P3 primaries with sRGB transfer (the default authoring contract) |
| `hue`, `saturation`, `lightness` | Optional per-hue adjustments in a perceptual space |
| `tone` | Contrast and shadow or highlight offsets applied with the look |
| `skinProtection` | Strength of skin hue and chroma limits |
| `intensity` | Default blend, 0 to 1. The user can change it. |
| `monochrome` | Optional channel mixer for black-and-white looks |

**Built-in looks (original names):** Natural (default), Vivid, Warm Classic, Cool Cinema, Film Muted, Soft Portrait, Landscape, Mono Soft, Mono Contrast. Each ships with a short description and a reference preview image.

**User LUTs:** users can import `.cube` files. The importer validates size and domain, documents the assumed input space, and refuses files beyond a size limit.

**Viewfinder:** the viewfinder applies the active look with the same LUT shader, so what the user sees matches the result in tone and color. It uses an approximate tone mapping for speed.

### 9.4 Skin tone and consistency

- Skin regions are found with face detection and a skin-likelihood mask in a perceptual color space.
- Hue shift and chroma change inside the mask are bounded, whatever the look says.
- A published skin-tone scale (such as the Monk Skin Tone scale) is used to build a test chart set. Every release is tested for hue shift and lightness error across the scale.
- The same scene on two lenses or two shots seconds apart MUST produce the same colors within the tolerance in section 11.

### 9.5 HDR output

- The base image is SDR in Display P3. The gain map is the log ratio between an extended-range rendition and the SDR rendition, encoded per the Ultra HDR format.
- The default maximum boost is a profile parameter. The initial value is about two stops and is tuned in Phase 2 on the device display.
- Where the platform supports it, 10-bit HEIC or AVIF is offered as an alternative HDR output.

### 9.6 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| COL-001 | Per-lens two-illuminant color matrices from the device pack | P0 | 1 |
| COL-002 | Working and output color spaces as in 9.1 | P0 | 1 |
| COL-003 | Look stage: 3D LUT, shaper, intensity | P0 | 2 |
| COL-004 | At least eight built-in original looks, including two monochrome | P1 | 2 |
| COL-005 | Skin-tone protection bounded by mask | P0 | 2 |
| COL-006 | Per-hue hue, saturation and lightness controls | P1 | 2 |
| COL-007 | Import `.cube` LUTs with validation | P1 | 2 |
| COL-008 | Viewfinder look preview using the same LUT shader | P0 | 2 |
| COL-009 | Ultra HDR gain-map generation tuned for the device display | P0 | 2 |
| COL-010 | `tools/look-fit` for fitting looks to reference captures | P1 | 2 |
| COL-011 | Cross-lens and cross-scene color consistency check tool | P0 | 3 |
| COL-012 | Skin-tone chart test suite in CI | P1 | 2 |

## 10. Control loops: exposure, white balance, focus

Camphore owns auto exposure and auto white balance when the device allows manual sensor control (assumption A6). This is what makes exposure transitions smooth and color match across lenses. Focus stays with the HAL’s phase-detect autofocus, with Camphore adding regions, tracking and continuity.

All controllers live in the Rust core, run on a fixed update tick from analysis-stream statistics, and can be replayed offline from recorded statistics.

### 10.1 Scene analyzer

Runs on the analysis stream and outputs a `SceneState` used by controllers, the burst planner and the UI.

- Brightness statistics: luma histogram, highlight and shadow percentiles, region weights.
- Subject detection: faces, eyes, people, animals (small on-device model, Phase 2 classical plus a light model).
- Scene class: low light, backlit, high dynamic range, text or document, portrait, landscape. Classes have hysteresis so UI indicators do not flicker.
- Motion estimate: gyro plus optical-flow measure, used for the motion-blur budget.
- Tripod detection: gyro near zero for a set time.

### 10.2 Auto exposure

**Metering.** Weighted average of the luma histogram with center, face and detected-subject weights, plus a highlight guard. The target is a mid-tone level for general scenes, a face-luma target when a face is present, and the highlight percentile must stay below a clipping limit.

**Exposure program.** A motion-aware program line decides how to split a required exposure between exposure time, ISO and, in the capture plan, frame count.

1. Prefer low ISO until the motion-blur budget (from gyro and scene motion) is reached.
2. Raise ISO next, up to the profile’s ISO limit.
3. Beyond that, the scene is low light: stack more frames (night mode) instead of raising ISO further.

**Smooth transitions.** The controller works in the log-exposure (EV) domain.

- A deadband (initially 0.15 EV) prevents hunting.
- The target is filtered by a critically damped response with a slew-rate limit (initially a few tenths of an EV per second for small changes).
- Larger scene changes, such as walking from a dark room into sunlight, use a faster but still eased path with separate parameters for darker-to-brighter and brighter-to-darker.
- Defaults aim for no visible pumping and no overshoot above about 0.3 EV. Final values are tuned on a light-box test rig in Phase 2.

**Flicker safety.** Exposure times are quantized to the mains flicker period where possible (50 Hz and 60 Hz). The app uses the device’s antibanding setting and detects flicker in the analysis stream to choose between them.

**Preview versus capture.** Preview exposure is limited by frame duration. The viewfinder shader simulates the final exposure so brightness in the viewfinder matches the result.

**Fallback.** If manual sensor control is not honored, the controller drives the HAL’s AE using exposure compensation, AE regions and AE lock, and applies the smoothing in the compensation value.

### 10.3 Auto white balance

The controller estimates the scene illuminant, then outputs one decision shared by all lenses.

- **Estimate:** a statistical estimator on RAW or analysis statistics, constrained to the device’s illuminant gamut and a daylight and Planckian locus prior from the device pack. Skin and neutral-surface cues help in scenes dominated by one color.
- **Camera-independent decision:** the result is stored as correlated color temperature and tint (a chromaticity), not as per-lens gains. Each lens converts that chromaticity to gains using its own matrices. This is what prevents color shift between lenses.
- **Temporal behavior:** smoothing in mired space, a deadband, a speed limit, scene-change detection, and a lock at shutter press.
- **Manual:** Pro mode provides temperature and tint, presets, and gray-card sampling.
- **Mixed light:** a single global white balance in v1.0. Spatially varying white balance is a P2 item.
- **Fallback:** if the HAL’s AWB must be used, the color correction transform from the result metadata is applied in the pipeline, and cross-lens consistency uses calibrated offsets from the device pack.

### 10.4 Autofocus

- Continuous picture focus from the HAL, with Camphore setting regions from subject detection and tap-to-focus.
- Tap to focus and meter, focus and exposure lock, face and eye priority, subject tracking.
- Focus distance carries over across lens switches using calibration of focus distance mapping per lens.
- Manual focus in Pro mode with calibrated distance marks, peaking and a magnifier.
- AF assist through torch or screen illumination in low light.

### 10.5 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| CTL-001 | Deterministic controller framework driven by recorded statistics | P0 | 1 |
| CTL-002 | AE controller with manual-sensor backend, and HAL-assisted backend as fallback | P0 | 2 |
| CTL-003 | Smooth exposure transitions (log domain, deadband, slew limit, asymmetric speeds) | P0 | 2 |
| CTL-004 | Flicker-safe exposure quantization | P0 | 2 |
| CTL-005 | Motion-aware exposure program | P0 | 2 |
| CTL-006 | AWB controller with illuminant prior and camera-independent chromaticity output | P0 | 2 |
| CTL-007 | AWB temporal smoothing, scene-change handling and shutter lock | P0 | 2 |
| CTL-008 | AF regions, tap to focus, lock, face and subject priority | P0 | 2 |
| CTL-009 | Scene analyzer with hysteresis | P0 | 2 |
| CTL-010 | Manual controls mapped to device ranges, with calibrated focus marks | P0 | 2 |
| CTL-011 | Exposure, white balance and focus continuity across lens switches | P0 | 3 |
| CTL-012 | Viewfinder exposure simulation | P1 | 2 |
| CTL-013 | Replay tool: record statistics and gyro, run controllers offline | P1 | 2 |
| CTL-014 | Spatially varying white balance for mixed light | P2 | 6 |

**Acceptance (Phase 2):** on a light-box rig, stepping scene luminance by 3 EV in either direction settles to within 0.3 EV of target with no visible pumping or flash in the viewfinder, and the same scene shot ten times in a row has a color difference between frames below the tolerance in section 11.

## 11. Multi-lens and zoom

The user sees one continuous zoom range. Behind it, Camphore chooses a lens, keeps exposure and color matched, and hides the handoff. How much of this is achievable depends on Gate A (section 5.2), so the design has three backends behind one interface.

### 11.1 Zoom model

- One **virtual zoom ratio** is shown to the user, continuous across lenses. Lens markers (for example 0.6x, 1x, 3x) are shortcuts.
- Lens equivalents for the OnePlus 13 are about 0.6x (ultrawide), 1x (main) and 3x (telephoto) *(assumption, verify in Phase 0)*.
- Between native ratios the active lens is cropped. Past the longest lens, digital zoom with super-resolution takes over, with a visible quality note beyond a device-pack limit.
- Switch points are not fixed at native ratios. They come from a quality-aware policy (11.5).

### 11.2 Backends

| Backend | Used when | How switching works | Limits |
| --- | --- | --- | --- |
| **L: logical camera** | Gate A-logical | The HAL switches physical cameras as zoom ratio changes. Camphore tracks the active physical ID from result metadata and compensates exposure and white balance per lens. | Switch timing and crop are the HAL’s. Brightness and color can step for one or two frames. Camphore hides this with viewfinder and render compensation. |
| **P: physical streams** | Gate A-full | Camphore runs the target lens before it is needed (pre-warm), matches exposure and white balance, aligns geometry with calibrated warps, and blends over a few frames. | Needs two physical streams at once (assumption A3). Higher power during pre-warm. |
| **M: main camera only** | Gate A-main-only | No lens switching. Zoom is crop plus super-resolution on the main lens. A lens picker is shown only if lenses can be opened one at a time, with a masked transition. | The multi-lens requirements are marked not achievable on this device. |

The lens manager exposes one interface to the rest of the app: `set_zoom(ratio)`, `active_lens()`, `transition_state()`.

### 11.3 Seamless transition targets

These are initial targets, validated on a rig in Phase 3.

| Aspect | Target at a lens switch |
| --- | --- |
| Field-of-view jump | No visible jump. Residual misalignment of distant scene content at most 0.5% of the frame width after warp (backend P). |
| Exposure step | Median difference at most 0.1 EV, worst case 0.2 EV |
| Color step | Median color difference (CIEDE2000) at most 2 on a standard chart, 95th percentile at most 4 |
| Preview frame drops | None, at the display’s refresh rate |
| Switch latency | At most two frames from decision to stable output (pre-warmed) |
| Focus | Target lens is focused at the same distance before the switch is shown |

### 11.4 Cross-lens calibration data (device pack)

Per lens: field of view, principal point, distortion model, homography to the main lens as a function of focus distance, vignetting, photometric ratio to the main lens (aperture and sensor response), color matrices, noise profile, blur (point spread or MTF), focus distance mapping, minimum focus distance, stream timing offset, and OIS behavior. Section 18 describes how this data is captured.

### 11.5 Quality-aware lens selection

The policy chooses the lens that gives the best expected image for the zoom ratio, using light level, subject distance and each lens’s minimum focus distance.

- In low light, stay on the main lens (bigger sensor, brighter lens) longer before handing off to the telephoto.
- If the subject is closer than the telephoto’s minimum focus distance, stay on the main lens with a crop.
- Hysteresis around each switch point prevents flapping when the user holds zoom near it.
- The policy is a small table in the device pack that tuners can edit.

### 11.6 Super-resolution zoom

Under zoom, natural hand shake provides sub-pixel shifts between burst frames. The merge places samples onto a denser grid with kernel regression instead of upsampling a single frame (stage 4, PIPE-015). The output size is fixed (initially 12 MP, with a high-resolution option). There is no generative upscaling. Zoom levels beyond the device-pack limit are labeled digital.

### 11.7 Zoom interaction

Pinch zoom, lens chips, a zoom dial and animated zoom with easing to a tapped marker. Haptic ticks at lens points. The zoom animation is continuous in virtual zoom ratio, independent of which lens is active. Details in section 15.

### 11.8 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| LENS-001 | Multi-lens model in the device-pack schema | P0 | 1 |
| LENS-002 | Backend L (logical camera) with active-lens tracking and per-lens compensation | P0 | 3 |
| LENS-003 | Backend P (physical streams) with pre-warm and handoff scheduler, only if Gate A-full | P0 (conditional) | 3 |
| LENS-004 | Backend M (main only) with crop and super-resolution zoom | P0 | 3 |
| LENS-005 | Shared AE and AWB across lenses using photometric ratios and chromaticity decisions | P0 | 3 |
| LENS-006 | Geometric alignment warp from calibration | P0 (conditional on P) | 3 |
| LENS-007 | Blend over a few frames at the handoff | P0 (conditional on P) | 3 |
| LENS-008 | Quality-aware lens selection with hysteresis | P0 | 3 |
| LENS-009 | Focus distance handoff | P0 | 3 |
| LENS-010 | Zoom UI: pinch, chips, dial, easing, haptics | P0 | 3 |
| LENS-011 | Super-resolution zoom integration | P0 | 3 |
| LENS-012 | Per-lens denoise and detail parameters | P1 | 3 |
| LENS-013 | Cross-lens consistency rig, scripts and report | P0 | 3 |
| LENS-014 | Depth-aware warp for near subjects | P2 | 6 |

**Acceptance (Phase 3):** the consistency report on the test rig meets the targets in 11.3 for the backend chosen by Gate A, a recorded zoom sweep from the widest to the longest lens shows no visible jump, and each unmet target is listed with a reason.

## 12. Portrait and selfie

Portrait mode separates the subject with a high-quality matte, estimates depth, and renders bokeh that looks like a real lens, with soft hair edges and no cut-out look. Selfie mode is a full pipeline of its own for the front camera, with HDR, face-aware tone and a natural skin rendering. Both start in Phase 4, after the core pipeline and lenses are stable.

### 12.1 Portrait pipeline

1. **Subject detection and segmentation.** A segmentation model finds people, pets and foreground objects.
2. **Hair-detail matting.** A trimap-free matting network runs at mid resolution on a band around the subject boundary. A guided-filter refinement brings the matte to full resolution. The foreground color is re-estimated near the edge so hair does not carry background color.
3. **Depth.** A monocular depth network gives relative depth. It is anchored to metric depth with the autofocus distance of the subject and, with backend P, an optional stereo cue between lenses. The matte is used as a prior so the subject sits on one depth plane.
4. **Bokeh rendering.** Depth-aware gather blur at several scales in linear light. Bright highlights are boosted before blur and restored after so they form soft disks. Occlusion-aware sampling stops foreground color from leaking into the background. Aperture shape (circle and blade-count options) and strength are parameters.
5. **Edge compositing.** The matte alpha blends sharp foreground hair into the blurred background. No hard mask edge.
6. **Skin rendering.** The natural rendering from section 9 applies. Smoothing is off by default. An optional gentle softening slider may be added and stays under the user’s control.

**After-capture adjustment.** The depth map, matte and subject distance are stored next to the merged RAW. The user can change the focus point and aperture later in the viewer, which re-renders the portrait. Export to a depth-aware file format is a P2 item.

**Low-confidence handling.** If matte or depth confidence is low (glass, mirrors, cluttered or very similar backgrounds), Camphore reduces blur near uncertain edges or applies a milder effect. It never outputs a visibly broken cut-out. A diagnostic is stored for the inspector.

**Lens choice.** Each device pack lists preferred portrait lenses and zoom ratios (for example the main lens cropped to about 2x and the telephoto at about 3x). The camera suggests the best one for the subject distance.

**Model policy.** Candidate models are chosen on quality, speed on the device’s NPU or GPU, and a permissive license (Apache-2.0, MIT or similar). The license of every model is recorded in `docs/models.md`. Candidates are evaluated in Phase 4 before any is adopted.

### 12.2 Selfie pipeline

- **Capture:** the front camera uses a burst with multi-exposure HDR and, if RAW is available on it (assumption A4), the same RAW pipeline. If not, the YUV fallback path (section 8.4) is used.
- **Face-aware tone:** exposure and tone mapping weight the face, with skin protection from section 9.4. Backlit faces are lifted without blowing the background.
- **Screen flash:** the display brightens with a selectable tint in low light, with metering that accounts for the added light.
- **Night selfie:** stacked frames with stronger motion tolerance, since there is no tripod.
- **Options:** preview and output mirroring (output not mirrored by default), a group-selfie wider crop where the lens allows, and correction of face stretch near the edges of wide fields of view.
- **Portrait on the front camera:** the same segmentation, matting and bokeh path as the rear camera, using monocular depth only.
- **Consistency:** skin color matches the rear camera’s rendering under the same light.

### 12.3 Quality and performance targets

| Area | Target, to be validated in Phase 4 |
| --- | --- |
| Hair edges | Fine strands against a bright background are retained as semi-transparent edges in a blind review of at least 30 portraits |
| Failure rate | Visible cut-out or halo artifacts in no more than 5% of test portraits, all with a graceful fallback |
| Segmentation latency | Runs in the analysis stream within the frame budget on the NPU or GPU |
| Final portrait render | Completes in the background within the budget in section 19 |

### 12.4 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| PORT-001 | Subject segmentation | P0 | 4 |
| PORT-002 | Hair-detail matting with guided full-resolution refinement and foreground color estimation | P0 | 4 |
| PORT-003 | Depth estimation anchored to subject distance | P0 | 4 |
| PORT-004 | Bokeh renderer: gather blur, highlight handling, occlusion-aware | P0 | 4 |
| PORT-005 | Aperture and focus-point adjustment at capture and after capture | P0 | 4 |
| PORT-006 | Depth and matte sidecar, and re-render from it | P1 | 4 |
| PORT-007 | Low-confidence fallback behavior | P0 | 4 |
| PORT-008 | Portrait lens preference and distance guidance | P0 | 4 |
| PORT-009 | Stereo disparity cue when physical streams are available | P2 | 6 |
| PORT-010 | Depth-aware file export | P2 | 6 |
| SELF-001 | Front camera pipeline with HDR bursts | P0 | 4 |
| SELF-002 | Face-aware tone mapping with skin protection | P0 | 4 |
| SELF-003 | Screen flash | P0 | 4 |
| SELF-004 | Night selfie | P0 | 4 |
| SELF-005 | Mirror options and group-selfie crop | P1 | 4 |
| SELF-006 | Face edge-stretch correction | P1 | 4 |
| SELF-007 | Portrait mode on the front camera | P1 | 4 |

## 13. Pro mode, RAW and outputs

Pro mode gives full manual control and RAW output. The default photo mode shows none of it. Everything here is also reachable as profile parameters, so a Pro setup can be saved and shared.

### 13.1 Pro mode controls

| Control | Behavior |
| --- | --- |
| ISO, shutter speed | Manual, with auto-assist modes: shutter priority, ISO priority, full auto with exposure compensation. Ranges come from the device. |
| Exposure compensation | In auto and assist modes, in third-stop steps |
| White balance | Temperature and tint, presets, gray-card sampling |
| Focus | Auto, tap, or manual with calibrated distance marks, peaking and magnifier |
| Zoom and lens | Lens chips and zoom dial, with a fixed-lens option that disables switching |
| Resolution | 12 MP default, 50 MP where available |
| Format | JPEG, Ultra HDR JPEG, HEIC, plus DNG options |
| Look and intensity | Pick a look or turn it off |
| Stacking | Auto, off, or fixed frame count |
| Metering | Matrix, center, spot |
| Drive | Single, timer, bracketing, intervalometer |
| Pipeline panel | Switch stages on or off and edit key parameters, linked to the tuning editor (section 17) |

**Aids:** live histogram (luma and RGB), clipping warnings, zebras, focus peaking, magnifier, level and horizon, grid overlays, and an exposure simulation of the final image. Waveform and false color are P2.

**Bypass processing:** a mode that outputs a plain, minimally processed render for comparison and debugging.

**Pro presets:** save and recall named control sets.

### 13.2 RAW and DNG outputs

| Output | Contents | Notes |
| --- | --- | --- |
| Single-frame RAW DNG | One unprocessed sensor frame with full DNG metadata: color matrices and illuminants, forward matrices, black and white level, noise profile, CFA layout, lens shading gain maps, orientation, crop | Opens as the sensor saw it |
| Merged Bayer DNG (default RAW) | The stage 3 result: aligned and merged linear Bayer data at higher precision, shading already applied, noise profile rescaled for the merge | Best compatibility with raw editors, which demosaic it themselves |
| LinearRaw DNG | The merged result demosaiced to linear RGB, tone-neutral | Larger files. Offered for editors that prefer it. |
| Processed plus DNG pair | Finished image and merged DNG sharing a base name | Common in Pro mode |

DNG files use lossless compression to save space. Output is validated with Adobe’s `dng_validate` and read back with LibRaw in CI (PRO-007), and opened manually in common editors before each release.

### 13.3 Image formats and metadata

- **Formats:** JPEG, Ultra HDR JPEG, HEIC (8-bit and, where the platform encoder supports it, 10-bit; verified by A10). AVIF is a P2 item through a bundled encoder.
- **Color:** Display P3 by default, sRGB option, with an embedded profile.
- **Metadata:** EXIF (exposure, lens, focal length equivalents), optional location, optional author and copyright text. XMP records the Camphore version, device pack version and the profile and look used, so a render can be reproduced. A setting removes location and other private metadata.
- **Storage:** MediaStore, in a `Camphore` album. DNG files share the base name of their processed image. The naming pattern is a setting.

### 13.4 Viewer and re-develop

- A minimal viewer for Camphore photos: zoom and pan, histogram, metadata, and stage inspector access.
- **Negatives store.** The merged RAW and metadata for recent photos are kept in app storage as a “negative”. A setting controls retention: off, last N shots, or until storage reaches a limit. A photo can be pinned.
- **Re-develop.** Choose another look, profile or parameters. Camphore renders a new version from the negative without recapturing. Originals stay. Versions are listed per photo. Portrait photos also keep depth and matte.

### 13.5 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| PRO-001 | Manual controls mapped to device ranges, with auto-assist modes | P0 | 2 |
| PRO-002 | Histogram, peaking, magnifier, level and grid | P0 | 2 |
| PRO-003 | Zebras and clipping warnings | P1 | 2 |
| PRO-004 | Single-frame RAW DNG with full metadata | P0 | 2 |
| PRO-005 | Merged Bayer DNG with corrected noise profile | P0 | 2 |
| PRO-006 | LinearRaw DNG | P1 | 3 |
| PRO-007 | DNG validation in CI with `dng_validate` and LibRaw | P0 | 2 |
| PRO-008 | Processed plus DNG pair and naming pattern setting | P0 | 2 |
| PRO-009 | Formats: JPEG, Ultra HDR, HEIC | P0 | 2 |
| PRO-010 | EXIF and XMP metadata with profile and device-pack IDs, and a privacy setting | P0 | 1 |
| PRO-011 | Resolution option: 12 MP and 50 MP | P1 | 3 |
| PRO-012 | Bracketing, timer and intervalometer | P1 | 3 |
| PRO-013 | Pro presets | P1 | 2 |
| PRO-014 | Bypass processing mode | P1 | 2 |
| PRO-015 | Negatives store with retention settings | P1 | 2 |
| PRO-016 | Re-develop with versions | P1 | 2 |
| PRO-017 | Minimal viewer | P0 | 2 |
| PRO-018 | Motion photo (a short clip around the shutter) | P2 | 6 |
| PRO-019 | Waveform and false color | P2 | 6 |
| PRO-020 | AVIF output | P2 | 6 |

## 14. Video

Video is the part of the vision with the most limits. The camera HAL controls the sensor-to-video path, and a RAW video pipeline is not practical. Camphore instead processes the 10-bit video stream on the GPU: color, tone, looks, temporal denoise and optional custom stabilization. The goal is a similar look and feel to the best phone video (clean HDR, natural color, stable footage), not an exact copy. Phase 5 scope is finalized after Gate C (section 5.2).

### 14.1 Capture configuration

| Item | Plan |
| --- | --- |
| Resolutions and rates | 1080p and 4K at 24, 30 and 60 fps, higher rates where the camera allows. Slow motion where high-speed sessions are available. |
| Dynamic range | 8-bit SDR, and 10-bit HLG with HEVC where the device exposes a 10-bit dynamic range profile (A11) |
| Streams | Video stream (video-record stream use case) and preview |
| Processing path | Camera, then GPU processing, then the encoder’s input surface, with correct color tagging (BT.2020 with HLG for HDR) |
| Fallback path | Camera straight to the encoder with HAL processing, if GPU processing cannot hold the frame rate. Looks then apply to the preview only, and the UI says so. |
| Audio | AAC stereo with microphone selection |
| Container | MP4 |

The GPU path with 10-bit buffers, color tags and encoder surfaces is the main technical risk of this section. Phase 0 includes a spike that records 10 minutes of 4K30 HLG through a GPU pass-through.

### 14.2 Video processing stages

1. **Linearize** the stream by its transfer function into the working space.
2. **Temporal denoise:** motion-compensated recursive filtering with strength driven by per-frame ISO and exposure. Chroma gets more spatial denoise than luma. This reduces night noise a lot, but cannot remove it entirely in very dark scenes, and the app does not claim to.
3. **Color and tone:** the same matrices, tone rendering, skin protection and looks as stills (sections 8 and 9), with per-frame temporal smoothing so brightness and color do not pump.
4. **Detail:** gentler MTF-aware restoration than for stills.
5. **Stabilization** (14.3).
6. **Encode** HEVC (HLG10 or SDR) or H.264, with bitrate presets.

Dolby Vision and proprietary HDR formats are out of scope.

### 14.3 Stabilization

| Mode | How it works | Use |
| --- | --- | --- |
| Standard | OIS on, and the HAL’s video or preview stabilization if offered | Default until Camphore EIS beats it in measured tests |
| Camphore EIS | Gyro-based camera path smoothing with lookahead, rolling-shutter correction from the sensor skew, and OIS sample data to avoid compensating twice. A crop margin gives the room. | Opt-in. Becomes default only if it wins the benchmark. |
| Locked or action | Stronger smoothing and a larger crop | Walking and sports |

Gyro and frame timestamps are aligned using the sensor timestamp source. Without OIS sample data, Camphore EIS runs as a residual stabilizer (it measures remaining motion from the image) or is disabled while OIS is on.

**Benchmark:** walking, panning and handheld-static clips recorded on a rig against the HAL’s own stabilization. Metrics are residual low-frequency and high-frequency motion energy and visible warp artifacts. This resolves risk R6.

### 14.4 Exposure, white balance and focus in video

- Video AE uses its own, slower smoothing, a shutter near twice the frame time where light allows, and flicker-safe exposure.
- AWB follows the same camera-independent chromaticity decision, with slower smoothing.
- Focus uses the HAL’s continuous video autofocus, tap to focus, and smooth transitions. Focus pulling is a P2 item.
- Lens switching while recording uses the multi-lens backend from section 11 when it supports it, with a locked-lens option otherwise.

### 14.5 Night video

Longer exposure within the frame-rate limit, higher gain, temporal and chroma denoise, and AE biased toward preserving color over lifting shadows. A 24 fps option allows longer exposures. The app aims for lower noise than the HAL’s default, with no promise of noise-free footage.

### 14.6 Other video modes

Timelapse, slow motion where supported, hyperlapse (P2) and video portrait or cinematic bokeh (P2).

### 14.7 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| VID-001 | Video session: 1080p and 4K at 24, 30 and 60 fps, SDR | P0 | 5 |
| VID-002 | 10-bit HLG recording with HEVC, if A11 passes | P0 (conditional) | 5 |
| VID-003 | GPU processing path from camera to encoder with correct color tagging | P0 | 5 |
| VID-004 | Video AE and AWB profiles with slow smoothing and flicker safety | P0 | 5 |
| VID-005 | Temporal denoise | P0 | 5 |
| VID-006 | Looks in video | P0 | 5 |
| VID-007 | OIS on and HAL stabilization modes | P0 | 5 |
| VID-008 | Camphore EIS with gyro, OIS data and rolling-shutter correction | P1 | 5 |
| VID-009 | Night video profile | P0 | 5 |
| VID-010 | Lens switching during recording | P1 | 5 |
| VID-011 | Audio recording with microphone selection | P0 | 5 |
| VID-012 | Timelapse and slow motion | P1 | 5 |
| VID-013 | Video benchmarks: stability, noise, color, dropped frames | P0 | 5 |
| VID-014 | Thermal-aware processing: reduce processing cost before dropping frames | P0 | 5 |
| VID-015 | Bitrate and format settings | P0 | 5 |
| VID-016 | Hyperlapse | P2 | 6 |
| VID-017 | Video bokeh | P2 | 6 |
| VID-018 | Focus pulling | P2 | 6 |

**Acceptance (Phase 5):** a 10-minute 4K30 HLG recording with the processing path on finishes with no dropped frames and the temperature within the limit in section 19. The stabilization benchmark is recorded for the HAL mode and for Camphore EIS, and the default is chosen by the result.

## 15. UI and UX

The camera screen is simple, modern and calm, in the spirit of the best phone cameras. Point-and-shoot users see a viewfinder, a shutter and a few controls. Everything advanced lives in Pro mode and settings. Animation is a product feature: it is specified, budgeted and tested like any other.

### 15.1 Principles

- **Minimal chrome.** The viewfinder is full bleed. Controls are translucent and appear only when useful.
- **One-handed.** Primary controls sit in the thumb zone. Left-handed layout is available.
- **No modal interruptions** while shooting. State is shown with indicators, not dialogs.
- **Pro features only in Pro mode** and in settings. Photo mode has no technical controls.
- **Consistent motion.** One motion system drives every animation.
- **Feedback for every action:** haptics, a visual response within a frame, and a clear processing state.

### 15.2 Camera screen

| Area | Contents |
| --- | --- |
| Viewfinder | Full-bleed preview with the selected aspect ratio (4:3 default, 16:9, 1:1, full screen). Optional grid and level. |
| Top bar | Flash, timer, look indicator, night and tripod indicators, quick settings menu |
| Lens and zoom row | Lens chips (for example 0.6, 1, 3, 6), the current virtual zoom ratio, and a zoom dial on long press |
| Mode carousel | Photo, Portrait, Video, Pro, and a More sheet (document, astro, timelapse, and later modes). Night mode is automatic inside Photo. |
| Bottom row | Last-photo thumbnail with a processing ring, shutter button, camera flip |
| Focus and exposure | Tap to focus and meter, drag the sun handle for exposure compensation, long press to lock |

**Gestures:** pinch to zoom, swipe left or right to change mode, double-tap to flip cameras, volume key as shutter, half-press as focus where the device supports it.

**Pro mode** adds a control strip (ISO, shutter, EV, white balance, focus, resolution) adjusted by a dial or slider, with the histogram and aids from section 13.

### 15.3 Visual design

- Camera chrome is custom, dark and translucent. Settings, viewer and editors use Material 3.
- All colors, radii, blur strengths, spacing and motion curves are **design tokens** in one module, so a different design language can be applied later without touching screens.
- Icons use an open-licensed set. Typography uses the system font family.
- The camera screen is always dark. Other screens follow the system theme.

### 15.4 Motion and performance spec

- **Frame budget:** every animation holds the display refresh rate (up to 120 Hz, a budget of about 8.3 ms per frame). No allocations in animation paths.
- **Springs and easing:** shared spring specs for taps, sheets and transitions, with typical durations of 200 to 350 ms. The shutter has a short press scale, a haptic tick and a thumbnail fly-in.
- **Compose rules:** animation values are read in the layout or draw phase only. Nothing recomposes per frame. State used in animations is held in `Animatable` or lambdas.
- **Viewfinder isolation:** the viewfinder renders on its own surface (GL or Vulkan). Histogram, peaking, zebras, grids and the look preview are drawn there. Compose draws only lightweight overlays above it.
- **Mode and lens changes:** during session reconfiguration, the app shows the last frame with a smooth blur ramp, then reveals the new stream. The perceived switch takes under about 300 ms, and a lens switch with backend P has no visible interruption.
- **Frame pacing:** preview surfaces declare their frame rate. Camera frames are presented without extra copies.
- **Reduced motion:** the system animation setting is honored.
- **Jank gate in CI:** Macrobenchmark tests for startup, mode switch, zoom sweep and shutter. A regression above the threshold fails the build.

### 15.5 Feedback and states

- **Processing:** a ring around the thumbnail shows queued and running jobs. Tapping opens the viewer. The user can keep shooting.
- **Hold steady:** for long exposures, a ring around the shutter fills while frames are captured. A stable-hold hint appears if the phone is moving.
- **Night and tripod:** quiet indicators, not banners.
- **Thermal:** a subtle indicator when processing is being reduced, with an explanation in settings.
- **Untuned device:** a one-time notice that the device uses generic settings, with a link to the contribute guide.

### 15.6 System integration

- Handles `ACTION_IMAGE_CAPTURE`, `ACTION_VIDEO_CAPTURE` and the still-image camera intents, including the secure variants for the lock screen, returning the result quickly with default quality.
- App shortcuts for Selfie, Video and Pro. A Quick Settings tile.
- Can be chosen as the default camera app where the OS allows.

### 15.7 Settings

| Group | Examples |
| --- | --- |
| Output | Format, resolution, color space, aspect ratio, DNG, quality |
| Looks and profiles | Active look and intensity, import and export profiles, import LUTs |
| Pipeline (advanced) | Open the tuning editor, bypass, default stacking behavior |
| Capture | Grid, level, timer, shutter sound, volume key action, geotag |
| Storage | Album, naming, negatives retention |
| Privacy | Strip metadata, location off by default |
| Device | Device pack in use, version, capability report, probe export |
| Developer | Inspector, logs, performance overlay |

### 15.8 Pipeline inspector and tuning editor

Both are opened from the viewer and from the Pro mode pipeline panel.

- **Inspector:** the stage list for a shot, each with a thumbnail, its time, and a bypass toggle. A compare slider shows stage N against stage N minus one, the bypass render, or an imported reference image. Histograms and parameter values per stage.
- **Tuning editor:** parameters grouped by stage with sliders and numeric entry. Changes re-render the last shot at reduced resolution almost instantly, with a full render on demand. A/B snapshots, reset, undo and redo. **Export** saves the result as a profile (section 17).
- Contributors use the same screens to tune a device and to attach evidence to a pull request.

### 15.9 Accessibility

TalkBack labels for every control and indicator, touch targets of at least 48 dp, large-text support, sufficient contrast over any preview, haptic alternatives to sounds, and a left-handed layout.

### 15.10 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| UI-001 | Camera screen layout, gestures and aspect ratios | P0 | 1 |
| UI-002 | Design tokens module and theming | P0 | 1 |
| UI-003 | Motion system with shared specs | P0 | 1 |
| UI-004 | GPU viewfinder with overlays drawn on its surface | P0 | 1 |
| UI-005 | Shutter, thumbnail and processing ring | P0 | 1 |
| UI-006 | Onboarding, permission flow and device status notice | P0 | 1 |
| UI-007 | Basic settings | P0 | 1 |
| UI-008 | Tap to focus, EV handle, lock | P0 | 2 |
| UI-009 | Pro mode control strip and aids | P0 | 2 |
| UI-010 | Viewer and re-develop screens | P0 | 2 |
| UI-011 | Inspector and tuning editor | P0 | 2 |
| UI-012 | Capture intents and secure camera | P0 | 2 |
| UI-013 | Haptics | P1 | 2 |
| UI-014 | Accessibility requirements in 15.9 | P0 | 2 |
| UI-015 | Zoom chips, dial and animated zoom | P0 | 3 |
| UI-016 | Portrait and selfie UI (aperture slider, focus point) | P0 | 4 |
| UI-017 | Video UI and recording state | P0 | 5 |
| UI-018 | Macrobenchmark jank tests in CI | P0 | 1 onward |
| UI-019 | Left-handed, tablet and foldable layouts | P1 | 6 |
| UI-020 | App shortcuts and Quick Settings tile | P1 | 6 |

## 16. Device packs and modularity

A **device pack** is a folder of data that describes one phone model: how to recognize it, what its cameras can do, how each lens was measured, and how it should be tuned by default. Adding a device means adding a pack, not changing code. The core stays device-agnostic.

### 16.1 Pack structure

```
devices/oneplus-13/
  device.json          identity, status, schema and pack versions, maintainers
  capabilities.json    expected capability flags from the probe
  lenses/              main.json, ultrawide.json, telephoto.json, front.json
  calibration/
    color/<lens>.json      matrices per illuminant, CCT table
    noise/<lens>.json      noise model scaling by ISO and exposure
    shading/<lens>.json    shading maps, used only if metadata is missing
    geometry/<lens>.json   distortion model and homography table
    blur/<lens>.json       point spread or MTF data
    defects/<lens>.json    hot and defective pixel map
  policy/
    lens-selection.json    quality-aware switching table
    budgets.json           memory, burst length, thermal limits
    portrait.json          preferred portrait lenses
  profiles/            default.camprofile, night.camprofile and others
  quirks.json          declarative workarounds from a fixed vocabulary
  tests/expectations.json   expected metrics and performance budgets for CI
  README.md            calibration conditions, tools used, who calibrated
```

### 16.2 Matching

A pack matches on manufacturer, model, device and product strings (a list, so regional variants share a pack) plus a **camera fingerprint**: a hash of camera IDs, physical IDs, sensor sizes and active array sizes. If the model matches but the fingerprint does not, an OS update may have changed camera layout, so Camphore runs conservatively and says so. A device with no pack uses the generic pack. Packs may `extends` another pack (at most two levels) to share quirks and defaults across a family.

### 16.3 Capabilities and quirks

- **Capability flags** in the pack record what the probe found: physical streams, binned and maximum-resolution RAW, manual sensor control, OIS data, 10-bit video and so on. The runtime capability report always wins. If the pack says a feature exists and the device says no, the feature is off.
- **Quirks** are declarative workarounds chosen from a fixed, versioned vocabulary, for example dropping the first frames after a lens switch, capping RAW frame rate, or ignoring metering regions on one lens. A pack cannot contain code. A new kind of quirk needs a code change in the core.

### 16.4 Status levels

| Status | Meaning |
| --- | --- |
| `experimental` | Probe results and generic calibration only |
| `calibrated` | Color, noise, geometry and blur measured with the calibration wizard |
| `tuned` | Default profile reviewed against reference captures |
| `verified` | Passes the CI quality suite and has been checked on a real device by a maintainer |

The app shows the status in settings and in the untuned-device notice.

### 16.5 Versioning and delivery

- Schemas are semantically versioned. Older packs migrate on load through a migration table. Each pack declares its schema version and the minimum app version.
- Built-in packs ship inside the app package. All packs live in the repository.
- Users can import a **local pack** for testing. It is validated, marked unverified, stored privately, and used only if the user enables it. It is data only.
- A hosted pack and profile repository is a post-1.0 item.

### 16.6 Extension points

| Extension | Form | What a contributor provides |
| --- | --- | --- |
| Device | Data | A device pack, calibration evidence and a passing CI check |
| Look or profile | Data | A look or profile file with previews |
| Pipeline stage | Code | Rust `Stage` implementation, Halide or shader kernel, JSON Schema, golden tests |
| Lens backend | Code | A `LensBackend` implementation |
| Output encoder | Code | An `OutputEncoder` implementation |
| ML model | Data plus scripts | Model file, conversion script, model card, license and benchmark |
| Quirk type | Code | A new vocabulary entry with tests |

**Adding a device in six steps** (documented in `docs/adding-a-device.md`): run the probe; run the calibration wizard; generate a draft pack; run `camphore-cli verify-pack`; tune with the inspector; open a pull request with the evidence checklist.

### 16.7 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| DEV-001 | JSON Schemas for pack files, versioned | P0 | 1 |
| DEV-002 | Rust loader and validator, and `camphore-cli verify-pack` | P0 | 1 |
| DEV-003 | Matching by model strings and camera fingerprint, plus the generic pack | P0 | 1 |
| DEV-004 | OnePlus 13 pack: draft in Phase 1 (probe data), calibrated in Phase 3, verified in Phase 6 | P0 | 1, 3, 6 |
| DEV-005 | Pack inheritance with `extends` | P1 | 2 |
| DEV-006 | Quirk vocabulary and engine | P0 | 2 |
| DEV-007 | Schema migrations | P0 | 2 |
| DEV-008 | Pack status levels in the UI | P1 | 2 |
| DEV-009 | CI validation for submitted packs | P0 | 2 |
| DEV-010 | Local pack import, flagged unverified | P1 | 6 |
| DEV-011 | Contributor guide and extension-point documentation | P0 | 6 |

## 17. Tuning profiles: import and export

A **profile** holds every user-tunable pipeline parameter in a single shareable file. It is data only. A profile affects taste (tone, color rendering, detail, noise, stacking behavior). It never contains device calibration, which belongs to the device pack. That separation lets people share profiles safely and lets a profile made on one device be tried on another.

### 17.1 Layers

Parameters resolve in this order, with later layers overriding earlier ones. Objects merge by key. Arrays are replaced.

1. Built-in defaults for each stage
2. The device pack’s default profile
3. The user’s active profile (and per-mode profiles)
4. Per-shot overrides from Pro mode

### 17.2 File format

A shared profile is a `.camprofile` file, a ZIP archive containing:

| Entry | Required | Content |
| --- | --- | --- |
| `profile.json` | Yes | Metadata and parameters |
| `luts/*.cube` | No | LUTs referenced by the profile |
| `previews/*.jpg` | No | Up to six preview images, 2 MB in total |
| `README.md` | No | Notes from the author |

In the repository the same profile is stored unpacked as a folder, so diffs are readable. Example of `profile.json`:

```json
{
  "schema": "camphore.profile/1",
  "id": "natural-detail",
  "name": "Natural Detail",
  "author": "Example Author",
  "description": "Lower sharpening, fine grain kept, warm neutral rendering.",
  "license": "CC-BY-4.0",
  "targetDevices": ["oneplus-13"],
  "requires": { "appMin": "1.0.0" },
  "scope": "full",
  "modes": {
    "photo": {
      "pipeline": {
        "denoise": { "enabled": true, "params": { "lumaStrength": 0.25, "chromaStrength": 0.7, "grainRetention": 0.6 } },
        "detail":  { "enabled": true, "params": { "restoration": 0.5, "texture": 0.3, "haloLimit": 0.2 } },
        "tone":    { "enabled": true, "params": { "shadowLift": 0.35, "highlightRolloff": 0.6 } }
      },
      "look": { "ref": "natural", "intensity": 0.9 }
    }
  },
  "files": { "README.md": "sha256:..." }
}
```

Parameter ranges, defaults, units and descriptions for every stage are published as JSON Schemas in `schemas/stages/`. The tuning editor is generated from these schemas, so a new stage appears in the editor without UI work.

### 17.3 Validation and safety

- **Strict schema validation.** Unknown keys at the same major version are rejected. Unknown newer minor versions load with a warning. Values outside range are clamped and reported.
- **Archive safety.** Reject path traversal and symlinks, limit entry count and total size (20 MB), limit LUT size (up to 65 points), verify the SHA-256 hashes listed in `files`, and refuse any executable content.
- **No safety overrides.** A profile cannot disable never-lose-capture, thermal limits or hardware limits.
- **Compatibility warnings.** Applying a profile to a device not in `targetDevices` shows a warning but is allowed.
- **Provenance.** The import screen shows author, license, hash and an unverified-source label before the user accepts.
- **No network.** Profiles arrive as files or share intents. The app does not download them.

### 17.4 Profile library

List, preview, rename, duplicate, delete and favorite profiles. Set a default profile, and optionally a different one per mode (Photo, Night, Portrait, Selfie, Video). A diff view lists parameters that differ from the default. Export writes a `.camprofile` with previews generated from the user’s last shot, and a summary of what changed.

Photos record the profile ID and hash in XMP. The negatives store keeps a snapshot of the profile used, so re-develop and reproduction work even if the profile is later edited or deleted.

### 17.5 Built-in profiles

Camphore Default (per device, from the pack), Natural, Punchy, Low-Noise Night, Max Detail and Faithful (minimal processing). Names are original.

### 17.6 Community sharing in v1.0

Profiles are shared as files and through the repository’s `community-profiles/` folder. A pull request must include a schema pass, preview images, the device and app version tested, and a license. Community profiles are labeled as such. Maintainers do not guarantee their quality. A hosted catalog is a post-1.0 item.

### 17.7 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| TUNE-001 | Profile data model and JSON Schemas generated from Rust types | P0 | 1 |
| TUNE-002 | Per-stage parameter schemas with ranges, defaults, units and descriptions | P0 | 1 to 2 |
| TUNE-003 | Layered resolution as in 17.1 | P0 | 1 |
| TUNE-004 | `.camprofile` import and export with archive safety | P0 | 2 |
| TUNE-005 | Schema-driven tuning editor | P0 | 2 |
| TUNE-006 | Validation, clamping, size limits and hash checks | P0 | 2 |
| TUNE-007 | Profile library UI and per-mode defaults | P0 | 2 |
| TUNE-008 | Diff view and `camphore-cli profile diff` | P1 | 2 |
| TUNE-009 | Share intent and file type registration | P0 | 2 |
| TUNE-010 | Built-in profiles | P1 | 2 |
| TUNE-011 | Preview generation on export | P1 | 2 |
| TUNE-012 | Provenance display on import | P1 | 2 |
| TUNE-013 | Schema version migration | P0 | 2 |
| TUNE-014 | Community profile folder, CI check and contribution template | P1 | 6 |
| TUNE-015 | QR export for small profiles | P2 | 6 |

## 18. Calibration and tooling

Tuning by eye is not enough for consistent, repeatable results, and contributors cannot add devices without a measured process. This section defines the tools that turn a phone into a device pack, and the desktop tooling that lets everyone iterate without a phone in hand.

### 18.1 Tools

| Tool | Runs on | Purpose |
| --- | --- | --- |
| `tools/camera-probe` | Android | Phase 0 capability dump and stream tests (section 5.1). Output committed as JSON. |
| Calibration wizard | Android (Developer settings) | Guided capture of charts and scenes. Produces a calibration bundle. |
| `camphore-cli calib analyze` | Desktop | Turns a bundle into draft calibration files for a device pack |
| `camphore-cli` | Desktop | Render bursts with a profile and pack, validate packs and profiles, compare images, run golden tests |
| `tools/look-fit` | Desktop | Fit a look to reference captures (section 9.2) |
| `tools/bench` | Android and desktop | Stage timings, memory and thermal logging |
| `tools/replay` | Desktop | Replay recorded statistics through AE and AWB controllers |
| `tools/consistency-rig` | Desktop | Cross-lens and cross-shot color and exposure consistency report |

### 18.2 Calibration procedures

Each procedure lists what to capture, what is computed and where the result goes. Exact equipment is listed in `docs/calibration.md`. Typical needs: a 24-patch color chart, a light source of known color temperature, a flat uniform gray target, a slanted-edge resolution chart, a printed ChArUco or checkerboard board, a tripod or phone mount, and distance markers.

| Procedure | Capture | Computed | Output |
| --- | --- | --- | --- |
| Color | RAW of the color chart per lens under at least three lights (for example daylight, warm LED, cool white) | Color matrices per illuminant minimizing color difference, white points, CCT table for the illuminant prior | `color/<lens>.json` |
| Noise | Flat gray target at a range of ISO and exposure values, with pairs of frames | Noise variance against signal per ISO, comparison with the reported noise profile, noise power spectrum | `noise/<lens>.json` |
| Lens shading | Flat field per lens at several color temperatures and focus distances | Residual shading beyond the reported map | `shading/<lens>.json` |
| Geometry | Board at several distances and angles | Intrinsics, distortion, inter-lens homographies against focus distance | `geometry/<lens>.json` |
| Blur | Slanted-edge chart per lens, per zoom crop, at several ISO values | MTF curves and a blur model for the restoration stage | `blur/<lens>.json` |
| Defects | Dark frames and bright flats | Hot and defective pixel maps | `defects/<lens>.json` |
| Lens photometry | Same uniform light on each lens with matched exposure | Exposure ratio of each lens to the main lens | `lenses/<lens>.json` |
| Focus map | Targets at known distances | Mapping from reported focus distance to real distance | `lenses/<lens>.json` |
| Timing | Flashing light and shaking rig | Offset between lens streams, gyro-to-frame offset, rolling-shutter skew check | `lenses/<lens>.json` |
| Flicker | Mains-lit scene at 50 and 60 Hz settings | Which exposure quantization avoids banding | `quirks.json` |

### 18.3 Calibration wizard

The wizard shows each step with an example image and instructions, locks exposure and focus where the step needs it, and captures RAW sets automatically. It checks quality before accepting a capture (focus, exposure level, glare, stability from the gyro) and asks for a retake if needed. At the end it writes a `.camcal` bundle (DNG files plus metadata) that the user shares to a computer. The wizard is in Developer settings and also documents conditions (lights, charts, dates) in the bundle.

### 18.4 Desktop CLI

`camphore-cli` is stable and scriptable, with JSON output and meaningful exit codes. It uses the same Rust and Halide code as the app, so results match the phone within tolerance.

```
camphore-cli render <burst-dir|dng...> --profile <file> --device <pack> -o out.jpg [--stage-dump dir]
camphore-cli verify-pack <dir>
camphore-cli profile validate|diff|pack|unpack <file>
camphore-cli compare a.jpg b.jpg --metrics color,sharpness,noise
camphore-cli golden check|update
camphore-cli calib analyze <bundle> -o devices/<id>/calibration
camphore-cli bench <scenario>
```

### 18.5 Reference scene library

`testdata/` holds RAW bursts and metadata used for tuning and regression tests, stored with Git LFS and with a size budget. It includes bright outdoor scenes, backlit scenes, low light handheld, tripod night, moving subjects, text and signage at several zoom levels, portraits with fine hair, a skin-tone chart set, and chart captures. Images of people are included only with the subject’s written permission. Each scene has a license note.

### 18.6 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| CAL-001 | Probe app with JSON output | P0 | 0 |
| CAL-002 | `camphore-cli render` from DNG bursts, matching on-device output within tolerance | P0 | 1 |
| CAL-003 | `camphore-cli verify-pack` and profile validation | P0 | 1 |
| CAL-004 | Bench harness with stage timings and thermal logging | P0 | 1 |
| CAL-005 | Reference scene library started in Phase 0 and extended each phase | P0 | 0 onward |
| CAL-006 | Calibration wizard: color and noise steps | P0 | 2 |
| CAL-007 | Analyzer for color and noise | P0 | 2 |
| CAL-008 | Replay tool for controllers | P1 | 2 |
| CAL-009 | Wizard steps and analyzers for geometry, blur, photometry and timing | P0 | 3 |
| CAL-010 | Wizard steps and analyzers for shading, defects, focus map and flicker | P1 | 3 |
| CAL-011 | Consistency rig scripts and report | P0 | 3 |
| CAL-012 | Calibration guide with equipment list and photos | P0 | 6 |
| CAL-013 | Optional per-unit quick calibration (white point) | P2 | 6 |

## 19. Performance, thermal and power

Speed is a feature. The app has numeric budgets, measures them in CI and on a reference device, and degrades gracefully before it ever drops a shot or drops frames in the viewfinder.

### 19.1 Budgets

These are initial targets for the OnePlus 13. Phase 0 benchmarks (A12 to A14) confirm or adjust them. Final budgets are committed to `devices/oneplus-13/tests/expectations.json` and enforced by `tools/bench`.

| Metric | Target | Measured by |
| --- | --- | --- |
| Cold start to live viewfinder | 700 ms or less (warm start 300 ms or less) | Macrobenchmark |
| Shutter press to visual feedback | Within one display frame | Frame trace |
| Shutter press to job queued | 30 ms or less | Trace markers |
| Instant preview in the thumbnail | 400 ms or less after the burst completes | Trace markers |
| Full render, bright scene, 8 frames at 12 MP | 1.5 s or less in the background | `tools/bench` |
| Full render, low light, 15 frames at 12 MP | 4 s or less | `tools/bench` |
| Full render, 50 MP output | 6 s or less | `tools/bench` |
| Portrait extra render time | 2 s or less on top of the base render | `tools/bench` |
| Shot to shot | Next shot allowed immediately. Five shots in a row stay within the above render times. | Scripted capture |
| Job queue depth | 8 jobs, with a visible state when full | Unit tests |
| Viewfinder | No dropped frames, preview at the camera’s rate, AE and AWB updated every frame | Frame trace |
| Lens switch | Two frames or fewer to stable output | Frame trace |
| Mode switch | 300 ms or less perceived | Macrobenchmark |
| Ring buffer memory | 256 MB or less (pack can lower it) | Memory trace |
| Peak memory, 12 MP render | 1.5 GB or less | Memory trace |
| Peak memory, 50 MP render | 2.5 GB or less, tiled | Memory trace |
| Power in the viewfinder | Average within 20% of the stock camera over a 10-minute test | Battery stats |
| Base app size | 150 MB or less, with larger models delivered as data packs | Build report |

### 19.2 Optimization strategy

- Default to the binned RAW path. Use 50 MP only on request or when zoom needs it.
- Tile every stage. Fuse adjacent kernels where it saves memory traffic. Use float16 where verified safe.
- Zero-copy from the camera to the GPU. Avoid CPU readbacks and format conversions between stages. Preallocate buffer pools.
- GPU for the hot path (align, merge, demosaic, denoise, tone, LUT, detail). NEON for the CPU fallback and reference.
- Use performance hint sessions for worker threads and keep the UI and camera threads on high-priority cores.
- Profile with Perfetto trace markers in every stage and with the GPU vendor’s profiler.

### 19.3 Thermal policy

The app reads the platform thermal status and headroom. Behavior steps down before the system throttles hard.

| Thermal state | Behavior |
| --- | --- |
| Normal | Full features |
| Light | Shorten bursts, disable 50 MP, limit ML stages to the NPU |
| Moderate | Binned RAW only, reduced denoise tier, no optional stages, lower video processing cost |
| Severe | Capture only with the minimal pipeline. Heavy processing is queued until the phone cools. A subtle notice appears. |
| Critical | Stop recording and save the file. Show a clear message. |

### 19.4 Adaptive quality ladder

When time, memory or thermal limits are hit, the app reduces work in this order and records the reduction in the photo’s metadata:

1. Shorten the burst.
2. Drop to binned resolution.
3. Lower the denoise tier and skip ML stages.
4. Skip optional stages (for example extra local contrast).
5. Defer the job in the queue.

It never drops a capture, and it never skips a mandatory stage.

### 19.5 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| PERF-001 | Budgets stored in the repository and enforced by the bench harness | P0 | 1 |
| PERF-002 | Trace markers in every stage and in the capture flow | P0 | 1 |
| PERF-003 | Startup optimizations (baseline profiles, lazy initialization) | P0 | 1 |
| PERF-004 | Tiled processing with a memory bound (see PIPE-022) | P0 | 2 |
| PERF-005 | Thermal policy as in 19.3 | P0 | 2 |
| PERF-006 | Adaptive quality ladder | P0 | 2 |
| PERF-007 | Low-memory handling and trimming | P0 | 2 |
| PERF-008 | Performance hint sessions for worker threads | P1 | 2 |
| PERF-009 | Power test against the stock camera | P1 | 2 |
| PERF-010 | Nightly device benchmarks with regression alerts above 10% | P1 | 2 |
| PERF-011 | Sustained recording thermal tests | P0 | 5 |

## 20. Testing and quality

“Natural” and “consistent” are only meaningful if they can be measured. This section defines how code, image quality and performance are tested, and the gates a change must pass.

### 20.1 Test layers

| Layer | What it covers | Tools |
| --- | --- | --- |
| Unit and property tests | Numeric kernels, schedulers, parsers, controllers | `cargo test`, JUnit, property-based tests |
| Golden tests | CPU reference renders of the reference bursts against stored outputs, with metric tolerances (PSNR, SSIM, color difference) | `camphore-cli golden check` |
| Parity tests | GPU output against CPU output within a stated tolerance | Bench and test harness |
| Camera simulator | Replays recorded bursts through the capture interface, so the whole app runs end to end with no camera, in CI and on emulators | `FrameSink` replay |
| Instrumented UI tests | Capture flow, settings, import and export, intents | Compose test, Espresso |
| Performance tests | Startup, mode switch, zoom sweep, shutter, stage timings | Macrobenchmark, `tools/bench` |
| Fuzzing | Profile, device-pack, LUT and archive parsers | `cargo-fuzz` |
| Image-quality lab tests | Charts and rigs, metrics below | `camphore-cli compare`, analysis scripts |
| Blind comparisons | Human preference against stock and reference phones | `tools/ab-viewer` |

### 20.2 Image-quality metrics

Targets are initial and are revisited after the first measurements in Phase 2.

| Metric | Method | Initial target |
| --- | --- | --- |
| Color accuracy | Color chart under several lights, CIEDE2000 | Mean at most 3, skin patches at most 3 |
| White balance accuracy | Chroma error on neutral patches | Within a small bound set after Phase 2 measurement |
| Cross-lens and cross-shot consistency | Section 11.3 rig | Median at most 2, 95th percentile at most 4 |
| Sharpness | Slanted-edge MTF50 per lens at the center and corners | At or above the stock camera’s unsharpened measurement, with no regression between releases |
| Halo and overshoot | Edge overshoot on a slanted edge | At most 10% of the edge step |
| Noise | Visual noise measure and noise power spectrum at several ISO values | Fine, uniform spectrum. No low-frequency blotches. |
| Texture preservation | Dead-leaves chart texture MTF against noise level | No loss compared with the merge-only baseline beyond a set bound |
| Dynamic range | Step chart across exposures, plus an HDR scene set | Measured stops reported per release |
| Text rendering | Text charts and signage at 1x, 3x and 6x. OCR character error rate as a proxy, stroke straightness measure, and human review | Not worse than the stock camera on OCR, and passes human review |
| Banding and artifacts | Gradient charts, sky and wall scenes | No visible banding at normal viewing |
| Ghosting | A moving-subject scene set | Visible ghosting in at most 3% of scenes |
| Portrait | Matte error against hand-matted ground truth, and a hair-retention score | Targets in section 12.3 |
| Exposure transitions | Light-box protocol (section 10) | Within 0.3 EV, no pumping |
| Shutter lag | High-speed capture of a flashing light | The selected frame is at or before the press |

### 20.3 Blind comparison protocol

`tools/ab-viewer` is a local tool. It shows randomized, unlabeled pairs from Camphore and a reference (stock camera, iPhone, Pixel) at fit-to-screen and at 100% crop. At least 10 reviewers rate detail naturalness, color and overall preference across at least 30 scenes. It reports preference rates with confidence intervals. It runs before every beta and release.

### 20.4 ML quality checks

Every model has a model card (`ml/models/<name>/MODEL_CARD.md`) with its training data, license, intended use and failure cases. Models are tested against merged ground-truth stacks and text charts to detect invented structure. A model that creates detail not present in the merged data fails the gate.

### 20.5 Continuous integration

- **On every pull request:** build (Gradle and Cargo), formatting and lint (`ktlint`, `detekt`, `rustfmt`, `clippy`), unit and golden tests, schema validation of device packs and profiles, pack verification, parser fuzz smoke tests, native library alignment check for 16 KB pages, and dependency license and advisory checks (`cargo-deny`).
- **Nightly:** device benchmarks on a self-hosted runner with a connected phone, regression alerts above 10%, longer fuzz runs.
- **Release:** signed builds, release checklist, pre-launch report, reproducible build metadata for F-Droid.

### 20.6 Definition of done

A requirement is done when it has code, tests at the right layers, updated schemas and documentation, a budget entry if it affects speed or memory, inspector visibility if it is a stage, a changelog entry, and the acceptance criteria of its phase pass.

### 20.7 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| TEST-001 | CI pipeline for build, lint, unit and schema checks | P0 | 1 |
| TEST-002 | Golden test framework with metric tolerances | P0 | 1 |
| TEST-003 | Camera simulator that replays recorded bursts | P0 | 1 |
| TEST-004 | Native library 16 KB alignment check in CI | P0 | 1 |
| TEST-005 | Dependency license and advisory checks | P0 | 1 |
| TEST-006 | Fuzzing of parsers | P1 | 2 |
| TEST-007 | Image-quality lab protocol and chart metric tooling | P0 | 2 |
| TEST-008 | Text and OCR test set | P0 | 2 |
| TEST-009 | Ghosting test set | P0 | 2 |
| TEST-010 | Blind comparison tool and protocol | P1 | 2 |
| TEST-011 | Nightly device benchmark runner | P1 | 2 |
| TEST-012 | ML hallucination checks | P0 | 4 |
| TEST-013 | Video benchmarks | P0 | 5 |
| TEST-014 | Release checklist and pre-launch review | P0 | 6 |
| TEST-015 | Reproducible build metadata | P1 | 6 |

## 21. Privacy, security and Play Store compliance

Camphore is private by construction: it has no network permission and collects nothing. Shared files are treated as untrusted input. The Play Store rules that matter most are the ban on downloading executable code, the 16 KB page-size requirement, and the rules on brand names and impersonation.

### 21.1 Privacy

- **No network permission in v1.0.** The app does not declare `INTERNET`. There is no analytics, crash reporting service or advertising library. Large model files ship in the app or as Play data packs, which do not need the app to hold a network permission.
- **Local-only processing.** Face detection, segmentation and all models run on the device. Detection results are not stored beyond what a portrait needs for re-render.
- **Metadata.** Location is off by default. A setting strips location and other private metadata from outputs. XMP holds only Camphore, device-pack and profile identifiers.
- **Logs.** Kept locally and exported only by the user, with no image data or location in them.
- **Controls.** The user can delete all negatives and logs from settings.
- **Policy.** A short privacy policy states that no data is collected. Play requires it even for apps that collect nothing.

| Permission | Why | When requested |
| --- | --- | --- |
| `CAMERA` | Capture | First use |
| `RECORD_AUDIO` | Video sound | First video recording |
| `ACCESS_COARSE_LOCATION`, `ACCESS_FINE_LOCATION` | Optional geotagging | Only if the user turns geotagging on |
| `VIBRATE` | Haptics | Normal permission |
| `POST_NOTIFICATIONS` | Processing progress notification | Only when background processing needs it |
| Foreground service permission and type | Finish processing after the user leaves the app | Type chosen in Phase 1 (see PLAY-003) |

The viewer shows only photos Camphore created, which the app can read without media permissions. Other photos open through the system picker.

### 21.2 Security

- **Untrusted inputs:** profiles, device packs, LUTs, archives and imported images are parsed by hardened, fuzzed parsers. Archives are checked for path traversal, symlinks, size and decompression bombs. Nothing imported can execute.
- **Intents:** capture intents validate the caller’s output URI, use content URIs, and export only the components that must be exported.
- **Secure camera:** from the lock screen the app can read and write only its own storage until the device is unlocked.
- **Memory safety:** the core is Rust. `unsafe` code is kept small, documented and reviewed. Native code runs under sanitizers in CI and on the benchmark device.
- **Supply chain:** lockfiles, pinned versions, Gradle dependency verification, `cargo-deny`, an SBOM generated in CI, and signed releases.
- **Models:** model files are data, checked by hash when loaded, and never downloaded at runtime.
- **Disclosure:** `SECURITY.md` gives a contact and process for reporting vulnerabilities.

### 21.3 Play Store compliance checklist

| Area | Requirement | How Camphore meets it |
| --- | --- | --- |
| Target API | Target a recent Android API level as Play requires | Target the newest stable level and update each year |
| 16 KB pages | Native code must support 16 KB page sizes | NDK r28 or newer, aligned linker settings for Rust and Halide output, an alignment check in CI (TEST-004) |
| Executable code | Apps must not download executable code | Kernels, shaders and libraries ship in the app. Profiles, packs, LUTs and models are data. No dynamic loading of downloaded code. |
| Impersonation and IP | No misleading brand use | Original look names, no third-party logos or trademarks as product names, honest store listing without claims of identical results |
| Data safety | Declare data practices accurately | No data collected, no data shared, no network permission |
| Foreground service | Declared type and justification | Type chosen in Phase 1. The media processing type is the candidate for post-capture rendering. |
| Device features | Declare camera needs | Require a camera. RAW and other features are checked at runtime. |
| Closed testing | New personal developer accounts must run a closed test before production | The Phase 2 beta doubles as the closed test |
| App signing | Use Play App Signing | Upload key kept separate from the signing key |
| Content | Rating and user content rules | Everyone. Profiles are shared as files, not hosted in the app. |
| Sideloaded distribution | Platform developer verification for apps installed outside Play is being phased in | Check current requirements before the beta, and register if needed |

### 21.4 Build flavors and licensing

- **`play` flavor:** may include optional vendor acceleration if its license allows redistribution.
- **`foss` flavor:** only open-source dependencies, for F-Droid and GitHub. It uses LiteRT with generic delegates and the GPU path.
- **Licenses:** Apache-2.0 for the project. No GPL dependencies in the shipped app. A `THIRD_PARTY_NOTICES` file lists every dependency and model with its license.
- **Contributions:** the Developer Certificate of Origin (sign-off) rather than a contributor license agreement.
- **Methods:** use published, open-literature methods. Contributors attest that they did not copy proprietary code.
- **Reference images** used for look fitting are never distributed.

### 21.5 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| SEC-001 | No `INTERNET` permission in v1.0, enforced by a CI check on the merged manifest | P0 | 1 |
| SEC-002 | Minimal permissions, requested at first use | P0 | 1 |
| SEC-003 | Hardened and fuzzed parsers, with archive safety | P0 | 2 |
| SEC-004 | Intent validation and secure-camera storage rules | P0 | 2 |
| SEC-005 | Lockfiles, dependency verification, `cargo-deny` and SBOM in CI | P0 | 1 |
| SEC-006 | Sanitizer builds in CI and on the benchmark device | P1 | 2 |
| SEC-007 | `SECURITY.md` and disclosure process | P0 | 0 |
| SEC-008 | Signed releases | P0 | 6 |
| PLAY-001 | Target API and 16 KB compliance | P0 | 0 to 1 |
| PLAY-002 | Privacy policy and Data safety form | P0 | 2 |
| PLAY-003 | Foreground service type decision and declaration | P0 | 1 |
| PLAY-004 | Policy review of listing, names and screenshots | P0 | 2 |
| PLAY-005 | Closed testing track | P0 | 2 |
| PLAY-006 | `play` and `foss` flavors | P1 | 2 |
| PLAY-007 | F-Droid metadata | P1 | 6 |
| PLAY-008 | Developer verification readiness for sideloaded builds | P1 | 6 |
| PLAY-009 | DCO sign-off and `THIRD_PARTY_NOTICES` process | P0 | 0 |

## 22. Open source and governance

Camphore only reaches many devices if contributors can add them. The project is set up so a newcomer can find where to help, do it with clear steps, and get a fast, fair review.

### 22.1 Licensing

| Content | License | Status |
| --- | --- | --- |
| Source code | Apache-2.0 | Decided December 22, 2026 (OQ-2) |
| Documentation | CC-BY-4.0 | Proposed |
| Built-in looks, LUTs and profiles | CC-BY-4.0 | Proposed |
| Community profiles | Chosen per file from an allowed list (CC0, CC-BY-4.0, CC-BY-SA-4.0) | Proposed |
| Reference scenes in `testdata/` | Per-scene license note. People appear only with written permission. | Required |
| ML models | Permissive licenses only, recorded in `docs/models.md` | Required |

Apache-2.0 includes a patent grant for contributions. Contributors sign off commits under the Developer Certificate of Origin.

### 22.2 Repository health files

README, CONTRIBUTING, CODE\_OF\_CONDUCT (Contributor Covenant), SECURITY, GOVERNANCE, CODEOWNERS, issue and pull request templates, a labels scheme, an `adr/` folder for architecture decisions, a public roadmap board, and a maintained list of `good first issue` items.

### 22.3 Ways to contribute

| Contribution | Skill needed | Review requirement | Guide |
| --- | --- | --- | --- |
| Device pack | A phone, charts, patience | Schema and pack verification pass, evidence checklist, maintainer review | `docs/adding-a-device.md` |
| Profile or look | Photographic taste | Schema pass, previews, license | `docs/profiles.md` |
| Pipeline stage or kernel | Imaging and Rust or Halide | Golden tests, CPU reference, parity tests, schema, inspector support | `docs/writing-a-stage.md` |
| UI and motion | Kotlin and Compose | Macrobenchmark pass, accessibility checks | `docs/ui.md` |
| Calibration and tools | Python or Rust | Reproducible on sample data | `docs/calibration.md` |
| Reference scenes | Photography | License note, metadata, size budget | `docs/testing.md` |
| ML models | ML engineering | Model card, license, hallucination checks, benchmark | `docs/models.md` |
| Bug reports | Any user | Diagnostics export and probe output attached | Issue template |
| Translations | Any language | Review by a second speaker | `docs/localization.md` |

### 22.4 Governance

- **Roles:** the project starts with the founder as lead maintainer. Maintainers are added by invitation after sustained contributions. Each device pack lists its own maintainers.
- **Decisions:** architecture decisions are recorded as ADRs. Changes to schemas (device pack, profile, stage parameters) go through a short RFC issue before implementation.
- **Review:** one maintainer approval for most changes. Two for core, schema, security and release changes. CI must pass. Commits carry DCO sign-off.
- **Versioning:** semantic versioning for the app. Schemas have their own semantic versions with migrations (sections 16 and 17).
- **Releases:** alpha and beta channels before stable, with a changelog. Release cadence is set after the beta begins.
- **Inactive packs:** a device pack with no maintainer activity for a long period is marked as unmaintained and keeps its last status.

### 22.5 Documentation set

`architecture.md`, `adding-a-device.md`, `calibration.md`, `writing-a-stage.md`, `profiles.md`, `tuning-guide.md` (how to tune for a natural look, with examples and metrics), `models.md`, `testing.md`, `release.md`, `localization.md`, and the ADRs. API reference is generated with rustdoc and Dokka.

### 22.6 Community

GitHub Discussions for questions and profile sharing. Triage labels and a response target for new issues. The in-app diagnostics export (section 6.7) makes bug reports actionable. Additional chat channels can be added if the community asks.

### 22.7 Localization

Android string resources with a translation platform that is free for open-source projects. English at launch. Hindi is a P1 item for Phase 6, and other languages follow contributors.

### 22.8 Requirements

| ID | Requirement | Priority | Phase |
| --- | --- | --- | --- |
| OSS-001 | Repository scaffolding: license, README, CONTRIBUTING, code of conduct, security policy, templates | P0 | 0 |
| OSS-002 | ADR process and first ADRs for the stack decisions in section 6.4 | P0 | 0 |
| OSS-003 | CODEOWNERS and review rules | P0 | 1 |
| OSS-004 | Initial documentation set (architecture, building, testing) | P0 | 1 |
| OSS-005 | Pull request templates with checklists per contribution type | P0 | 2 |
| OSS-006 | Issue templates including device support request and bug report with diagnostics | P0 | 2 |
| OSS-007 | Release channels, versioning and changelog | P0 | 2 |
| OSS-008 | Community channel and triage process | P1 | 2 |
| OSS-009 | Complete documentation set from 22.5 | P0 | 6 |
| OSS-010 | Localization pipeline and Hindi translation | P1 | 6 |
| OSS-011 | Curated good-first-issue backlog | P1 | 6 |

## 23. Roadmap: phases, epics and acceptance

v1.0 contains every feature in this document. It is built in seven phases so there is a working camera early and the riskiest assumptions are tested first. Each phase lists its epics (with the requirement IDs they deliver), its exit criteria, and what ships. A phase is done only when all of its P0 requirements pass their acceptance criteria. P1 items may slip one phase. P2 items are stretch within v1.0.

*Diagram: A public beta after Phase 2 tests the core claim before lens and video work (roadmap · 7 phases with releases and exit criteria)*

```mermaid
flowchart TB
  p0["Phase 0: Foundations and feasibility"] -->|"Gates A, B, C: lens access, RAW, video"| p1["Phase 1: Walking skeleton"]
  p1 -->|"Internal alpha: shutter to saved image"| p2["Phase 2: Core image quality"]
  p2 -->|"Public beta: blind test, closed test on Play"| p3["Phase 3: Multi-lens and zoom"]
  p3 -->|"Beta update: lens consistency targets"| p4["Phase 4: Portrait and selfie"]
  p4 -->|"Beta update: hair-edge review"| p5["Phase 5: Video"]
  p5 -->|"Beta update: 10-minute 4K30 HLG test"| p6["Phase 6: Community and release"]
  p6 -->|"second device added from docs"| v1["v1.0 release"]
```

Phases run top to bottom. A phase ends when its exit criteria pass, and the labels on the right show what ships.

### 23.1 Phase summary

| Phase | Goal | Ships | Depends on | Main risk |
| --- | --- | --- | --- | --- |
| 0 | Foundations and feasibility | Nothing public | None | HAL access narrower than hoped |
| 1 | Walking skeleton: a working camera end to end | Internal alpha | Phase 0 gates | Toolchain and zero-copy complexity |
| 2 | Core image quality on the main lens, Pro mode, tuning | Public beta, closed test on Play | Phase 1 | Merge speed and heat; reaching the natural look |
| 3 | Multi-lens, zoom, super-resolution, calibration | Beta update | Phase 2, Gate A | Lens-switch smoothness |
| 4 | Portrait and selfie | Beta update | Phase 2 and 3 | Hair-edge matting, model licenses |
| 5 | Video | Beta update | Phase 2, Gate C | GPU video path, stabilization quality |
| 6 | Community, polish and release | v1.0 | All phases | Scope, contributor onboarding |

### 23.2 Phase 0: Foundations and feasibility

**Goal:** answer the feasibility questions, fix the toolchain and set the decisions.

| Epic | Content | Requirements |
| --- | --- | --- |
| E0.1 Repository | Monorepo layout from section 6.2, licenses, health files, ADR process, first ADRs for the decisions in 6.4 | OSS-001, OSS-002, SEC-007, PLAY-009 |
| E0.2 Toolchain spike | One build with Gradle, `cargo-ndk`, Halide AOT and CMake. A hello-pipeline runs on the device. Native libraries are 16 KB aligned. | PLAY-001 |
| E0.3 Probe | Probe app answering A1 to A11 and A13, with JSON committed | CAL-001 |
| E0.4 Compute benchmark | Halide-Vulkan against hand-written Vulkan against CPU for align and merge. LiteRT on the NPU with a reference model. Thermal and hint-session test. Answers A12 and A14. | none (decision records) |
| E0.5 Video spike | Ten minutes of 4K30 HLG through a GPU pass-through to the encoder | decides Gate C |
| E0.6 Desktop baseline | Capture RAW bursts, run a reference merge, demosaic and tone mapping on a desktop, and start the reference scene library | CAL-005 |
| E0.7 Decisions | Gate A, B and C outcomes. Halide or Vulkan per kernel (Rust is decided). Budgets confirmed. This PRD updated. | none |

**Exit criteria:** A1 to A14 answered and committed. Gates A, B and C decided and recorded. Budgets in section 19 confirmed or revised. A signed debug build with aligned native libraries runs the hello-pipeline on the device. ADRs merged.

### 23.3 Phase 1: Walking skeleton

**Goal:** a camera that works end to end on the main lens, with the architecture and data formats in place, so later phases deepen stages without changing interfaces.

| Epic | Content | Requirements |
| --- | --- | --- |
| E1.1 Build and CI | CI pipeline, golden tests, 16 KB check, license checks | TEST-001 to TEST-005 |
| E1.2 Camera layer | Capability report, device identification, session, ring buffer, per-frame metadata, job journal, error recovery, orientation | CAP-001 to CAP-008, CAP-019 |
| E1.3 Core | Engine, buffer pool, job queue, thermal stub, controller framework | PERF-001 to PERF-003, CTL-001 |
| E1.4 Pipeline v0 | Registry, executor, pre-process, simple demosaic, white balance and matrix, global tone, JPEG output, CPU references and goldens | PIPE-001, PIPE-002, PIPE-004, PIPE-005, PIPE-010, PIPE-016, PIPE-019 (only if Gate B fails), PIPE-020, COL-001, COL-002 |
| E1.5 Data formats | Device pack, profile and stage-parameter schemas and loaders, draft OnePlus 13 pack | DEV-001 to DEV-004, LENS-001, TUNE-001 to TUNE-003 |
| E1.6 UI shell | Camera screen, tokens, motion system, GPU viewfinder, shutter and thumbnail, onboarding, basic settings, jank tests | UI-001 to UI-007, UI-018 |
| E1.7 Tooling | `camphore-cli render` and `verify-pack`, bench harness, camera simulator | CAL-002 to CAL-004, TEST-003 |
| E1.8 Security, Play and metadata | No network permission, minimal permissions, supply chain checks, target API, foreground service type, EXIF and XMP | SEC-001, SEC-002, SEC-005, PLAY-001, PLAY-003, PRO-010, OSS-003, OSS-004 |

**Exit criteria:** a shutter press saves an image from a frame at or before the press with full metadata. A killed app resumes unfinished jobs. `camphore-cli render` on a recorded burst matches the on-device output within tolerance. The OnePlus 13 draft pack loads and validates. The UI holds the display refresh rate in the jank test. The manifest has no network permission. The 16 KB check passes. An internal alpha is installed on the reference device.

### 23.4 Phase 2: Core image quality (public beta)

**Goal:** the main lens produces images that are measurably natural and consistent, with Pro mode, RAW, and the full tuning system.

| Epic | Content | Requirements |
| --- | --- | --- |
| E2.1 Capture planning | Pre-roll, burst planner, bracketing, gyro and OIS recording, shot-to-shot, tripod detection, flash | CAP-009 to CAP-015 |
| E2.2 Merge | GPU align, robust merge, ghost rejection, multi-exposure HDR, tiling | PIPE-002, PIPE-003, PIPE-006 to PIPE-008, PIPE-019 (only if Gate B fails), PIPE-022 |
| E2.3 Render | High-quality demosaic, denoise, color pipeline, tone mapping, looks, detail stage, skin protection, viewfinder look, instant preview | PIPE-002, PIPE-005, PIPE-009 to PIPE-013, PIPE-017, COL-003 to COL-009, COL-012 |
| E2.4 Control loops | AE, AWB, AF regions, scene analyzer, manual mapping, exposure simulation, replay | CTL-002 to CTL-010, CTL-012, CTL-013 |
| E2.5 Night mode | Low-light burst plans, tripod and handheld tuning, night indicator | CAP-010, CAP-014, CTL-005 (tuned on the night test set) |
| E2.6 Outputs | Ultra HDR, HEIC, single-frame and merged DNG, pairs, DNG validation | PIPE-016, PRO-004, PRO-005, PRO-007 to PRO-009 |
| E2.7 Pro and viewer | Manual controls, aids, presets, bypass, negatives, re-develop, viewer | PRO-001 to PRO-003, PRO-013 to PRO-017, UI-008 to UI-010, UI-012 to UI-014 |
| E2.8 Tuning system | Profile import and export, editor, inspector, library, built-ins, migration, device-pack inheritance, quirks, CI checks | TUNE-002, TUNE-004 to TUNE-013, UI-011, PIPE-018, PIPE-021, PIPE-023, DEV-005 to DEV-009 |
| E2.9 Calibration | Wizard for color and noise, analyzer, look-fit | CAL-006 to CAL-008, COL-010 |
| E2.10 Performance | Thermal policy, quality ladder, low-memory handling, hint sessions, power test, nightly bench | PERF-004 to PERF-010 |
| E2.11 Quality program | IQ protocol, OCR and ghosting sets, blind comparison tool, fuzzing | TEST-006 to TEST-011 |
| E2.12 Beta readiness | Privacy policy and Data safety form, listing review, closed test, flavors, security hardening, templates and release channels | SEC-003, SEC-004, SEC-006, PLAY-002, PLAY-004 to PLAY-006, OSS-005 to OSS-008 |

**Exit criteria:** in a blind comparison on at least 30 scenes with at least 10 reviewers, Camphore is preferred for natural detail in at least 60% of comparisons against the stock camera. Text and ghosting sets meet the targets in 20.2. The exposure-transition protocol in section 10 passes. Merged DNG files validate and open in common editors. Budgets in section 19 are met or each deviation is documented. The beta is live on the Play closed testing track.

### 23.5 Phase 3: Multi-lens and zoom

**Goal:** one continuous zoom range with matched color and exposure across lenses.

| Epic | Content | Requirements |
| --- | --- | --- |
| E3.1 Lens backends | Backend L, backend P (if Gate A-full), backend M, lens manager interface | LENS-002 to LENS-004 |
| E3.2 Cross-lens matching | Shared AE and AWB, photometric ratios, focus handoff, quality-aware selection, alignment warp, blend | CTL-011, LENS-005 to LENS-009 |
| E3.3 Super-resolution zoom | Kernel-regression merge, zoom integration | PIPE-015, LENS-011 |
| E3.4 Lens correction and per-lens tuning | Distortion, chromatic aberration, ultrawide stretch, per-lens parameters | PIPE-014, LENS-012 |
| E3.5 High resolution | Full-resolution RAW path, 50 MP option, LinearRaw DNG, bracketing and intervalometer | CAP-016, PRO-006, PRO-011, PRO-012 |
| E3.6 Zoom UI | Chips, dial, animated zoom, haptics | LENS-010, UI-015 |
| E3.7 Calibration | Geometry, blur, photometry, timing, shading, defects, focus map, flicker. OnePlus 13 pack becomes `calibrated`. | CAL-009 to CAL-011, DEV-004 |
| E3.8 Consistency | Rig, report, color consistency tool | LENS-013, COL-011 |

**Exit criteria:** the consistency report meets the targets in 11.3 for the backend chosen by Gate A. A zoom sweep from the widest to the longest lens shows no visible jump. Each unmet target is listed with its reason.

### 23.6 Phase 4: Portrait and selfie

| Epic | Content | Requirements |
| --- | --- | --- |
| E4.1 Models | Evaluate and integrate segmentation, matting and depth models with licenses recorded | PORT-001 to PORT-003, TEST-012 |
| E4.2 Bokeh | Renderer, aperture and focus adjustment | PORT-004, PORT-005 |
| E4.3 Portrait data | Depth and matte sidecar, re-render, fallbacks, lens guidance | PORT-006 to PORT-008 |
| E4.4 Selfie | Front camera pipeline, face-aware tone, screen flash, night selfie, options, portrait on front | CAP-017, SELF-001 to SELF-007 |
| E4.5 UI | Aperture slider, focus point, selfie controls | UI-016 |

**Exit criteria:** the hair-edge review and failure-rate targets in 12.3 are met. Model cards and licenses are complete. The hallucination checks pass. Portrait render times meet the budget.

### 23.7 Phase 5: Video

| Epic | Content | Requirements |
| --- | --- | --- |
| E5.1 Capture and encode | Video session, GPU path, HLG recording, settings | VID-001 to VID-003, VID-015 |
| E5.2 Look and denoise | Video AE and AWB, temporal denoise, looks, night profile | VID-004 to VID-006, VID-009 |
| E5.3 Stabilization | OIS and HAL modes, Camphore EIS, benchmark | VID-007, VID-008 |
| E5.4 Audio and modes | Audio, timelapse, slow motion, lens switching in video | VID-010 to VID-012 |
| E5.5 Robustness | Benchmarks, thermal handling, sustained tests | VID-013, VID-014, PERF-011, TEST-013 |
| E5.6 UI | Recording UI | UI-017 |

**Exit criteria:** the acceptance test in section 14.7 passes, the stabilization default is chosen by measurement, and night video noise is measured against the HAL’s default and reported.

### 23.8 Phase 6: Community, polish and release

| Epic | Content | Requirements |
| --- | --- | --- |
| E6.1 Contributor experience | Complete docs, calibration guide, local pack import, extension documentation, good-first-issue backlog, community profile folder, Hindi localization | DEV-010, DEV-011, CAL-012, OSS-009 to OSS-011, TUNE-014 |
| E6.2 Stretch features | Astro mode, document mode, mixed-light white balance, depth-aware warp, stereo cue, depth export, motion photo, waveform, AVIF, hyperlapse, video bokeh, focus pulling, tablet and fold layouts, shortcuts, per-unit calibration, profile QR | CAP-018, EXT-001, CTL-014, LENS-014, PORT-009, PORT-010, PRO-018 to PRO-020, VID-016 to VID-018, UI-019, UI-020, CAL-013, TUNE-015 |
| E6.3 Device verification | OnePlus 13 pack reaches `verified`. A second device is added by following the docs only, as proof of modularity. | DEV-004 |
| E6.4 Release engineering | Signed releases, reproducible build metadata, F-Droid, developer verification readiness, release checklist | SEC-008, PLAY-007, PLAY-008, TEST-014, TEST-015 |

**EXT-001 (P2):** document mode with perspective crop, text-optimized rendering (high resolution, lighter denoise, edge-aware straightening, contrast control) and export to image.

**Exit criteria:** all P0 and P1 requirements of every phase are done, or deferred with a written reason and a target release. The second device is working. The release checklist passes. v1.0 is tagged and published.

### 23.9 Requirement ID prefixes

| Prefix | Area | Section |
| --- | --- | --- |
| CAP | Capture | 7 |
| PIPE | Processing pipeline | 8 |
| COL | Color and looks | 9 |
| CTL | Control loops | 10 |
| LENS | Multi-lens and zoom | 11 |
| PORT, SELF | Portrait and selfie | 12 |
| PRO | Pro mode, RAW, outputs | 13 |
| VID | Video | 14 |
| UI | UI and UX | 15 |
| DEV | Device packs | 16 |
| TUNE | Tuning profiles | 17 |
| CAL | Calibration and tools | 18 |
| PERF | Performance | 19 |
| TEST | Testing | 20 |
| SEC, PLAY | Security, privacy, Play | 21 |
| OSS | Open source | 22 |
| EXT | Extras | 23.8 |

## 24. Claude Code implementation guide

This document is written to be used directly with Claude Code. Requirements have stable IDs, phases have exit criteria, and the repository layout and interfaces are defined. This section says how to turn that into work.

### 24.1 How to use this PRD

1. Export this document as Markdown into the repository as `docs/PRD.md`. Keep it in sync as decisions change.
2. Put the `CLAUDE.md` below at the repository root. Keep it short. It points to the PRD instead of repeating it.
3. Work in small units: one epic slice of one to three requirement IDs per task and per pull request. Do not ask for a whole phase at once.
4. For each task, Claude Code reads the cited PRD sections, writes a short plan, implements with tests, runs the checks, updates docs and schemas, and reports what it could not verify.
5. Decisions that this PRD leaves open (section 25) are made by the maintainer, recorded as an ADR, and then implemented.

### 24.2 `CLAUDE.md` template

```markdown
# Camphore

Open-source Android camera app with its own RAW computational photography pipeline. First device: OnePlus 13. Android 15+ only.
Full spec: docs/PRD.md. Requirement IDs (CAP-001, PIPE-007, ...) are stable. Reference them in commits and tests.
Current phase: 0 (update this line as phases complete).

## Stack
- Kotlin + Compose (app, camera layer), Rust (core/), Halide + Vulkan compute (kernels/), LiteRT (ml/)
- Camera2 API only. No hidden APIs, no reflection into vendor code.

## Commands (created in Phase 0)
- Fast checks: ./scripts/check.sh   (fmt, lint, unit tests, schema validation)
- Android build: ./gradlew :app:assembleDebug
- Android tests: ./gradlew test; ./gradlew :app:connectedDebugAndroidTest (needs a device)
- Rust: cargo test --workspace; cargo clippy --workspace -- -D warnings; cargo fmt --check
- CLI: cargo run -p camphore-cli -- render|verify-pack|golden|compare ...
- 16 KB alignment: ./scripts/check-16kb.sh
- Bench: cargo run -p camphore-cli -- bench <scenario>

## Hard rules
- Config, tunings, device packs, looks and models are DATA validated by JSON Schema. Never load or execute downloaded code.
- No INTERNET permission, analytics, or crash-reporting SDK.
- No new dependency without checking its license (Apache-2.0, MIT, BSD ok; GPL not ok) and adding it to THIRD_PARTY_NOTICES.
- All native libraries must be 16 KB page aligned.
- Pipeline output must be deterministic. CPU reference is the golden result. GPU must match within tolerance.
- Never lose a capture. Never block the UI or camera thread.
- Do not use third-party brand names for looks or profiles.
- Schema changes need a version bump, a migration, and an ADR or RFC note.
- Do not edit testdata/ or golden outputs except in a task that says so. Explain every golden update in the PR.

## Style
- Rust: rustfmt and clippy clean. `unsafe` only with a justification and a safety note.
- Kotlin: ktlint and detekt clean. State flows down, events flow up.
- Comments are minimal: only where the logic is genuinely non-obvious, concise, no filler.
- Larger or complex functions get a short bullet summary above them instead of inline comments.
- Commits: Conventional Commits, with requirement IDs and a DCO sign-off.

## Definition of done
Code, tests at the right layers, schemas and docs updated, budget entry if speed or memory is affected, inspector support for new stages, changelog line, and the acceptance criteria of the task pass.

## When blocked
If a decision is listed under Open Questions in docs/PRD.md, or a device behavior cannot be verified without a phone, stop. Write down what is needed (a probe command, a capture, a decision) and continue with the parts that do not depend on it.
```

### 24.3 Task template

```markdown
Title: [PIPE-004] Pre-process stage

Context: PRD sections 8.1, 8.2 (stage 1), 7.5. Phase 1, epic E1.4.
Scope: black level and white level normalization, per-frame lens shading correction from metadata, hot pixel correction from the device pack defect map, conversion to linear float.
Out of scope: demosaic, alignment, GPU implementation.
Interfaces: Stage trait in camphore-pipeline. Parameter schema in schemas/stages/preprocess.schema.json.
Acceptance: golden test on two reference bursts passes; unit tests for each correction; stage appears in the inspector listing; CPU time recorded by bench.
Test plan: cargo test -p camphore-pipeline; camphore-cli golden check.
Budget impact: none in Phase 1, entry added to devices/oneplus-13/tests/expectations.json.
Docs to update: docs/architecture.md, stage reference.
```

### 24.4 First tasks for Claude Code (Phase 0 and the start of Phase 1)

| # | Task | Requirements |
| --- | --- | --- |
| 1 | Scaffold the monorepo from section 6.2 with license, README, CONTRIBUTING, code of conduct, security policy, issue and PR templates | OSS-001 |
| 2 | Write ADRs: Rust core, Halide plus Vulkan kernels, Camera2 directly, data-only configuration, no network permission | OSS-002 |
| 3 | Gradle, `cargo-ndk` and CMake skeleton with a JNI hello function | PLAY-001 |
| 4 | Halide AOT build as a Gradle task, with a trivial kernel called from Rust on the device | PLAY-001 |
| 5 | `scripts/check-16kb.sh` and its CI job | TEST-004 |
| 6 | Probe app: enumerate all cameras and physical IDs and write `CapabilityReport` JSON | CAL-001 |
| 7 | Probe app: stream tests for A1 to A9 with pass or fail output | CAL-001 |
| 8 | Vulkan compute benchmark and Halide-Vulkan comparison for align and merge | E0.4 |
| 9 | `camphore-profile` crate: data model, schema generation, validation | TUNE-001 |
| 10 | `camphore-devicepack` crate and `camphore-cli verify-pack` | DEV-001, DEV-002 |

### 24.5 Interface sketches

These fix the shape of the main contracts so independent tasks fit together. Names may change by ADR.

```rust
pub trait Stage: Send + Sync {
    fn id(&self) -> &'static str;
    fn param_schema(&self) -> &'static serde_json::Value;
    fn halo(&self, params: &Params) -> u32;
    fn run(&self, ctx: &mut StageContext, input: StageInput, params: &Params) -> Result<StageOutput, PipelineError>;
}

pub struct Pipeline { /* graph built from a profile and device pack */ }
impl Pipeline {
    pub fn build(profile: &Profile, device: &DevicePack) -> Result<Self, PipelineError>;
    pub fn run(&self, burst: Burst, opts: RunOptions) -> Result<Render, PipelineError>;
}

pub trait Controller {
    fn update(&mut self, stats: &FrameStats, scene: &SceneState, now: Timestamp) -> Decision;
}
```

```kotlin
interface FrameSink { fun onFrame(frame: RawFrame, meta: FrameMetadata) }

interface CameraController {
    val state: StateFlow<CameraState>
    val capabilities: CapabilityReport
    suspend fun open(config: SessionConfig)
    fun applyDecision(decision: ControlDecision)
    fun close()
}

interface LensManager {
    fun setZoom(ratio: Float)
    val activeLens: StateFlow<LensId>
    val transition: StateFlow<TransitionState>
}
```

The JNI boundary passes opaque handles and `HardwareBuffer` references. Pixels never cross it as byte arrays.

### 24.6 Pull request checklist for Claude Code output

- Scope matches the cited requirement IDs, nothing more.
- Tests added at the right layers. Goldens changed only deliberately, with an explanation.
- No new dependency without a license check. No network, no downloaded code, no unreviewed `unsafe`.
- Schemas versioned and migrated if changed. Docs updated.
- Performance traces added for new stages. Budgets respected or the deviation is stated.
- The PR lists what could not be verified without a device.

### 24.7 What needs a human and a phone

Claude Code can build, test on the simulator and the desktop CLI, and write scripts. It cannot judge image quality by eye or observe real camera behavior. Tasks that need the device carry a `needs-device` label, ship with an `adb` script or a capture checklist, and are completed by the maintainer, who attaches the output (probe JSON, benchmark logs, captured bursts) to the issue. Perceptual decisions (look, sharpening feel, color) are made by people with the blind comparison tool.

### 24.8 Prompt patterns

```markdown
Session start:
Read CLAUDE.md and docs/PRD.md sections 6 and 8. Implement PIPE-004 as described in the task. Make a short plan first. Stop and ask if anything conflicts with the PRD.

Device-dependent work:
Write the probe code for assumptions A3 and A4 (PRD section 5.1). Provide the adb commands I should run and the JSON format I should send back. Do not guess results.

Review:
Review this diff against PRD requirements CAP-005 and CAP-007 and the hard rules in CLAUDE.md. List violations first, then gaps in tests.
```

## 25. Open questions, glossary and references

### 25.1 Open questions

These decisions are not yet made. The default is used if no decision is recorded by the date shown.

| ID | Question | Default | Decide by |
| --- | --- | --- | --- |
| OQ-1 | Rust or C++ for the core (decided: Rust) | Rust | Decided December 21, 2026 |
| OQ-2 | Code license (decided: Apache-2.0) | Apache-2.0 | Decided December 22, 2026 |
| OQ-3 | Package ID `com.vipuljha.camphore` or a neutral namespace such as `app.camphore` | `com.vipuljha.camphore` | Before the first Play upload. It cannot be changed afterwards. |
| OQ-4 | Trademark and name availability check for Camphore (Play Store, GitHub, domain, trademark databases) | Not yet checked | Before the Play listing |
| OQ-5 | Halide or hand-written Vulkan, per kernel | Halide | Phase 0 benchmark |
| OQ-6 | Gate A, B and C outcomes | Pending probe | End of Phase 0 |
| OQ-7 | UI style: custom minimal, or an existing design language for the chrome | Custom minimal, built on tokens so another language can be applied later | Phase 1 |
| OQ-8 | Foreground service type for background rendering | Media processing type | Phase 1 |
| OQ-9 | Matting and depth models to adopt (quality, speed and license) | Chosen after evaluation | Phase 4 |
| OQ-10 | Reference phones available for color and detail matching (an iPhone, a Pixel) | iPhone assumed, Pixel not | Phase 2 |
| OQ-11 | 12 MP or 50 MP as the default output on the main lens | 12 MP | Phase 3 |
| OQ-12 | Release cadence for beta and stable | Set when the beta begins | Phase 2 |
| OQ-13 | Hosted catalog for community profiles and device packs | After v1.0 | After v1.0 |
| OQ-14 | Tablet and foldable support level | Basic layouts only | Phase 6 |

### 25.2 Assumptions

Technical assumptions about the device are A1 to A14 in section 5.1, resolved in Phase 0. Device specifications in section 4.2 and lens equivalents in 11.1 are marked *(assumption)* until the probe confirms them.

**Status of this document’s facts:** platform and policy details (Android API behavior, Play Store rules, format support) are written from the author’s knowledge and have not been re-verified against current documentation. Technical items are confirmed by the Phase 0 probe. Play Store and developer-verification items must be checked in Play Console and the current policy pages before the first submission.

### 25.3 Glossary

| Term | Meaning |
| --- | --- |
| ISP | Image signal processor: the hardware block that turns sensor data into an image |
| HAL | Hardware abstraction layer: the vendor’s camera driver layer that Camera2 talks to |
| RAW, Bayer | Sensor data before demosaicing, with one color per pixel in a repeating pattern |
| Quad-Bayer, binning, remosaic | A sensor layout with 2 by 2 same-color pixel groups. Binning combines them into one larger pixel. Remosaic rearranges them into a normal Bayer pattern at full resolution. |
| Ring buffer, ZSL | A rolling store of recent frames, so the shot can come from before the press (zero shutter lag) |
| Merge, stacking | Combining several aligned frames into one with less noise and more dynamic range |
| HDR+ | Google’s published burst-merging approach, used here as a reference method |
| MTF, SFR | Measures of how much contrast a lens and sensor keep at each level of detail |
| CCT, mired | Correlated color temperature, and the reciprocal scale used to smooth it |
| LUT | Lookup table that maps input colors to output colors. A 3D LUT works on RGB triples. |
| Ultra HDR, gain map | A JPEG with an extra map that lets HDR displays brighten highlights |
| DNG, LinearRaw | Adobe’s open raw file format, and its demosaiced linear variant |
| Matte | A per-pixel opacity map separating a subject from its background |
| Bokeh | The look of out-of-focus areas, especially bright highlights |
| OIS, EIS | Optical (lens or sensor shift) and electronic (software) image stabilization |
| ADPF | Android Dynamic Performance Framework: hints and thermal signals for sustained performance |
| Device pack | Data describing one phone model: identity, capabilities, calibration, defaults |
| Profile, look | A shareable set of tuning parameters, and a color rendering with a LUT |
| Negative | The merged RAW and metadata kept so a photo can be re-developed |
| Gate | A Phase 0 decision point that changes the scope of later phases |

### 25.4 References

Background reading. Check current versions before relying on details.

- Hasinoff et al., “Burst photography for high dynamic range and low-light imaging on mobile cameras” (SIGGRAPH Asia 2016), the HDR+ method.
- Wronski et al., “Handheld multi-frame super-resolution” (SIGGRAPH 2019), the basis for super-resolution zoom.
- [Halide language](https://halide-lang.org), the image-processing language used for kernels.
- [Android camera documentation](https://developer.android.com/media/camera), including Camera2, logical multi-camera and RAW capture.
- [Ultra HDR image format](https://developer.android.com/media/platform/hdr-image-format) on Android.
- [Support 16 KB page sizes](https://developer.android.com/guide/practices/page-sizes) for native code.
- Adobe DNG specification and `dng_validate` for RAW output checks.
- Google Play Developer Program Policy, especially device and network abuse (executable code), impersonation, and data safety requirements.

### 25.5 Document status

Version 0.1, December 21, 2026. A draft for the maintainer’s review. Update it after Phase 0 with the probe results and the gate decisions.
