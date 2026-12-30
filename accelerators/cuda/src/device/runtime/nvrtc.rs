use std::ffi::{CStr, CString, c_char, c_int};
use std::ptr::{null, null_mut};

use serde_json::{Value, json};

use super::ffi::{Library, load_api};

pub(super) enum ProgramTag {}
type ProgramHandle = *mut ProgramTag;
type OutputSize = unsafe extern "C" fn(ProgramHandle, *mut usize) -> c_int;
type OutputCopy = unsafe extern "C" fn(ProgramHandle, *mut c_char) -> c_int;

load_api!(Nvrtc {
    nvrtcVersion(*mut c_int, *mut c_int) -> c_int;
    nvrtcGetErrorString(c_int) -> *const c_char;
    nvrtcCreateProgram(
        *mut ProgramHandle, *const c_char, *const c_char, c_int,
        *const *const c_char, *const *const c_char,
    ) -> c_int;
    nvrtcDestroyProgram(*mut ProgramHandle) -> c_int;
    nvrtcCompileProgram(ProgramHandle, c_int, *const *const c_char) -> c_int;
    nvrtcGetPTXSize(ProgramHandle, *mut usize) -> c_int;
    nvrtcGetPTX(ProgramHandle, *mut c_char) -> c_int;
    nvrtcGetProgramLogSize(ProgramHandle, *mut usize) -> c_int;
    nvrtcGetProgramLog(ProgramHandle, *mut c_char) -> c_int;
});

pub(super) fn compile(arch: &str) -> Result<(CString, Value), String> {
    compile_source(arch, include_str!("../../step.cu"))
}

fn compile_source(arch: &str, source: &str) -> Result<(CString, Value), String> {
    let api = Nvrtc::load(c"libnvrtc.so.12")?;
    let (mut major, mut minor) = (0, 0);
    // SAFETY: Both version outputs are writable.
    api.check("nvrtcVersion", unsafe {
        (api.nvrtcVersion)(&mut major, &mut minor)
    })?;
    if major != 12 {
        return Err(format!("Expected NVRTC 12, loaded NVRTC {major}.{minor}"));
    }

    let source = CString::new(source).map_err(|e| e.to_string())?;
    let mut raw = null_mut::<ProgramTag>();
    // SAFETY: The source and name are valid C strings. No headers are provided.
    api.check("nvrtcCreateProgram", unsafe {
        (api.nvrtcCreateProgram)(
            &mut raw,
            source.as_ptr(),
            c"step.cu".as_ptr(),
            0,
            null(),
            null(),
        )
    })?;
    if raw.is_null() {
        return Err("NVRTC returned a null program".into());
    }
    let program = Program { api: &api, raw };

    let architecture =
        CString::new(format!("--gpu-architecture={arch}")).map_err(|e| e.to_string())?;
    let options = [
        c"-fmad=false".as_ptr(),
        c"-prec-div=true".as_ptr(),
        c"-prec-sqrt=true".as_ptr(),
        c"-ftz=false".as_ptr(),
        architecture.as_ptr(),
    ];
    // SAFETY: program owns a live NVRTC handle. All options are live C strings.
    let status =
        unsafe { (api.nvrtcCompileProgram)(program.raw, options.len() as c_int, options.as_ptr()) };
    if let Err(error) = api.check("nvrtcCompileProgram", status) {
        let log = program
            .output(api.nvrtcGetProgramLogSize, api.nvrtcGetProgramLog)
            .map(|log| log.to_string_lossy().into_owned())
            .unwrap_or_else(|e| format!("Cannot read compiler log: {e}"));
        return Err(format!(
            "NVRTC advance compilation failed for {arch}: {error}\n{log}"
        ));
    }
    let ptx = program.output(api.nvrtcGetPTXSize, api.nvrtcGetPTX)?;
    Ok((
        ptx,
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

impl Nvrtc {
    fn check(&self, operation: &str, status: c_int) -> Result<(), String> {
        if status == 0 {
            return Ok(());
        }
        // SAFETY: The documented error decoder accepts any NVRTC result code.
        let message = unsafe { (self.nvrtcGetErrorString)(status) };
        let text = if message.is_null() {
            "unknown NVRTC error".into()
        } else {
            // SAFETY: NVRTC owns this NUL-terminated string while it is loaded.
            unsafe { CStr::from_ptr(message) }.to_string_lossy()
        };
        Err(format!("{operation} failed ({status}, {text})"))
    }
}

struct Program<'a> {
    api: &'a Nvrtc,
    raw: ProgramHandle,
}

impl Program<'_> {
    fn output(&self, size: OutputSize, copy: OutputCopy) -> Result<CString, String> {
        let mut bytes = 0;
        // SAFETY: These pairs are only called with their matching NVRTC
        // PTX or log output routines. The program and size output are valid.
        self.api
            .check("NVRTC output size", unsafe { size(self.raw, &mut bytes) })?;
        let mut output = Vec::<u8>::new();
        output.try_reserve_exact(bytes).map_err(|e| e.to_string())?;
        output.resize(bytes, 0);
        if output.is_empty() {
            return Err("NVRTC returned an empty output buffer size".into());
        }
        // SAFETY: The buffer has the size reported above, including the NUL.
        self.api.check("NVRTC output copy", unsafe {
            copy(self.raw, output.as_mut_ptr().cast())
        })?;
        CString::from_vec_with_nul(output).map_err(|e| e.to_string())
    }
}

impl Drop for Program<'_> {
    fn drop(&mut self) {
        // SAFETY: Destroy our program before releasing the NVRTC library.
        unsafe { (self.api.nvrtcDestroyProgram)(&mut self.raw) };
    }
}

#[cfg(test)]
mod tests {
    use super::compile_source;

    #[test]
    #[ignore = "requires NVRTC 12"]
    fn rejected_source_returns_nvrtc_diagnostic() {
        let error =
            compile_source("compute_75", "#error hydroflow_invalid_cuda_source").unwrap_err();
        assert!(error.contains("NVRTC_ERROR_COMPILATION"), "{error}");
        assert!(error.contains("hydroflow_invalid_cuda_source"), "{error}");
        let (ptx, _) = compile_source("compute_75", "extern \"C\" __global__ void advance() {}")
            .expect("NVRTC can compile another program after the rejection");
        assert!(ptx.to_string_lossy().contains(".entry advance("));
    }
}
