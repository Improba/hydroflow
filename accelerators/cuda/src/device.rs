use std::cell::Cell;
use std::mem::{replace, size_of, size_of_val, swap};
use std::ptr::NonNull;
use std::sync::Arc;
use std::time::Instant;

use cudarc::driver::{
    CudaContext, CudaEvent, CudaFunction, CudaSlice, CudaStream, DevicePtr, DriverError,
    LaunchConfig, PinnedHostSlice, PushKernelArg, result, sys,
};
use serde_json::{Value, json};

mod runtime;

const BLOCK: u32 = 128;
type Row = [f64; 4];

pub(crate) struct Device {
    stream: Arc<CudaStream>,
    function: CudaFunction,
    current: CudaSlice<Row>,
    next: CudaSlice<Row>,
    bed: CudaSlice<Row>,
    perimeter: CudaSlice<Row>,
    manning: CudaSlice<f64>,
    slots: CudaSlice<u32>,
    summary: CudaSlice<Row>,
    upload: PinnedHostSlice<Row>,
    download: Readback,
    edges: Vec<Row>,
    events: [CudaEvent; 4],
    launch: LaunchConfig,
    nx: u32,
    ny: u32,
    gravity: f64,
    dry: f64,
    name: String,
    adapter: Value,
    compiler: Value,
    measurements: Measurements,
}

#[derive(Default)]
struct Measurements {
    launches: u64,
    initial_upload_bytes: u64,
    step_upload_bytes: u64,
    step_download_bytes: u64,
    saved_bytes: Cell<u64>,
    setup_ns: u64,
    step_ns: u64,
    save_ns: Cell<u64>,
    upload_ns: f64,
    kernel_ns: f64,
    download_ns: f64,
}

impl Device {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        nx: usize,
        ny: usize,
        gravity: f64,
        dry: f64,
        initial: &[Row],
        bed: &[Row],
        manning: &[f64],
        indices: &[u32],
    ) -> Result<Self, String> {
        let start = Instant::now();
        let cells = nx
            .checked_mul(ny)
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n != 0)
            .ok_or("CUDA grid cell count must be a positive u32")?;
        let rows = cells as usize;
        if initial.len() != rows || bed.len() != rows || manning.len() != rows {
            return Err(format!(
                "CUDA state, bed and Manning buffers each need {cells} rows"
            ));
        }
        if !nonnegative(gravity) || gravity == 0.0 || !nonnegative(dry) {
            return Err("Invalid CUDA gravity or dry threshold".into());
        }
        if !initial.iter().all(valid_state)
            || bed.iter().flatten().any(|v| !v.is_finite())
            || !manning.iter().copied().all(nonnegative)
        {
            return Err("Invalid CUDA initial state, bed data or Manning coefficient".into());
        }
        let perimeter_rows = nx
            .checked_add(ny)
            .and_then(|n| n.checked_mul(2))
            .and_then(|n| u32::try_from(n).ok())
            .ok_or("CUDA perimeter length exceeds u32")? as usize;
        let blocks = cells.div_ceil(BLOCK);
        if indices.len() > rows || indices.iter().any(|&i| i >= cells) {
            return Err("CUDA edge cell indices exceed the grid".into());
        }
        let summary_rows = (blocks as usize)
            .checked_add(indices.len())
            .ok_or("CUDA summary length exceeds the host address range")?;
        let memory_bytes = u64::from(cells)
            * (3 * size_of::<Row>() + size_of::<f64>() + size_of::<u32>()) as u64
            + (perimeter_rows as u64 + summary_rows as u64) * size_of::<Row>() as u64;
        if memory_bytes >= isize::MAX as u64 {
            return Err("CUDA buffers exceed the host address range".into());
        }

        let mut slots = Vec::new();
        slots.try_reserve_exact(rows).map_err(|e| e.to_string())?;
        slots.resize(rows, 0u32);
        let mut edges = Vec::new();
        edges
            .try_reserve_exact(indices.len())
            .map_err(|e| e.to_string())?;
        for (i, &cell) in indices.iter().enumerate() {
            if replace(&mut slots[cell as usize], (i + 1) as u32) != 0 {
                return Err(format!("Duplicate CUDA edge cell {cell}"));
            }
            edges.push(initial[cell as usize]);
        }

        runtime::load_driver()?;
        if CudaContext::device_count().map_err(cuda_error)? == 0 {
            return Err("No CUDA device is visible".into());
        }
        let context = CudaContext::new(0).map_err(cuda_error)?;
        let name = context.name().map_err(cuda_error)?;
        let adapter = runtime::adapter(&context, &name, blocks)?;
        let (function, compiler) = runtime::compile(&context)?;
        if function.max_threads_per_block().map_err(cuda_error)? < BLOCK as i32 {
            return Err(format!(
                "The CUDA kernel requires {BLOCK} threads per block"
            ));
        }
        let (available, _) = context.mem_get_info().map_err(cuda_error)?;
        if memory_bytes > available as u64 {
            return Err(format!(
                "CUDA buffers need {memory_bytes} bytes, with {available} available"
            ));
        }

        // SAFETY: All allocations are private to this device and used on its one stream.
        // Every step and initialization synchronize before exposing results or reuse.
        unsafe { context.disable_event_tracking() };
        let stream = context.new_stream().map_err(cuda_error)?;
        let upload_initial = || -> Result<_, DriverError> {
            Ok((
                stream.clone_htod(initial)?,
                stream.clone_htod(bed)?,
                stream.clone_htod(manning)?,
                stream.clone_htod(&slots)?,
            ))
        };
        let uploaded = upload_initial();
        // Keep the host inputs alive until all scheduled copies have completed.
        let completed = stream.synchronize();
        let (current, fixed_bed, roughness, edge_slots) = uploaded.map_err(cuda_error)?;
        completed.map_err(cuda_error)?;
        let alloc = |n| stream.alloc_zeros::<Row>(n).map_err(cuda_error);
        let next = alloc(rows)?;
        let perimeter = alloc(perimeter_rows)?;
        let summary = alloc(summary_rows)?;
        let upload = pinned_upload(&context, perimeter_rows)?;
        let download = Readback::new(&stream, summary_rows)?;
        let event = || {
            context
                .new_event(Some(sys::CUevent_flags::CU_EVENT_DEFAULT))
                .map_err(cuda_error)
        };
        let events = [event()?, event()?, event()?, event()?];
        stream.synchronize().map_err(cuda_error)?;

        Ok(Self {
            stream,
            function,
            current,
            next,
            bed: fixed_bed,
            perimeter,
            manning: roughness,
            slots: edge_slots,
            summary,
            upload,
            download,
            edges,
            events,
            launch: LaunchConfig {
                grid_dim: (blocks, 1, 1),
                block_dim: (BLOCK, 1, 1),
                shared_mem_bytes: 0,
            },
            nx: nx as u32,
            ny: ny as u32,
            gravity,
            dry,
            name,
            adapter,
            compiler,
            measurements: Measurements {
                initial_upload_bytes: (size_of_val(initial)
                    + size_of_val(bed)
                    + size_of_val(manning)
                    + size_of_val(slots.as_slice())) as u64,
                setup_ns: elapsed_ns(start),
                ..Measurements::default()
            },
        })
    }

    pub(crate) fn step(
        &mut self,
        perimeter: &[Row],
        dt: f64,
        cx: f64,
        cy: f64,
    ) -> Result<[f64; 2], String> {
        let start = Instant::now();
        if perimeter.len() != self.perimeter.len() {
            return Err(format!(
                "CUDA perimeter needs {} rows",
                self.perimeter.len()
            ));
        }
        if ![dt, cx, cy].iter().all(|v| v.is_finite() && *v > 0.0)
            || perimeter.iter().flatten().any(|v| !v.is_finite())
        {
            return Err("Invalid CUDA step parameters or perimeter flux".into());
        }
        let submitted = self.enqueue_step(perimeter, dt, cx, cy);
        // Wait even if a submission failed after enqueuing a host transfer.
        let completed = self.stream.synchronize().map_err(cuda_error);
        submitted?;
        completed?;

        let [start_upload, start_kernel, start_download, end_download] = &self.events;
        let m = &mut self.measurements;
        m.upload_ns += event_ns(start_upload, start_kernel)?;
        m.kernel_ns += event_ns(start_kernel, start_download)?;
        m.download_ns += event_ns(start_download, end_download)?;
        let (summaries, edges) = self
            .download
            .rows()
            .split_at(self.launch.grid_dim.0 as usize);
        let maxima = check_summaries(summaries, self.current.len())?;
        if let Some(slot) = edges.iter().position(|row| !valid_state(row)) {
            return Err(format!(
                "CUDA advance returned invalid state for edge slot {slot}"
            ));
        }
        self.edges.copy_from_slice(edges);
        swap(&mut self.current, &mut self.next);
        m.step_ns = m.step_ns.saturating_add(elapsed_ns(start));
        Ok(maxima)
    }

    fn enqueue_step(&mut self, perimeter: &[Row], dt: f64, cx: f64, cy: f64) -> Result<(), String> {
        let stream = &self.stream;
        let [start_upload, start_kernel, start_download, end_download] = &self.events;
        self.upload
            .as_mut_slice()
            .map_err(cuda_error)?
            .copy_from_slice(perimeter);
        start_upload.record(stream).map_err(cuda_error)?;
        stream
            .memcpy_htod(&self.upload, &mut self.perimeter)
            .map_err(cuda_error)?;
        let m = &mut self.measurements;
        m.step_upload_bytes = m
            .step_upload_bytes
            .saturating_add(size_of_val(perimeter) as u64);
        start_kernel.record(stream).map_err(cuda_error)?;

        let mut args = stream.launch_builder(&self.function);
        args.arg(&self.current)
            .arg(&self.bed)
            .arg(&self.perimeter)
            .arg(&self.manning)
            .arg(&self.slots)
            .arg(&mut self.next)
            .arg(&mut self.summary)
            .arg(&self.nx)
            .arg(&self.ny)
            .arg(&self.gravity)
            .arg(&self.dry)
            .arg(&dt)
            .arg(&cx)
            .arg(&cy);
        // SAFETY: Arguments match advance's ABI. Device allocations are aligned, row stride
        // matches double4 and lengths were checked for this grid. Padded lanes are guarded
        // by the kernel. Writable buffers are distinct and each positive slot is unique.
        unsafe { args.launch(self.launch) }.map_err(cuda_error)?;
        m.launches = m.launches.saturating_add(1);
        start_download.record(stream).map_err(cuda_error)?;
        self.download.enqueue(&self.summary)?;
        m.step_download_bytes = m
            .step_download_bytes
            .saturating_add((self.summary.len() * size_of::<Row>()) as u64);
        end_download.record(stream).map_err(cuda_error)
    }

    pub(crate) fn edges(&self) -> &[Row] {
        &self.edges
    }

    pub(crate) fn read(&self, output: &mut [Row]) -> Result<(), String> {
        let start = Instant::now();
        if output.len() != self.current.len() {
            return Err(format!("CUDA save needs {} state rows", self.current.len()));
        }
        self.stream.context().bind_to_thread().map_err(cuda_error)?;
        let (source, _record) = self.current.device_ptr(&self.stream);
        // SAFETY: Initialization and steps synchronize before publishing current. Source and
        // destination contain the same number of rows. This copy completes before returning.
        unsafe { result::memcpy_dtoh_sync(output, source) }.map_err(cuda_error)?;
        let m = &self.measurements;
        m.saved_bytes.set(
            m.saved_bytes
                .get()
                .saturating_add(size_of_val(output) as u64),
        );
        m.save_ns
            .set(m.save_ns.get().saturating_add(elapsed_ns(start)));
        Ok(())
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn stats(&self) -> Value {
        let m = &self.measurements;
        json!({
            "adapter": self.adapter,
            "compiler": self.compiler,
            "precision": "f64",
            "launch_count": m.launches,
            "upload_bytes": m.initial_upload_bytes.saturating_add(m.step_upload_bytes),
            "download_bytes": m.step_download_bytes.saturating_add(m.saved_bytes.get()),
            "initial_upload_bytes": m.initial_upload_bytes,
            "perimeter_upload_bytes": m.step_upload_bytes,
            "summary_download_bytes": m.step_download_bytes,
            "full_state_download_bytes": m.saved_bytes.get(),
            "timing_source": "CUDA stream events and host monotonic clock",
            "kernel_ns": m.kernel_ns,
            "device_ns": {"upload": m.upload_ns, "kernel": m.kernel_ns, "download": m.download_ns},
            "host_ns": {"setup_wall": m.setup_ns, "step_wall": m.step_ns, "save_wall": m.save_ns.get()},
        })
    }
}

fn pinned_upload(context: &Arc<CudaContext>, rows: usize) -> Result<PinnedHostSlice<Row>, String> {
    // SAFETY: The caller checked the size and the rows are initialized before use as a slice.
    let mut buffer = unsafe { context.alloc_pinned::<Row>(rows) }.map_err(cuda_error)?;
    let ptr = buffer.as_mut_ptr().map_err(cuda_error)?;
    // SAFETY: The pointer addresses the allocated rows. Zero bytes are valid f64 values.
    unsafe { ptr.write_bytes(0, rows) };
    Ok(buffer)
}

struct Readback {
    stream: Arc<CudaStream>,
    ptr: NonNull<Row>,
    len: usize,
}

// SAFETY: The allocation is owned by Readback and the stream can be bound on any thread.
unsafe impl Send for Readback {}

impl Readback {
    fn new(stream: &Arc<CudaStream>, len: usize) -> Result<Self, String> {
        // SAFETY: The allocation is sized for len rows, and flags 0 keep CPU reads cacheable.
        let allocated =
            unsafe { result::malloc_host(len * size_of::<Row>(), 0) }.map_err(cuda_error)?;
        let ptr =
            NonNull::<Row>::new(allocated.cast()).ok_or("CUDA returned a null readback buffer")?;
        // SAFETY: CUDA host memory is aligned and can hold len rows. All-zero bytes form valid f64s.
        unsafe { ptr.as_ptr().write_bytes(0, len) };
        Ok(Self {
            stream: stream.clone(),
            ptr,
            len,
        })
    }

    fn enqueue(&mut self, source: &CudaSlice<Row>) -> Result<(), String> {
        let (source, _record) = source.device_ptr(&self.stream);
        // SAFETY: Source is the same size as this allocation and lives on its stream.
        // The owner synchronizes after submission and before examining or reusing the rows.
        unsafe {
            sys::cuMemcpyDtoHAsync_v2(
                self.ptr.as_ptr().cast(),
                source,
                self.len * size_of::<Row>(),
                self.stream.cu_stream(),
            )
        }
        .result()
        .map_err(cuda_error)
    }

    fn rows(&self) -> &[Row] {
        // SAFETY: This private accessor is used after a successful stream synchronization.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl Drop for Readback {
    fn drop(&mut self) {
        let _ = self.stream.synchronize();
        // SAFETY: This is the original CUDA host pointer and no later work can use it.
        let _ = unsafe { result::free_host(self.ptr.as_ptr().cast()) };
    }
}

fn nonnegative(v: f64) -> bool {
    v.is_finite() && v >= 0.0
}

fn valid_state(row: &Row) -> bool {
    nonnegative(row[0]) && row[1..].iter().all(|v| v.is_finite())
}

fn check_summaries(summaries: &[Row], cells: usize) -> Result<[f64; 2], String> {
    let mut maxima = [0.0f64; 2];
    for (block, &[x, y, bad, flag]) in summaries.iter().enumerate() {
        if bad >= 1.0 && bad <= cells as f64 && bad.fract() == 0.0 {
            return Err(format!(
                "CUDA advance rejected cell {} (flag {flag})",
                bad as usize - 1
            ));
        }
        if bad != 0.0 || flag != 0.0 || !nonnegative(x) || !nonnegative(y) {
            return Err(format!(
                "CUDA advance returned an invalid summary for block {block}"
            ));
        }
        maxima = [maxima[0].max(x), maxima[1].max(y)];
    }
    Ok(maxima)
}

fn event_ns(start: &CudaEvent, end: &CudaEvent) -> Result<f64, String> {
    // SAFETY: Events belong to the same context and the caller synchronized their stream.
    let ms =
        unsafe { result::event::elapsed(start.cu_event(), end.cu_event()) }.map_err(cuda_error)?;
    if !nonnegative(f64::from(ms)) {
        return Err("CUDA returned an invalid event duration".into());
    }
    Ok(f64::from(ms) * 1_000_000.0)
}

fn cuda_error(error: DriverError) -> String {
    format!("CUDA resident advance failed: {error}")
}

fn elapsed_ns(start: Instant) -> u64 {
    start.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64
}
