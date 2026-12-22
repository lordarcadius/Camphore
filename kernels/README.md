# kernels

Halide generators, Vulkan shaders and NEON fallbacks. The only kernel so far is `add_offset`, which tests the toolchain.

- `generators/`: one Halide generator per kernel.
- `include/camphore_kernels.h`: the C interface. The Rust code calls nothing else.
- `src/`: the C functions behind that interface.
- `requirements.txt`: the pinned Halide, CMake and Ninja. `scripts/setup-kernel-tools.sh` installs them.

`core/camphore-jni/build.rs` runs CMake, for the phone and for desktop tests. After a version change in `requirements.txt`, change the Halide version in `CMakeLists.txt` too, then run the setup script and `cargo clean`.

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
