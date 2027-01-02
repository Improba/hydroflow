//! Orchestrate D1's physical clock and open faces around a resident transport.

use hydroflow_engine::solver2d::{BoundaryBalance, Restart, perimeter::Perimeter};
use hydroflow_model::{
    contract::Label,
    hydraulic::{HydraulicStudy, MAX_STEPS, Stop},
    manifest::{EngineProvenance, ExecutionTarget},
};

use crate::device::Device;

#[derive(Debug)]
pub struct Report {
    pub steps: u64,
    pub time: f64,
    pub completed: bool,
    pub balance: BoundaryBalance,
    pub stats: serde_json::Value,
}

/// A single interval, or a chain on an unchanged closed grid. Any failure
/// invalidates the session. Restart only from a separately validated state.
pub struct Session<'a> {
    device: Device,
    perimeter: Perimeter<'a>,
    velocities: [f64; 2],
    stop: Stop,
    step: u64,
    time: f64,
    dx: f64,
    dy: f64,
    ready: bool,
    finished: bool,
    compact: bool,
    observed: bool,
    rows: Vec<[f64; 4]>,
    h: Vec<f64>,
    qx: Vec<f64>,
    qy: Vec<f64>,
}

impl<'a> Session<'a> {
    pub fn new(
        study: &'a HydraulicStudy,
        restart: Option<&Restart>,
        period_s: Option<u32>,
    ) -> Result<Self, String> {
        Self::open(study, restart, period_s, false)
    }

    /// Compact only the device-to-host representation of accepted states.
    /// The observer still receives three dense, ordered fields.
    pub fn new_observed(
        study: &'a HydraulicStudy,
        restart: Option<&Restart>,
        period_s: Option<u32>,
    ) -> Result<Self, String> {
        Self::open(study, restart, period_s, true)
    }

    fn open(
        study: &'a HydraulicStudy,
        restart: Option<&Restart>,
        period_s: Option<u32>,
        compact: bool,
    ) -> Result<Self, String> {
        // The kernel still pushes thin water as the CPU did before its correction.
        if study.bed.iter().any(|&z| z != study.bed[0]) {
            return Err(
                "the CUDA target does not have the corrected bed slope force yet, use the CPU"
                    .into(),
            );
        }
        let perimeter = Perimeter::new(study, restart, period_s)?;
        let rows = perimeter.initial();
        let velocities = initial_speeds(&rows, study.gravity, study.dry_depth)?;
        let manning = study
            .resolved_manning()
            .map_err(|why| why.to_string())?
            .unwrap_or_else(|| vec![0.0; rows.len()]);
        let device = Device::new(
            study.nx,
            study.ny,
            study.gravity,
            study.dry_depth,
            &rows,
            &perimeter.bed(),
            &manning,
            perimeter.indices(),
            compact,
        )?;
        let cells = rows.len();
        Ok(Self {
            device,
            perimeter,
            velocities,
            stop: study.stop,
            step: restart.map_or(0, |s| s.step),
            time: restart.map_or(0.0, |s| s.time),
            dx: study.dx,
            dy: study.dy,
            ready: true,
            finished: false,
            compact,
            observed: false,
            rows,
            h: vec![0.0; cells],
            qx: vec![0.0; cells],
            qy: vec![0.0; cells],
        })
    }

    /// Bind the actual opened adapter, without accepting a device name from the request.
    pub fn provenance(&self, engine: EngineProvenance) -> Result<EngineProvenance, String> {
        let device = Label::new(self.device.name()).map_err(|why| why.to_string())?;
        let stats = self.device.stats();
        let compiler = &stats["compiler"];
        let build = serde_json::from_value(serde_json::json!({
            "driver_api": stats["adapter"]["driver_api"],
            "nvrtc": compiler["version"],
            "architecture": compiler["architecture"],
            "fmad": compiler["fmad"],
            "ftz": compiler["ftz"],
            "prec_div": compiler["prec_div"],
            "prec_sqrt": compiler["prec_sqrt"],
        }))
        .map_err(|why| format!("missing CUDA build settings: {why}"))?;
        let mut engine = engine.with_cuda(device.clone());
        engine.execution = ExecutionTarget::Cuda {
            device,
            build: Some(build),
        };
        Ok(engine)
    }

    /// Reset only the clock for a new closed-basin interval. The fields,
    /// maximum speeds and device stay at the previous endpoint.
    pub fn continue_closed(&mut self, duration: f64) -> Result<(), String> {
        if !self.finished {
            return Err("finish the current closed interval before continuing".into());
        }
        self.perimeter.continue_closed(duration)?;
        self.time = 0.0;
        self.step = 0;
        self.stop = Stop::Time(duration);
        self.finished = false;
        self.ready = true;
        Ok(())
    }

    /// Call the selection function on every accepted state. Transfer fields
    /// only for selected states. Return false from the observer to stop.
    pub fn run(
        &mut self,
        mut on_save: impl FnMut(u64, f64) -> bool,
        mut observer: impl FnMut(
            u64,
            f64,
            &[f64],
            &[f64],
            &[f64],
            BoundaryBalance,
        ) -> Result<bool, String>,
    ) -> Result<Report, String> {
        if !std::mem::take(&mut self.ready) {
            return Err("this interval was already run".into());
        }
        loop {
            let done = match self.stop {
                Stop::Steps(count) => self.step == count,
                Stop::Time(end) => self.time == end,
            };
            let balance = self.perimeter.balance();
            let proceed = if on_save(self.step, self.time) {
                // An all-dry interval can advance its clock without launching
                // transport. Reuse an already observed state in this case.
                if !self.observed {
                    if let Some(len) = self.device.read(&mut self.rows)? {
                        unpack(&self.rows[..len], &mut self.h, &mut self.qx, &mut self.qy)?;
                    } else {
                        for (i, &[h, x, y, _]) in self.rows.iter().enumerate() {
                            self.h[i] = h;
                            self.qx[i] = x;
                            self.qy[i] = y;
                        }
                    }
                    self.observed = self.compact;
                }
                observer(self.step, self.time, &self.h, &self.qx, &self.qy, balance)?
            } else {
                true
            };
            if done || !proceed {
                self.finished = done;
                return Ok(Report {
                    steps: self.step,
                    time: self.time,
                    completed: done,
                    balance,
                    stats: self.device.stats(),
                });
            }
            if self.step >= MAX_STEPS {
                return Err(format!("stop time not reached after {MAX_STEPS} steps"));
            }
            self.advance()
                .map_err(|why| format!("step {} at t={}: {why}", self.step + 1, self.time))?;
        }
    }

    fn advance(&mut self) -> Result<(), String> {
        let (dt, end, waves) =
            self.perimeter
                .prepare(self.time, self.velocities, self.device.edges())?;
        if waves {
            let (cx, cy) = (dt / self.dx, dt / self.dy);
            if !cx.is_finite() || !cy.is_finite() || cx <= 0.0 || cy <= 0.0 {
                return Err("unrepresentable transport step ratios".into());
            }
            self.observed = false;
            self.velocities = self.device.step(self.perimeter.fluxes(), dt, cx, cy)?;
        }
        self.perimeter.accept(dt)?;
        self.step += 1;
        self.time = end;
        Ok(())
    }
}

fn initial_speeds(rows: &[[f64; 4]], gravity: f64, dry: f64) -> Result<[f64; 2], String> {
    let mut max = [0.0_f64; 2];
    for (i, &[h, qx, qy, _]) in rows.iter().enumerate() {
        let c = (gravity * h).sqrt();
        let u = if h > dry { qx / h } else { 0.0 };
        let v = if h > dry { qy / h } else { 0.0 };
        let (ax, ay) = (u.abs() + c, v.abs() + c);
        if (h > 0.0 && c == 0.0) || !ax.is_finite() || !ay.is_finite() {
            return Err(format!("invalid initial wave speed at cell {i}"));
        }
        max = [max[0].max(ax), max[1].max(ay)];
    }
    Ok(max)
}

pub fn integrate(
    study: &HydraulicStudy,
    restart: Option<&Restart>,
    period_s: Option<u32>,
    on_save: impl FnMut(u64, f64) -> bool,
    observer: impl FnMut(u64, f64, &[f64], &[f64], &[f64], BoundaryBalance) -> Result<bool, String>,
) -> Result<Report, String> {
    Session::new(study, restart, period_s)?.run(on_save, observer)
}

// An omitted cell is exactly [+0, +0, +0]. Clear earlier wet cells before
// scattering, including cells that dried since the previous observation.
// An occupied destination cannot be the all-positive-zero sentinel.
fn unpack(rows: &[[f64; 4]], h: &mut [f64], x: &mut [f64], y: &mut [f64]) -> Result<(), String> {
    h.fill(0.0);
    x.fill(0.0);
    y.fill(0.0);
    for &[depth, east, north, index] in rows {
        let i = index as usize;
        if i >= h.len() || index != i as f64 {
            return Err("invalid CUDA observation index".into());
        }
        if depth.to_bits() | east.to_bits() | north.to_bits() == 0
            || h[i].to_bits() | x[i].to_bits() | y[i].to_bits() != 0
        {
            return Err("empty or duplicate CUDA observation".into());
        }
        h[i] = depth;
        x[i] = east;
        y[i] = north;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_invalid_or_duplicate_destinations() {
        let row = [1.0, 0.0, 0.0, 1.0];
        let check = |rows: &[[f64; 4]]| unpack(rows, &mut [0.0; 2], &mut [0.0; 2], &mut [0.0; 2]);
        assert!(check(&[row, row]).is_err());
        assert!(check(&[[0.0; 4]]).is_err());
        for i in [-1.0, 0.5, 2.0, f64::NAN, f64::INFINITY] {
            assert!(check(&[[1.0, 0.0, 0.0, i]]).is_err());
        }
    }

    #[test]
    fn clear_old_values_preserve_signed_zero_and_subnormal_bits() {
        let mut h = [1.0; 3];
        let mut x = [2.0; 3];
        let mut y = [3.0; 3];
        unpack(
            &[[0.0, -0.0, 0.0, 2.0], [f64::from_bits(1), 0.0, 0.0, 0.0]],
            &mut h,
            &mut x,
            &mut y,
        )
        .unwrap();
        assert_eq!(h.map(f64::to_bits), [1, 0, 0]);
        assert_eq!(x.map(f64::to_bits), [0, 0, (-0.0_f64).to_bits()]);
        assert_eq!(y.map(f64::to_bits), [0; 3]);
    }
}
