mod kernels;

use jni::EnvUnowned;
use jni::errors::{Error, ThrowRuntimeExAndDefault};
use jni::objects::{JObject, JString};
use jni::sys::jlong;
use kernels::KernelError;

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

/// Runs a Halide kernel on a small test image and returns the sum of the output pixels.
fn hello_pipeline() -> Result<i64, KernelError> {
    let input: Vec<u16> = (0..17 * 17).collect();
    let output = kernels::add_offset(&input, 100, 17)?;
    Ok(output.into_iter().map(i64::from).sum())
}

// SAFETY: the symbol name is unique, it belongs to CamphoreCore.helloPipeline in the app.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_vipuljha_camphore_core_CamphoreCore_helloPipeline(
    mut env: EnvUnowned,
    _this: JObject,
) -> jlong {
    env.with_env(|env| -> Result<_, Error> {
        hello_pipeline().or_else(|e| env.throw(e.to_string()).map(|()| 0))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[cfg(test)]
mod tests {
    use super::{core_version, hello_pipeline};

    #[test]
    fn hello_pipeline_runs_a_kernel() {
        assert_eq!(hello_pipeline(), Ok(70_516));
    }

    #[test]
    fn version_is_major_minor_patch() {
        let parts: Vec<_> = core_version().split('.').map(str::parse::<u32>).collect();
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(Result::is_ok));
    }
}
