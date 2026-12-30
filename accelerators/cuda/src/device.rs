use std::cell::Cell;
use std::mem::{replace, size_of, size_of_val};
use std::time::Instant;

use serde_json::{Value, json};

mod runtime;

use runtime::{Layout, Runtime};

const BLOCK: u32 = 128;
type Row = [f64; 4];

pub(crate) struct Device {
    runtime: Runtime,
    edges: Vec<Row>,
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
        compact: bool,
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
        let additional_rows = if compact { u64::from(cells) + 1 } else { 0 };
        let memory_bytes = u64::from(cells)
            * (3 * size_of::<Row>() + size_of::<f64>() + size_of::<u32>()) as u64
            + (perimeter_rows as u64 + summary_rows as u64 + additional_rows)
                * size_of::<Row>() as u64;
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

        let layout = Layout {
            compact,
            rows,
            perimeter_rows,
            summary_rows,
            blocks,
            nx: nx as u32,
            ny: ny as u32,
            gravity,
            dry,
            memory_bytes,
        };
        let (runtime, adapter, compiler) = Runtime::new(layout, initial, bed, manning, &slots)?;
        Ok(Self {
            runtime,
            edges,
            name: adapter.name,
            adapter: adapter.properties,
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
        if ![dt, cx, cy].iter().all(|v| v.is_finite() && *v > 0.0)
            || perimeter.iter().flatten().any(|v| !v.is_finite())
        {
            return Err("Invalid CUDA step parameters or perimeter flux".into());
        }
        let blocks = self.runtime.layout().blocks as usize;
        let cells = self.runtime.layout().rows;
        let download = self
            .runtime
            .step(perimeter, dt, cx, cy, &mut self.measurements)?;
        let (summaries, edges) = download.split_at(blocks);
        let maxima = check_summaries(summaries, cells)?;
        if let Some(slot) = edges.iter().position(|row| !valid_state(row)) {
            return Err(format!(
                "CUDA advance returned invalid state for edge slot {slot}"
            ));
        }
        self.edges.copy_from_slice(edges);
        self.runtime.accept_step();
        let m = &mut self.measurements;
        m.step_ns = m.step_ns.saturating_add(elapsed_ns(start));
        Ok(maxima)
    }

    pub(crate) fn edges(&self) -> &[Row] {
        &self.edges
    }

    pub(crate) fn read(&self, output: &mut [Row]) -> Result<Option<usize>, String> {
        let start = Instant::now();
        let count = self.runtime.read(output)?;
        let m = &self.measurements;
        m.saved_bytes.set(
            m.saved_bytes
                .get()
                .saturating_add(size_of_val(&output[..count.unwrap_or(output.len())]) as u64),
        );
        m.save_ns
            .set(m.save_ns.get().saturating_add(elapsed_ns(start)));
        Ok(count)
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
            "device_buffer_bytes": self.runtime.layout().memory_bytes,
            "compact": self.runtime.layout().compact,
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

fn elapsed_ns(start: Instant) -> u64 {
    start.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64
}
