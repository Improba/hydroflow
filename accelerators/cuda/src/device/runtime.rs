//! Own the CUDA context and all its resources. Device code uses only rows
//! and typed step parameters. Native handles stay inside this module.

use std::cell::Cell;
use std::ffi::c_int;
use std::mem::{size_of, size_of_val, swap};
use std::ptr::{from_mut, null_mut};
use std::slice;

use serde_json::Value;

use super::{BLOCK, Measurements, Row, nonnegative};

mod driver;
mod ffi;
mod nvrtc;

#[cfg(test)]
mod tests;

use driver::{Context, call};
use ffi::{Address, Driver, Event, Function, Stream};

const CU_STREAM_NON_BLOCKING: u32 = 1;
const CU_EVENT_DEFAULT: u32 = 0;
const CU_FUNC_ATTRIBUTE_MAX_THREADS_PER_BLOCK: c_int = 0;

pub(super) struct Adapter {
    pub(super) name: String,
    pub(super) architecture: String,
    pub(super) properties: Value,
}

pub(super) struct Layout {
    pub(super) compact: bool,
    pub(super) rows: usize,
    pub(super) perimeter_rows: usize,
    pub(super) summary_rows: usize,
    pub(super) blocks: u32,
    pub(super) nx: u32,
    pub(super) ny: u32,
    pub(super) gravity: f64,
    pub(super) dry: f64,
    pub(super) memory_bytes: u64,
}

pub(super) struct Runtime {
    context: Context,
    resident: Resident,
    layout: Layout,
    failed: Cell<bool>,
    packed_len: Option<usize>,
}

// SAFETY: Runtime uniquely owns its context and is not Sync. The CUDA context
// can be made current on a different thread. Each operation pushes and pops it
// on the calling thread, and DMA only uses memory owned by that context.
unsafe impl Send for Runtime {}

struct Resident {
    stream: Stream,
    function: Function,
    events: [Event; 4],
    current: Address,
    next: Address,
    bed: Address,
    perimeter: Address,
    manning: Address,
    slots: Address,
    summary: Address,
    count: Address,
    packed: Address,
    upload: *mut Row,
    download: *mut Row,
}

impl Runtime {
    pub(super) fn new(
        layout: Layout,
        initial: &[Row],
        bed: &[Row],
        manning: &[f64],
        slots: &[u32],
    ) -> Result<(Self, Adapter, Value), String> {
        let (api, device, adapter) = Driver::open_device(layout.blocks)?;
        let (ptx, compiler) = nvrtc::compile(&adapter.architecture)?;
        let context = Context::new(api, device)?;
        let resident = context.with_current(|| {
            let api = &context.api;
            let (mut available, mut total) = (0, 0);
            let mut module = null_mut();
            let mut function = null_mut();
            let mut threads = 0;
            // SAFETY: The private context is current, the outputs are writable,
            // and PTX and the kernel name are live NUL-terminated strings.
            call!(api, cuModuleLoadData(&mut module, ptx.as_ptr().cast()))?;
            call!(
                api,
                cuModuleGetFunction(&mut function, module, c"advance".as_ptr())
            )?;
            call!(
                api,
                cuFuncGetAttribute(
                    &mut threads,
                    CU_FUNC_ATTRIBUTE_MAX_THREADS_PER_BLOCK,
                    function
                )
            )?;
            if threads < BLOCK as c_int {
                return Err(format!(
                    "The CUDA kernel requires {BLOCK} threads per block"
                ));
            }
            call!(api, cuMemGetInfo_v2(&mut available, &mut total))?;
            if layout.memory_bytes > available as u64 {
                return Err(format!(
                    "CUDA buffers need {} bytes, with {available} available",
                    layout.memory_bytes
                ));
            }

            // Synchronous HtoD copies release the host inputs on return.
            // Synchronize their default stream explicitly before using the
            // data on our non-blocking stream.
            let current = upload_initial(api, initial)?;
            let bed = upload_initial(api, bed)?;
            let manning = upload_initial(api, manning)?;
            let slots = upload_initial(api, slots)?;
            call!(api, cuStreamSynchronize(null_mut()))?;

            let mut stream = null_mut();
            let mut events = [null_mut(); 4];
            // SAFETY: The context is current and the output handles are writable.
            call!(api, cuStreamCreate(&mut stream, CU_STREAM_NON_BLOCKING))?;
            for event in &mut events {
                call!(api, cuEventCreate(event, CU_EVENT_DEFAULT))?;
            }

            // The kernel writes every next-state row, block summary and unique
            // edge slot. Perimeter rows are copied before each kernel launch.
            let next = alloc(api, layout.rows * size_of::<Row>())?;
            // Contiguous rows: perimeter | optional counter | summaries |
            // optional indexed state. Device::new bounds the whole allocation.
            // Each upload resets the counter. Each summary read includes it.
            let prefix = usize::from(layout.compact);
            let extra = if layout.compact { layout.rows } else { 0 };
            let rows = layout.perimeter_rows + prefix + layout.summary_rows + extra;
            let perimeter = alloc(api, rows * size_of::<Row>())?;
            let after = |base: Address, n: usize| base + (n * size_of::<Row>()) as u64;
            let summary = after(perimeter, layout.perimeter_rows + prefix);
            let (count, packed) = if layout.compact {
                (
                    after(perimeter, layout.perimeter_rows),
                    after(summary, layout.summary_rows),
                )
            } else {
                (0, 0)
            };
            let upload = pinned_rows(api, layout.perimeter_rows + prefix)?;
            #[cfg(test)]
            tests::fail_at(tests::Fault::PartialInitialization)?;
            let download = pinned_rows(api, layout.summary_rows + prefix)?;
            Ok(Resident {
                stream,
                function,
                events,
                current,
                next,
                bed,
                perimeter,
                manning,
                slots,
                summary,
                count,
                packed,
                upload,
                download,
            })
        })?;
        Ok((
            Self {
                context,
                resident,
                layout,
                failed: Cell::new(false),
                packed_len: None,
            },
            adapter,
            compiler,
        ))
    }

    pub(super) fn layout(&self) -> &Layout {
        &self.layout
    }

    pub(super) fn step(
        &mut self,
        perimeter: &[Row],
        dt: f64,
        cx: f64,
        cy: f64,
        measurements: &mut Measurements,
    ) -> Result<&[Row], String> {
        if perimeter.len() != self.layout.perimeter_rows {
            return Err(format!(
                "CUDA perimeter needs {} rows",
                self.layout.perimeter_rows
            ));
        }
        self.run(|api| {
            let submitted =
                self.resident
                    .enqueue(api, &self.layout, perimeter, dt, cx, cy, measurements);
            // SAFETY: This live stream belongs to the current context. Wait
            // even after a failed submission. A CUDA error disables further use.
            let completed = call!(api, cuStreamSynchronize(self.resident.stream));
            #[cfg(test)]
            tests::record_failed_step_sync(&submitted, &completed);
            submitted?;
            completed?;

            let [start_upload, start_kernel, start_download, end_download] = self.resident.events;
            measurements.upload_ns += event_ns(api, start_upload, start_kernel)?;
            measurements.kernel_ns += event_ns(api, start_kernel, start_download)?;
            measurements.download_ns += event_ns(api, start_download, end_download)?;
            Ok(())
        })?;

        // SAFETY: Successful stream completion initialized every row via the
        // DtoH copy. The slice borrows the runtime until the caller finishes.
        let prefix = usize::from(self.layout.compact);
        let rows = unsafe {
            slice::from_raw_parts(self.resident.download, self.layout.summary_rows + prefix)
        };
        if self.layout.compact {
            let count = rows[0][0].to_bits() as usize;
            if count > self.layout.rows {
                self.failed.set(true);
                return Err("CUDA observation count exceeds the grid".into());
            }
            self.packed_len = Some(count);
        }
        Ok(&rows[prefix..])
    }

    pub(super) fn accept_step(&mut self) {
        swap(&mut self.resident.current, &mut self.resident.next);
    }

    pub(super) fn read(&self, output: &mut [Row]) -> Result<Option<usize>, String> {
        if output.len() != self.layout.rows {
            return Err(format!("CUDA save needs {} state rows", self.layout.rows));
        }
        // The initial (or resumed) state always comes from the dense buffer.
        let (source, len) = match self.packed_len {
            Some(n) => (self.resident.packed, n),
            None => (self.resident.current, self.layout.rows),
        };
        let output = &mut output[..len];
        self.run(|api| {
            if len == 0 {
                return Ok(());
            }
            // SAFETY: Both dense and packed device buffers have room for the
            // entire grid. Publication follows successful stream sync. The
            // synchronous copy fills just the requested prefix.
            call!(
                api,
                cuMemcpyDtoH_v2(output.as_mut_ptr().cast(), source, size_of_val(output))
            )
        })?;
        Ok(self.packed_len)
    }

    fn run<T>(&self, operation: impl FnOnce(&Driver) -> Result<T, String>) -> Result<T, String> {
        if self.failed.get() {
            return Err("CUDA session cannot continue after a driver failure".into());
        }
        let result = self.context.with_current(|| operation(&self.context.api));
        if result.is_err() {
            self.failed.set(true);
        }
        result
    }
}

impl Resident {
    #[allow(clippy::too_many_arguments)]
    fn enqueue(
        &self,
        api: &Driver,
        layout: &Layout,
        perimeter: &[Row],
        mut dt: f64,
        mut cx: f64,
        mut cy: f64,
        m: &mut Measurements,
    ) -> Result<(), String> {
        let [start_upload, start_kernel, start_download, end_download] = self.events;
        // SAFETY: The previous step has completed and the privately allocated
        // upload region matches the length of the caller's separate slice.
        unsafe {
            perimeter
                .as_ptr()
                .copy_to_nonoverlapping(self.upload, perimeter.len());
            if layout.compact {
                // In compact mode the pinned allocation has one extra row.
                self.upload.add(perimeter.len()).write([0.0; 4]);
            }
        };
        let bytes = size_of_val(perimeter) + usize::from(layout.compact) * size_of::<Row>();
        // SAFETY: All handles belong to the current context. The pinned copies
        // stay valid throughout DMA and can be reused only after stream sync.
        call!(api, cuEventRecord(start_upload, self.stream))?;
        call!(
            api,
            cuMemcpyHtoDAsync_v2(self.perimeter, self.upload.cast(), bytes, self.stream)
        )?;
        m.step_upload_bytes = m.step_upload_bytes.saturating_add(bytes as u64);
        call!(api, cuEventRecord(start_kernel, self.stream))?;

        let [
            mut cells,
            mut bed,
            mut perimeter,
            mut manning,
            mut slots,
            mut next,
            mut summary,
        ] = [
            self.current,
            self.bed,
            self.perimeter,
            self.manning,
            self.slots,
            self.next,
            self.summary,
        ];
        let Layout {
            mut nx,
            mut ny,
            mut gravity,
            mut dry,
            ..
        } = *layout;
        let mut count = self.count;
        let mut packed = self.packed;
        let mut params = [
            from_mut(&mut cells).cast(),
            from_mut(&mut bed).cast(),
            from_mut(&mut perimeter).cast(),
            from_mut(&mut manning).cast(),
            from_mut(&mut slots).cast(),
            from_mut(&mut next).cast(),
            from_mut(&mut summary).cast(),
            from_mut(&mut nx).cast(),
            from_mut(&mut ny).cast(),
            from_mut(&mut gravity).cast(),
            from_mut(&mut dry).cast(),
            from_mut(&mut dt).cast(),
            from_mut(&mut cx).cast(),
            from_mut(&mut cy).cast(),
            from_mut(&mut count).cast(),
            from_mut(&mut packed).cast(),
        ];
        // SAFETY: The driver copies these arguments during launch. Order and
        // sizes match advance in step.cu. Rows have the double4 stride, device
        // allocations are aligned and distinct, and grid and slots were checked.
        call!(
            api,
            cuLaunchKernel(
                self.function,
                layout.blocks,
                1,
                1,
                BLOCK,
                1,
                1,
                0,
                self.stream,
                params.as_mut_ptr(),
                null_mut()
            )
        )?;
        m.launches = m.launches.saturating_add(1);

        let bytes = (layout.summary_rows + usize::from(layout.compact)) * size_of::<Row>();
        let source = if layout.compact {
            self.count
        } else {
            self.summary
        };
        // SAFETY: The stream orders the read after the kernel. Both transfer
        // regions contain the requested byte count and belong to the live context.
        call!(api, cuEventRecord(start_download, self.stream))?;
        call!(
            api,
            cuMemcpyDtoHAsync_v2(self.download.cast(), source, bytes, self.stream)
        )?;
        m.step_download_bytes = m.step_download_bytes.saturating_add(bytes as u64);
        #[cfg(test)]
        tests::fail_at(tests::Fault::DownloadSubmitted)?;
        call!(api, cuEventRecord(end_download, self.stream))
    }
}

fn alloc(api: &Driver, bytes: usize) -> Result<Address, String> {
    let mut address = 0;
    // SAFETY: The private owning context is current and the output is writable.
    call!(api, cuMemAlloc_v2(&mut address, bytes))?;
    if address == 0 {
        return Err("CUDA returned a null device address".into());
    }
    Ok(address)
}

fn pinned_rows(api: &Driver, len: usize) -> Result<*mut Row, String> {
    let mut address = null_mut();
    // SAFETY: Length was bounded by Device::new. cuMemAllocHost allocations
    // are reclaimed on destruction of this private context.
    call!(api, cuMemAllocHost_v2(&mut address, len * size_of::<Row>()))?;
    if address.is_null() {
        return Err("CUDA returned a null pinned host address".into());
    }
    Ok(address.cast())
}

fn upload_initial<T>(api: &Driver, data: &[T]) -> Result<Address, String> {
    let bytes = size_of_val(data);
    let address = alloc(api, bytes)?;
    // SAFETY: Called only on initialized slices of Row, f64 or u32, which
    // have no padding. The destination has the same size as the source.
    call!(api, cuMemcpyHtoD_v2(address, data.as_ptr().cast(), bytes))?;
    Ok(address)
}

fn event_ns(api: &Driver, start: Event, end: Event) -> Result<f64, String> {
    let mut ms = 0.0;
    // SAFETY: Both events were recorded and completed on the current context's stream.
    call!(api, cuEventElapsedTime(&mut ms, start, end))?;
    if !nonnegative(f64::from(ms)) {
        return Err("CUDA returned an invalid event duration".into());
    }
    Ok(f64::from(ms) * 1_000_000.0)
}
