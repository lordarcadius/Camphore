use jni::EnvUnowned;
use jni::errors::{Error, ThrowRuntimeExAndDefault};
use jni::objects::{JObject, JString};
use jni::sys::jint;

// SAFETY: matches kernels/include/camphore_kernels.h. The function takes no input and has no state.
unsafe extern "C" {
    safe fn camphore_kernels_abi_version() -> u32;
}

pub fn core_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

// SAFETY: the symbol name is unique, it belongs to CamphoreCore.version in the app.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_vipuljha_camphore_core_CamphoreCore_version<'local>(
    mut env: EnvUnowned<'local>,
    _this: JObject<'local>,
) -> JString<'local> {
    env.with_env(|env| -> Result<_, Error> { JString::from_str(env, core_version()) })
        .resolve::<ThrowRuntimeExAndDefault>()
}

// SAFETY: the symbol name is unique, it belongs to CamphoreCore.kernelsAbiVersion in the app.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_vipuljha_camphore_core_CamphoreCore_kernelsAbiVersion(
    _env: EnvUnowned,
    _this: JObject,
) -> jint {
    camphore_kernels_abi_version() as jint
}

#[cfg(test)]
mod tests {
    use super::{camphore_kernels_abi_version, core_version};

    #[test]
    fn kernels_are_linked() {
        assert_eq!(camphore_kernels_abi_version(), 1);
    }

    #[test]
    fn version_is_major_minor_patch() {
        let parts: Vec<_> = core_version().split('.').map(str::parse::<u32>).collect();
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(Result::is_ok));
    }
}
