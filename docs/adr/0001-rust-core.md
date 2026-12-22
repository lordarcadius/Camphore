# 0001: The core is written in Rust

- **Status:** Accepted
- **Date:** 2026-12-21
- **PRD:** 6.3, 6.4, 6.8, OQ-1

## Context

The core holds the ring buffer, the burst manager, the exposure, white balance and focus loops, the job queue and the pipeline executor. Many threads share large image buffers there, and a mistake can lose a photo or crash the camera. The same code must also run on a desktop, for tests and for the `camphore-cli` tool.

## Decision

The core is a set of Rust crates. The app calls them through a thin JNI bridge, `camphore-jni`. The desktop tools use the same crates directly.

## Alternatives

- **C++:** the norm in the camera industry, and more contributors know it. It gives no help from the compiler against data races and use after free.
- **Kotlin only:** simpler to build, but it cannot share code with the desktop tools as easily, and it is a poor fit for large native buffers.

## Consequences

- Memory and thread errors are mostly caught at compile time. `unsafe` code stays small and carries a safety note.
- The build needs the Rust Android target and `cargo-ndk`, next to Gradle.
- Halide and Vulkan kernels are called over a C ABI, which needs `unsafe` at that border.
- Fewer camera engineers know Rust, so the docs matter more.

Look at this again if build time or JNI overhead blocks the work.
