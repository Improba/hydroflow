use std::panic::catch_unwind;

use cudarc::driver::{CudaContext, CudaFunction, sys};
use cudarc::nvrtc::{CompileOptions, compile_ptx_with_opts, sys as nvrtc_sys};
use serde_json::{Value, json};

use super::{BLOCK, cuda_error};

pub(super) fn adapter(context: &CudaContext, name: &str, blocks: u32) -> Result<Value, String> {
    use sys::CUdevice_attribute_enum::*;
    let attribute = |value| context.attribute(value).map_err(cuda_error);
    if i64::from(blocks) > i64::from(attribute(CU_DEVICE_ATTRIBUTE_MAX_GRID_DIM_X)?)
        || attribute(CU_DEVICE_ATTRIBUTE_MAX_BLOCK_DIM_X)? < BLOCK as i32
        || attribute(CU_DEVICE_ATTRIBUTE_MAX_THREADS_PER_BLOCK)? < BLOCK as i32
        || attribute(CU_DEVICE_ATTRIBUTE_WARP_SIZE)? != 32
    {
        return Err(format!(
            "{name} cannot launch {blocks} CUDA blocks of {BLOCK} threads"
        ));
    }
    let capability = context.compute_capability().map_err(cuda_error)?;
    if capability < (1, 3) {
        return Err(format!("{name} lacks native binary64 support"));
    }
    let mut driver_version = 0;
    // SAFETY: CUDA writes the driver API version to a valid integer.
    unsafe { sys::cuDriverGetVersion(&mut driver_version) }
        .result()
        .map_err(cuda_error)?;
    let uuid: String = context
        .uuid()
        .map_err(cuda_error)?
        .bytes
        .iter()
        .map(|&b| format!("{:02x}", b as u8))
        .collect();
    Ok(json!({
        "name": name,
        "backend": "CUDA",
        "ordinal": context.ordinal(),
        "uuid": uuid,
        "compute_capability": format!("{}.{}", capability.0, capability.1),
        "driver_api": driver_version,
        "total_memory_bytes": context.total_mem().map_err(cuda_error)?,
    }))
}

pub(super) fn load_driver() -> Result<(), String> {
    require_library("CUDA driver", sys::is_culib_present, sys::culib)
}

fn require_library<T: 'static>(
    name: &str,
    probe: unsafe fn() -> bool,
    load: unsafe fn() -> &'static T,
) -> Result<(), String> {
    // cudarc can panic during dynamic symbol resolution on an incompatible installation.
    let present = catch_unwind(|| {
        // SAFETY: Both functions are cudarc's probes and loaders for the same library.
        unsafe {
            if !probe() {
                return false;
            }
            load();
        }
        true
    })
    .map_err(|_| format!("The installed {name} library is incompatible"))?;
    present
        .then_some(())
        .ok_or_else(|| format!("Cannot load the {name} library"))
}

pub(super) fn compile(
    context: &std::sync::Arc<CudaContext>,
) -> Result<(CudaFunction, Value), String> {
    require_library("NVRTC", nvrtc_sys::is_culib_present, nvrtc_sys::culib)?;
    let (mut major, mut minor) = (0, 0);
    // SAFETY: NVRTC writes the version components into two distinct valid integers.
    unsafe { nvrtc_sys::nvrtcVersion(&mut major, &mut minor) }
        .result()
        .map_err(|e| format!("Cannot query NVRTC version: {e:?}"))?;
    let (arch_major, arch_minor) = context.compute_capability().map_err(cuda_error)?;
    let arch = format!("compute_{arch_major}{arch_minor}");
    let ptx = compile_ptx_with_opts(
        include_str!("../step.cu"),
        CompileOptions {
            fmad: Some(false),
            prec_div: Some(true),
            prec_sqrt: Some(true),
            ftz: Some(false),
            options: vec![format!("--gpu-architecture={arch}")],
            name: Some("step.cu".into()),
            ..CompileOptions::default()
        },
    )
    .map_err(|e| format!("NVRTC advance compilation failed for {arch}: {e}"))?;
    let module = context.load_module(ptx).map_err(cuda_error)?;
    let function = module.load_function("advance").map_err(cuda_error)?;
    Ok((
        function,
        json!({
            "name": "NVRTC",
            "version": format!("{major}.{minor}"),
            "architecture": arch,
            "fmad": false,
            "prec_div": true,
            "prec_sqrt": true,
            "ftz": false,
        }),
    ))
}
