use std::env;
use std::path::Path;

fn main() {
    let kernels = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels");
    println!("cargo::rerun-if-changed={}", kernels.display());

    let mut config = cmake::Config::new(&kernels);
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        use_cargo_ndk_toolchain(&mut config);
    }
    let out = config.build();
    println!("cargo::rustc-link-search=native={}/lib", out.display());
    println!("cargo::rustc-link-lib=static=camphore_kernels");
}

/// Without this, CMake takes the NDK from `ANDROID_NDK`, which can be a different version.
fn use_cargo_ndk_toolchain(config: &mut cmake::Config) {
    let var = |name| {
        println!("cargo::rerun-if-env-changed={name}");
        env::var(name).unwrap_or_else(|_| panic!("{name} is not set. Build with `cargo ndk`."))
    };
    let sysroot = var("CARGO_NDK_SYSROOT_PATH");
    // <ndk>/toolchains/llvm/prebuilt/<host>/sysroot
    let ndk = Path::new(&sysroot).ancestors().nth(5).expect("NDK root");
    config
        .define(
            "CMAKE_TOOLCHAIN_FILE",
            ndk.join("build/cmake/android.toolchain.cmake"),
        )
        .define("ANDROID_ABI", var("ANDROID_ABI"))
        .define("ANDROID_PLATFORM", var("ANDROID_PLATFORM"));
}
