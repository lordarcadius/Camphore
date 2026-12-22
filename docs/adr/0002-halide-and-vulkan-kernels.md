# 0002: Image kernels use Halide first, and Vulkan compute where Halide falls short

- **Status:** Accepted. The choice for each kernel is open until the Phase 0 benchmark (OQ-5).
- **Date:** 2026-12-21
- **PRD:** 6.4, 6.8, 19.1, OQ-5, assumption A12

## Context

Align, merge, denoise and tone mapping run on every pixel of a burst. They must meet the time budgets in PRD 19.1 on the phone GPU. They must also run on a CPU, because the CPU result is the golden reference for tests.

## Decision

- Write a kernel in Halide first. The algorithm and its schedule are separate, so one source gives a CPU and a GPU version.
- Write a kernel by hand as a Vulkan compute shader when the Halide version misses its budget.
- Every kernel sits behind one C interface, so the core does not know which kind it calls.
- Kernels are compiled when the app is built and ship inside it. Nothing is compiled from downloaded source.

## Alternatives

- **Vulkan for everything:** the most control, but every kernel would need a second CPU version for tests, and tuning is slower.
- **CPU only (NEON):** simplest to build and debug, but it leaves the GPU unused and competes with the rest of the app for the CPU. Task E0.4 measures it as well. It stays as the fallback.

## Consequences

- One source for most kernels, and tests that run on a desktop.
- Halide becomes part of the build, as a Gradle task that runs ahead of time.
- GPU output differs slightly from CPU output, so tests compare within a tolerance.
- The Vulkan path of Halide is the main unknown. Task E0.4 measures it against hand-written Vulkan for align and merge.

Look at this again if the benchmark shows that Halide on Vulkan misses the budgets.
