//! External checks for uniform inclined flow and frictional decay.

mod reference;
#[cfg(test)]
mod tests;

use super::cases::Setup;
use super::{
    Case, Cli, Frame, MetricValue, Outcome, Run, Scratch, StudyRun, attach_measurements,
    run_with_observer,
};
use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, MAX_STEPS, Manning, Roughness, Signal, Stop,
};
use std::path::Path;

pub(super) const UNIFORM: &str = "a09-ecoulement-uniforme";
const DECAY: &str = "a10-mise-au-repos";
const DECAY_INVARIANTS: &str = "a10-mise-au-repos-invariants";

pub(super) fn supports(id: &str) -> bool {
    matches!(id, UNIFORM | DECAY | DECAY_INVARIANTS)
}

pub(super) fn measure(
    root: &Path,
    case: &Case,
    cli: &Cli,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let setup = Strip::new(case)?;
    let sign_case = case.id == DECAY_INVARIANTS;
    let profile = if sign_case {
        None
    } else {
        Some(reference::read(root, case, &setup)?)
    };
    let scratch = Scratch::new().map_err(|error| format!("create temporary run root: {error}"))?;
    let mut error = 0.0_f64;
    let mut changes = 0_u64;
    for (index, direction) in [Direction::X, Direction::Y].into_iter().enumerate() {
        let input = setup.study(case, direction);
        let mut reversals = SignChanges::new(&input.study);
        let (run, frame) =
            run_with_observer(cli, &scratch.0, index, &input, MAX_STEPS, |_, _, frame| {
                if sign_case {
                    reversals.observe(direction.longitudinal(frame));
                }
                Ok(())
            })
            .map_err(|error| format!("{}: {error}", input.label))?;
        outcome.runs.push(Run::Hydraulic(run));
        if let Some(profile) = &profile {
            error = error.max(setup.relative_error(direction, &frame, profile)?);
        }
        changes += reversals.count;
    }
    let (name, value, basis) = match case.id.as_str() {
        UNIFORM => ("velocity-relative-error", error, "final-state-reference"),
        DECAY => ("discharge-relative-error", error, "final-state-reference"),
        DECAY_INVARIANTS => ("sign-changes", changes as f64, "all-accepted-states"),
        _ => return Err(format!("unsupported boundary case {}", case.id)),
    };
    attach_measurements(
        case,
        outcome,
        [(vec![MetricValue::scalar(name, value)], basis)],
    )
}

#[derive(Clone, Copy)]
pub(super) enum Direction {
    X,
    Y,
}

impl Direction {
    fn longitudinal(self, frame: &Frame) -> &[f64] {
        match self {
            Self::X => &frame.qx,
            Self::Y => &frame.qy,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
        }
    }
}

pub(super) struct Strip {
    uniform: bool,
    along: usize,
    across: usize,
    spacing: f64,
    length: f64,
    gravity: f64,
    cfl: f64,
    dry_depth: f64,
    depth: f64,
    discharge: f64,
    slope: f64,
    manning_n: f64,
    stop: Stop,
}

impl Strip {
    pub(super) fn new(case: &Case) -> Result<Self, String> {
        let setup = Setup(case.setup.as_ref().ok_or("missing boundary case setup")?);
        let uniform = case.id == UNIFORM;
        let number = |name| setup.number(name);
        let text = |name| setup.0.get(name).and_then(toml::Value::as_str);
        let directions = setup.0.get("directions").and_then(toml::Value::as_array);
        if !directions.is_some_and(|directions| {
            directions
                .iter()
                .map(toml::Value::as_str)
                .eq([Some("x"), Some("y")])
        }) || text("boundary_treatment") != Some("face-state")
            || text("long_side_boundaries") != Some("wall")
            || text("scheme_config") != Some("order1")
            || text("precision") != Some("double")
            || text("grid") != Some("strip")
        {
            return Err("unsupported strip boundary treatment, orientation or scheme".into());
        }
        let along = setup.count("cells_along")?;
        let across = setup.count("rows_across")?;
        let spacing = number("cell_size_m")?;
        let length = number("domain_length_m")?;
        let (depth, discharge, slope, stop, upstream, downstream) = if uniform {
            (
                number("normal_depth_m")?,
                number("discharge_m2_s")?,
                number("bed_slope")?,
                Stop::Steps(setup.count("steps")? as u64),
                "discharge: impose the inward normal discharge_m2_s",
                "level: prescribe normal_depth_m over the last cell-center bed elevation",
            )
        } else {
            (
                number("depth_m")?,
                number("initial_discharge_m2_s")?,
                0.0,
                Stop::Time(number("final_time_s")?),
                "outflow: free outflow",
                "outflow: free outflow",
            )
        };
        let gravity = number("gravity_m_s2")?;
        let cfl = number("cfl")?;
        let dry_depth = number("dry_depth_threshold_m")?;
        let manning_n = number("manning_n")?;
        if text("upstream_boundary") != Some(upstream)
            || text("downstream_boundary") != Some(downstream)
            || along as f64 * spacing != length
            || across as f64 * spacing != number("domain_width_m")?
            || across != 4
            || gravity != 9.81
            || cfl != 0.9
            || dry_depth != 1e-6
            || manning_n != 0.03
        {
            return Err("setup differs from the frozen strip geometry or boundary settings".into());
        }
        if uniform {
            if (along, spacing, slope, depth, discharge, stop)
                != (50, 2.0, 0.001, 0.9688861611972635, 1.0, Stop::Steps(100))
                || text("bed_beyond_boundaries")
                    != Some(
                        "Affine bed extrapolation in the longitudinal direction for the interior slope limiter",
                    )
            {
                return Err("setup differs from the frozen normal flow".into());
            }
        } else if (along, spacing, depth, discharge, stop)
            != (8, 1.25, 0.05, 0.05, Stop::Time(10.0))
            || text("bed_formula_m") != Some("0")
        {
            return Err("setup differs from the frozen frictional decay".into());
        }
        Ok(Self {
            uniform,
            along,
            across,
            spacing,
            length,
            gravity,
            cfl,
            dry_depth,
            depth,
            discharge,
            slope,
            manning_n,
            stop,
        })
    }

    pub(super) fn study(&self, case: &Case, direction: Direction) -> StudyRun {
        let mut boundaries = Boundaries::default();
        let tangent = Signal::Constant(0.0);
        let (inlet, outlet) = if self.uniform {
            let last_bed = self.bed_at(self.along - 1);
            (
                Boundary::Discharge {
                    inflow_m2_s: Signal::Constant(self.discharge),
                    tangent_m_s: tangent.clone(),
                },
                Boundary::Level {
                    stage_m: Signal::Constant(self.depth + last_bed),
                    tangent_m_s: tangent,
                },
            )
        } else {
            (Boundary::Outflow, Boundary::Outflow)
        };
        let (nx, ny, qx, qy) = match direction {
            Direction::X => {
                (boundaries.west, boundaries.east) = (inlet, outlet);
                (self.along, self.across, self.discharge, 0.0)
            }
            Direction::Y => {
                (boundaries.south, boundaries.north) = (inlet, outlet);
                (self.across, self.along, 0.0, self.discharge)
            }
        };
        let count = nx * ny;
        let bed = (0..count)
            .map(|cell| self.bed_at(self.longitudinal_index(direction, cell)))
            .collect();
        // The paired decay cases use byte-identical study inputs.
        let id = if case.id == DECAY_INVARIANTS {
            DECAY
        } else {
            &case.id
        };
        StudyRun {
            label: format!("{}-{}", direction.label(), self.along),
            study: HydraulicStudy {
                schema_version: 1,
                nx,
                ny,
                dx: self.spacing,
                dy: self.spacing,
                gravity: self.gravity,
                cfl: self.cfl,
                dry_depth: self.dry_depth,
                bed,
                h: vec![self.depth; count],
                qx: vec![qx; count],
                qy: vec![qy; count],
                structures: vec![],
                division: None,
                stop: self.stop,
                manning: Some(Manning {
                    default: Roughness {
                        n: self.manning_n,
                        source: format!("validation/cases/{id}/case.toml [setup].manning_n"),
                    },
                    zones: Vec::new(),
                    zone_ids: Vec::new(),
                }),
                scheme: None,
                boundaries: Some(boundaries),
            },
        }
    }

    fn longitudinal_index(&self, direction: Direction, cell: usize) -> usize {
        match direction {
            Direction::X => cell % self.along,
            Direction::Y => cell / self.across,
        }
    }

    fn bed_at(&self, i: usize) -> f64 {
        self.slope * (self.length - (i as f64 + 0.5) * self.spacing)
    }

    fn relative_error(
        &self,
        direction: Direction,
        frame: &Frame,
        profile: &[[f64; 2]],
    ) -> Result<f64, String> {
        let longitudinal = direction.longitudinal(frame);
        let mut max_error = 0.0_f64;
        for (cell, (&h, &q)) in frame.h.iter().zip(longitudinal).enumerate() {
            let [h_ref, q_ref] = profile[self.longitudinal_index(direction, cell)];
            let (value, reference) = if self.uniform {
                if h <= 0.0 {
                    return Err(format!("nonpositive depth at A09 final cell {cell}"));
                }
                (q / h, q_ref / h_ref)
            } else {
                (q, q_ref)
            };
            let deviation = (value - reference).abs() / reference;
            if !deviation.is_finite() {
                return Err(format!(
                    "nonfinite relative error at final strip cell {cell}"
                ));
            }
            max_error = max_error.max(deviation);
        }
        Ok(max_error)
    }
}

struct SignChanges {
    previous: Vec<i8>,
    count: u64,
}

impl SignChanges {
    fn new(study: &HydraulicStudy) -> Self {
        Self {
            previous: vec![0; study.nx * study.ny],
            count: 0,
        }
    }

    fn observe(&mut self, values: &[f64]) {
        for (previous, &value) in self.previous.iter_mut().zip(values) {
            if value != 0.0 {
                let sign = if value > 0.0 { 1 } else { -1 };
                self.count += u64::from(*previous != 0 && *previous != sign);
                *previous = sign;
            }
        }
    }
}
