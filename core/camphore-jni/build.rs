use std::env;
use std::path::{Path, PathBuf};

/// Builds `kernels/` and links it. The Halide generators run on this computer, so an Android build
/// needs two CMake builds: the generators for the host, then the kernels for the phone.
fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    println!("cargo::rerun-if-changed={}", root.join("kernels").display());

    let out = if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        let host = env::var("HOST").unwrap();
        let generators = kernels_config(&root, "generators")
            .target(&host)
            .build_target("camphore_kernels-halide_generators")
            .build();
        let mut config = kernels_config(&root, "kernels");
        config
            .define(
                "camphore_kernels-halide_generators_ROOT",
                generators.join("build"),
            )
            .define("CMAKE_FIND_ROOT_PATH_MODE_PACKAGE", "BOTH");
        use_cargo_ndk_toolchain(&mut config);
        println!("cargo::rustc-link-lib=log");
        config.build()
    } else {
        kernels_config(&root, "kernels").build()
    };

    println!("cargo::rustc-link-search=native={}/lib", out.display());
    for lib in ["camphore_kernels", "add_offset", "add_offset.runtime"] {
        println!("cargo::rustc-link-lib=static={lib}");
    }
}

fn kernels_config(root: &Path, out_dir: &str) -> cmake::Config {
    let tools = root.join(".kernel-tools");
    assert!(
        tools.is_dir(),
        "Halide is not installed. Run scripts/setup-kernel-tools.sh"
    );
    let mut config = cmake::Config::new(root.join("kernels"));
    config
        .out_dir(PathBuf::from(env::var("OUT_DIR").unwrap()).join(out_dir))
        .profile("Release")
        .generator("Ninja")
        .define(
            "CMAKE_MAKE_PROGRAM",
            tools.join(format!("bin/ninja{}", env::consts::EXE_SUFFIX)),
        )
        .define("Halide_DIR", tools.join("halide/lib64/cmake/Halide"));
    config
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
