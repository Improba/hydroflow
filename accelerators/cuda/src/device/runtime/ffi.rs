//! Linux x86_64 ABI subset from the CUDA 12.8 Driver API and NVRTC references.
//! Versioned driver symbols are explicit. In particular, the v2 allocation
//! and copy APIs use 64-bit sizes and device addresses.
//! https://docs.nvidia.com/cuda/archive/12.8.0/cuda-driver-api/
//! https://docs.nvidia.com/cuda/archive/12.8.0/nvrtc/index.html

use std::ffi::{CStr, c_char, c_float, c_int, c_uint, c_void};
use std::ptr::NonNull;

#[cfg(not(all(
    target_os = "linux",
    target_arch = "x86_64",
    target_pointer_width = "64"
)))]
compile_error!("The HydroFlow CUDA accelerator requires 64-bit Linux x86_64");

const RTLD_NOW: c_int = 2;
const RTLD_LOCAL: c_int = 0;

#[link(name = "dl")]
unsafe extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
    fn dlclose(handle: *mut c_void) -> c_int;
}

pub(super) struct Library(NonNull<c_void>);

impl Library {
    pub(super) fn open(name: &CStr) -> Result<Self, String> {
        // SAFETY: name is NUL-terminated and the flags are Linux loader flags.
        NonNull::new(unsafe { dlopen(name.as_ptr(), RTLD_NOW | RTLD_LOCAL) })
            .map(Self)
            .ok_or_else(|| format!("Cannot load {}: {}", name.to_string_lossy(), loader_error()))
    }

    pub(super) fn symbol(&self, name: &CStr) -> Result<*mut c_void, String> {
        // SAFETY: This library is open and name is NUL-terminated. Clear the
        // per-thread error first so a missing symbol gets the right diagnostic.
        let ptr = unsafe {
            dlerror();
            dlsym(self.0.as_ptr(), name.as_ptr())
        };
        if ptr.is_null() {
            return Err(format!(
                "Cannot resolve {}: {}",
                name.to_string_lossy(),
                loader_error()
            ));
        }
        Ok(ptr)
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: This object owns one dlopen reference.
        unsafe { dlclose(self.0.as_ptr()) };
    }
}

fn loader_error() -> String {
    // SAFETY: dlerror returns a NUL-terminated per-thread message or null.
    // Copy any message before making another loader call.
    let ptr = unsafe { dlerror() };
    if ptr.is_null() {
        return "dynamic loader returned no address".into();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

macro_rules! load_api {
    ($name:ident { $($symbol:ident($($arg:ty),* $(,)?) -> $result:ty;)+ }) => {
        #[allow(non_snake_case)]
        pub(super) struct $name {
            $(pub(super) $symbol: unsafe extern "C" fn($($arg),*) -> $result,)+
            _library: Library,
        }

        impl $name {
            pub(super) fn load(name: &CStr) -> Result<Self, String> {
                let library = Library::open(name)?;
                Ok(Self {
                    $($symbol: {
                        let name = CStr::from_bytes_with_nul(concat!(stringify!($symbol), "\0").as_bytes())
                            .expect("symbol names are C identifiers");
                        let ptr = library.symbol(name)?;
                        // SAFETY: On this ABI dlsym function addresses can be used as
                        // C function pointers. The declarations name NVIDIA's exact
                        // signatures and _library keeps their symbols loaded.
                        unsafe {
                            std::mem::transmute::<*mut std::ffi::c_void, unsafe extern "C" fn($($arg),*) -> $result>(ptr)
                        }
                    },)+
                    _library: library,
                })
            }
        }
    };
}

pub(super) use load_api;

pub(super) enum ContextTag {}
pub(super) enum StreamTag {}
pub(super) enum ModuleTag {}
pub(super) enum FunctionTag {}
pub(super) enum EventTag {}
pub(super) type ContextHandle = *mut ContextTag;
pub(super) type Stream = *mut StreamTag;
pub(super) type Module = *mut ModuleTag;
pub(super) type Function = *mut FunctionTag;
pub(super) type Event = *mut EventTag;
pub(super) type Address = u64;

#[repr(C)]
pub(super) struct Uuid(pub(super) [c_char; 16]);

load_api!(Driver {
    cuInit(c_uint) -> c_int;
    cuGetErrorName(c_int, *mut *const c_char) -> c_int;
    cuDriverGetVersion(*mut c_int) -> c_int;
    cuDeviceGetCount(*mut c_int) -> c_int;
    cuDeviceGet(*mut c_int, c_int) -> c_int;
    cuDeviceGetName(*mut c_char, c_int, c_int) -> c_int;
    cuDeviceGetAttribute(*mut c_int, c_int, c_int) -> c_int;
    cuDeviceGetUuid_v2(*mut Uuid, c_int) -> c_int;
    cuDeviceTotalMem_v2(*mut usize, c_int) -> c_int;
    cuCtxCreate_v2(*mut ContextHandle, c_uint, c_int) -> c_int;
    cuCtxGetCurrent(*mut ContextHandle) -> c_int;
    cuCtxPushCurrent_v2(ContextHandle) -> c_int;
    cuCtxPopCurrent_v2(*mut ContextHandle) -> c_int;
    cuCtxDestroy_v2(ContextHandle) -> c_int;
    cuMemGetInfo_v2(*mut usize, *mut usize) -> c_int;
    cuModuleLoadData(*mut Module, *const c_void) -> c_int;
    cuModuleGetFunction(*mut Function, Module, *const c_char) -> c_int;
    cuFuncGetAttribute(*mut c_int, c_int, Function) -> c_int;
    cuStreamCreate(*mut Stream, c_uint) -> c_int;
    cuStreamSynchronize(Stream) -> c_int;
    cuMemAlloc_v2(*mut Address, usize) -> c_int;
    cuMemAllocHost_v2(*mut *mut c_void, usize) -> c_int;
    cuMemcpyHtoD_v2(Address, *const c_void, usize) -> c_int;
    cuMemcpyDtoH_v2(*mut c_void, Address, usize) -> c_int;
    cuMemcpyHtoDAsync_v2(Address, *const c_void, usize, Stream) -> c_int;
    cuMemcpyDtoHAsync_v2(*mut c_void, Address, usize, Stream) -> c_int;
    cuEventCreate(*mut Event, c_uint) -> c_int;
    cuEventRecord(Event, Stream) -> c_int;
    cuEventElapsedTime(*mut c_float, Event, Event) -> c_int;
    cuLaunchKernel(
        Function, c_uint, c_uint, c_uint, c_uint, c_uint, c_uint, c_uint,
        Stream, *mut *mut c_void, *mut *mut c_void,
    ) -> c_int;
});

#[cfg(test)]
mod tests {
    use std::ptr::null;

    use super::{Library, NonNull, RTLD_LOCAL, RTLD_NOW, dlopen};

    #[test]
    fn missing_library_names_the_requested_path() {
        let name = c"/proc/self/hydroflow-test-absent-cuda.so";
        let error = Library::open(name).err().expect("library must be absent");
        assert!(error.starts_with("Cannot load /proc/self/hydroflow-test-absent-cuda.so:"));
    }

    #[test]
    fn missing_symbol_names_the_requested_entry_point() {
        // SAFETY: A null name asks dlopen for the process's global symbol scope.
        let handle = unsafe { dlopen(null(), RTLD_NOW | RTLD_LOCAL) };
        let library = Library(NonNull::new(handle).expect("open process symbols"));
        let error = library
            .symbol(c"hydroflow_absent_cuda_driver_test_symbol")
            .unwrap_err();
        assert!(error.starts_with("Cannot resolve hydroflow_absent_cuda_driver_test_symbol:"));
    }
}
