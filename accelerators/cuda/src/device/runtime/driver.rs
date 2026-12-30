use std::ffi::{CStr, c_int, c_uint};
use std::ptr::{null, null_mut};

use serde_json::json;

use super::super::BLOCK;
use super::Adapter;
use super::ffi::{ContextHandle, Driver, Uuid};

macro_rules! call {
    ($api:expr, $operation:ident($($arg:expr),* $(,)?)) => {{
        let api = $api;
        api.check(stringify!($operation), unsafe { (api.$operation)($($arg),*) })
    }};
}

pub(super) use call;

const MAX_THREADS_PER_BLOCK: c_int = 1;
const MAX_BLOCK_DIM_X: c_int = 2;
const MAX_GRID_DIM_X: c_int = 5;
const WARP_SIZE: c_int = 10;
const COMPUTE_CAPABILITY_MAJOR: c_int = 75;
const COMPUTE_CAPABILITY_MINOR: c_int = 76;
const CU_CTX_SCHED_AUTO: c_uint = 0;

impl Driver {
    pub(super) fn check(&self, operation: &str, status: c_int) -> Result<(), String> {
        if status == 0 {
            return Ok(());
        }
        let mut name = null();
        // SAFETY: The error decoder accepts a result code and a writable output.
        let named = unsafe { (self.cuGetErrorName)(status, &mut name) };
        let text = if named == 0 && !name.is_null() {
            // SAFETY: CUDA owns the returned NUL-terminated static name.
            unsafe { CStr::from_ptr(name) }.to_string_lossy()
        } else {
            "unknown CUDA error".into()
        };
        Err(format!("CUDA {operation} failed ({status}, {text})"))
    }

    pub(super) fn open_device(blocks: u32) -> Result<(Self, c_int, Adapter), String> {
        let api = Self::load(c"libcuda.so.1")?;
        let (mut count, mut version, mut device) = (0, 0, 0);
        const ORDINAL: c_int = 0;
        // SAFETY: Init precedes device calls, all scalar outputs are writable.
        call!(&api, cuInit(0))?;
        call!(&api, cuDeviceGetCount(&mut count))?;
        if count <= ORDINAL {
            return Err("No CUDA device is visible".into());
        }
        call!(&api, cuDeviceGet(&mut device, ORDINAL))?;
        call!(&api, cuDriverGetVersion(&mut version))?;

        let mut name = [0; 256];
        let mut uuid = Uuid([0; 16]);
        let mut total = 0;
        // SAFETY: These outputs are writable and device was obtained above.
        call!(
            &api,
            cuDeviceGetName(name.as_mut_ptr(), name.len() as c_int, device)
        )?;
        call!(&api, cuDeviceGetUuid_v2(&mut uuid, device))?;
        call!(&api, cuDeviceTotalMem_v2(&mut total, device))?;
        let name = name.map(|byte| byte as u8);
        let name = CStr::from_bytes_until_nul(&name)
            .map_err(|e| format!("CUDA returned an invalid device name: {e}"))?
            .to_string_lossy()
            .into_owned();
        let attr = |attribute| {
            let mut value = 0;
            // SAFETY: The attribute output is writable and device is live.
            call!(&api, cuDeviceGetAttribute(&mut value, attribute, device))?;
            Ok::<_, String>(value)
        };
        if i64::from(blocks) > i64::from(attr(MAX_GRID_DIM_X)?)
            || attr(MAX_BLOCK_DIM_X)? < BLOCK as c_int
            || attr(MAX_THREADS_PER_BLOCK)? < BLOCK as c_int
            || attr(WARP_SIZE)? != 32
        {
            return Err(format!(
                "{name} cannot launch {blocks} CUDA blocks of {BLOCK} threads"
            ));
        }

        let major = attr(COMPUTE_CAPABILITY_MAJOR)?;
        let minor = attr(COMPUTE_CAPABILITY_MINOR)?;
        if (major, minor) < (1, 3) {
            return Err(format!("{name} lacks native binary64 support"));
        }
        let uuid: String = uuid
            .0
            .iter()
            .map(|&byte| format!("{:02x}", byte as u8))
            .collect();
        let properties = json!({
            "name": name,
            "backend": "CUDA",
            "ordinal": ORDINAL,
            "uuid": uuid,
            "compute_capability": format!("{major}.{minor}"),
            "driver_api": version,
            "total_memory_bytes": total,
        });
        let architecture = format!("compute_{major}{minor}");
        Ok((
            api,
            device,
            Adapter {
                name,
                architecture,
                properties,
            },
        ))
    }
}

/// The context owns module, stream, events and both device and pinned memory
/// allocated by CUDA. Its destruction reclaims partially initialized state.
pub(super) struct Context {
    pub(super) api: Driver,
    raw: ContextHandle,
}

impl Context {
    pub(super) fn new(api: Driver, device: c_int) -> Result<Self, String> {
        let mut raw = null_mut();
        // SAFETY: open_device returned this device and raw is writable.
        call!(&api, cuCtxCreate_v2(&mut raw, CU_CTX_SCHED_AUTO, device))?;
        if raw.is_null() {
            return Err("CUDA returned a null context".into());
        }
        let context = Self { api, raw };
        // Creation pushes the new context onto the calling thread.
        Current {
            context: &context,
            active: true,
        }
        .leave()?;
        Ok(context)
    }

    pub(super) fn with_current<T>(
        &self,
        action: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        // SAFETY: The context is live throughout the action and has no
        // concurrent caller. The guard restores this thread's context stack.
        call!(&self.api, cuCtxPushCurrent_v2(self.raw))?;
        let current = Current {
            context: self,
            active: true,
        };
        let result = action();
        let restored = current.leave();
        result.and_then(|value| restored.map(|()| value))
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: All CUDA resource handles are private to this owner. Calls
        // have finished and destruction runs before releasing the driver.
        let _status = unsafe { (self.api.cuCtxDestroy_v2)(self.raw) };
        #[cfg(test)]
        super::tests::record_destruction(_status);
    }
}

struct Current<'a> {
    context: &'a Context,
    active: bool,
}

impl Current<'_> {
    fn leave(mut self) -> Result<(), String> {
        let mut popped = null_mut();
        // SAFETY: We just pushed or created this context on this thread.
        call!(&self.context.api, cuCtxPopCurrent_v2(&mut popped))?;
        self.active = false;
        if popped != self.context.raw {
            return Err("CUDA popped an unexpected context".into());
        }
        Ok(())
    }
}

impl Drop for Current<'_> {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let api = &self.context.api;
        let mut top = null_mut();
        // SAFETY: Recovery after unwinding or a failed pop. Only remove the
        // context if a successful query confirms it is still on top.
        unsafe {
            if (api.cuCtxGetCurrent)(&mut top) == 0 && top == self.context.raw {
                (api.cuCtxPopCurrent_v2)(&mut top);
            }
        }
    }
}
