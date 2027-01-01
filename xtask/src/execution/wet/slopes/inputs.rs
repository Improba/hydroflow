//! Cell-centered strip studies from the frozen case parameters.

use super::{Case, Frame, L03, L04, Setup};
use crate::execution::wet::StudyRun;
use hydroflow_model::hydraulic::{
    Boundaries, Boundary, HydraulicStudy, Manning, Roughness, Signal, Stop,
};

const L03_CASE: &str =
    include_str!("../../../../../validation/cases/l03-lame-mince-forte-pente/case.toml");
const L04_CASE: &str =
    include_str!("../../../../../validation/cases/l04-pente-uniforme-rapports/case.toml");

pub(super) fn registered(id: &str) -> Result<Case, String> {
    let text = match id {
        L03 => L03_CASE,
        L04 => L04_CASE,
        _ => return Err(format!("unknown slope case {id}")),
    };
    crate::model::parse_case(text)
}

pub(super) fn setup(case: &Case) -> Result<Setup<'_>, String> {
    let frozen = registered(&case.id)?;
    if case.setup != frozen.setup {
        return Err(format!(
            "{} setup differs from frozen slope parameters",
            case.id
        ));
    }
    Ok(Setup(
        case.setup.as_ref().ok_or("missing slope case setup")?,
    ))
}

pub(super) fn thin_grids(setup: &Setup) -> Result<Vec<(usize, f64)>, String> {
    let counts = array(setup, "cells_along")?;
    let spacings = array(setup, "cell_size_m")?;
    if counts.len() != 5 || spacings.len() != counts.len() {
        return Err("expected all five L03 grids".into());
    }
    counts
        .iter()
        .zip(spacings)
        .map(|(count, dx)| Ok((positive_count(count)?, positive_number(dx)?)))
        .collect()
}

pub(super) fn uniform_grids(setup: &Setup) -> Result<Vec<(f64, usize, f64)>, String> {
    let ratios = array(setup, "step_ratios_r")?;
    let spacings = array(setup, "cell_size_m")?;
    if ratios.len() != 8 || spacings.len() != ratios.len() {
        return Err("expected all eight L04 grid ratios".into());
    }
    let along = count(setup, "cells_along")?;
    ratios
        .iter()
        .zip(spacings)
        .map(|(ratio, dx)| Ok((positive_number(ratio)?, along, positive_number(dx)?)))
        .collect()
}

fn array<'a>(setup: &'a Setup, key: &str) -> Result<&'a [toml::Value], String> {
    setup
        .0
        .get(key)
        .and_then(toml::Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing slope setup sequence {key}"))
}

fn count(setup: &Setup, key: &str) -> Result<usize, String> {
    positive_count(setup.0.get(key).ok_or_else(|| format!("missing {key}"))?)
}

fn positive_count(value: &toml::Value) -> Result<usize, String> {
    value
        .as_integer()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&n| n > 0)
        .ok_or_else(|| format!("invalid slope grid count {value:?}"))
}

fn positive_number(value: &toml::Value) -> Result<f64, String> {
    value
        .as_float()
        .filter(|&v| v.is_finite() && v > 0.0)
        .ok_or_else(|| format!("invalid slope ratio or spacing {value:?}"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Axis {
    X,
    Y,
}

impl Axis {
    pub(super) const BOTH: [Self; 2] = [Self::X, Self::Y];

    fn label(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
        }
    }

    fn xy<T>(self, along: T, across: T) -> (T, T) {
        match self {
            Self::X => (along, across),
            Self::Y => (across, along),
        }
    }

    fn boundaries(self, upstream: Boundary, downstream: Boundary) -> Boundaries {
        match self {
            Self::X => Boundaries {
                west: upstream,
                east: downstream,
                ..Boundaries::default()
            },
            Self::Y => Boundaries {
                south: upstream,
                north: downstream,
                ..Boundaries::default()
            },
        }
    }

    pub(super) fn momenta(self, frame: &Frame) -> (&[f64], &[f64]) {
        self.xy(&frame.qx, &frame.qy)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Grid {
    pub(super) axis: Axis,
    pub(super) along: usize,
    pub(super) across: usize,
    pub(super) dx: f64,
}

impl Grid {
    pub(super) fn index(self, row: usize, k: usize) -> usize {
        let (nx, _) = self.axis.xy(self.along, self.across);
        let (i, j) = self.axis.xy(k, row);
        j * nx + i
    }
}

#[derive(Clone, Copy)]
pub(super) struct Plane {
    pub(super) depth: f64,
    pub(super) slope: f64,
    pub(super) gravity: f64,
    rows_across: usize,
    final_time: f64,
    cfl: f64,
    dry_depth: f64,
}

impl Plane {
    pub(super) fn new(setup: &Setup, depth: &str) -> Result<Self, String> {
        Ok(Self {
            depth: setup.number(depth)?,
            slope: setup.number("bed_slope")?,
            gravity: setup.number("gravity_m_s2")?,
            rows_across: count(setup, "rows_across")?,
            final_time: setup.number("final_time_s")?,
            cfl: setup.number("cfl")?,
            dry_depth: setup.number("dry_depth_threshold_m")?,
        })
    }

    pub(super) fn grid(self, along: usize, dx: f64, axis: Axis) -> Grid {
        Grid {
            axis,
            along,
            across: self.rows_across,
            dx,
        }
    }

    pub(super) fn thin_study(self, grid: Grid, discharge: f64) -> StudyRun {
        let upstream = Boundary::SupercriticalInflow {
            depth_m: Signal::Constant(self.depth),
            inflow_m2_s: Signal::Constant(discharge),
            tangent_m_s: Signal::Constant(0.0),
        };
        let boundaries = grid.axis.boundaries(upstream, Boundary::Outflow);
        let label = format!("{}-{}", grid.axis.label(), grid.along);
        self.study(grid, label, discharge, boundaries, None)
    }

    pub(super) fn periodic_study(self, grid: Grid, ratio: f64, roughness: f64) -> StudyRun {
        let fall = self.slope * (grid.along as f64 * grid.dx);
        let periodic = |bed_offset_m| Boundary::Periodic { bed_offset_m };
        let boundaries = grid.axis.boundaries(periodic(fall), periodic(-fall));
        let manning = Manning {
            default: Roughness {
                n: roughness,
                source: format!("validation/cases/{L04}/case.toml [setup].manning_n"),
            },
            zones: Vec::new(),
            zone_ids: Vec::new(),
        };
        let label = format!("{}-r{ratio}", grid.axis.label());
        self.study(grid, label, 0.0, boundaries, Some(manning))
    }

    fn study(
        self,
        grid: Grid,
        label: String,
        discharge: f64,
        boundaries: Boundaries,
        manning: Option<Manning>,
    ) -> StudyRun {
        let (nx, ny) = grid.axis.xy(grid.along, grid.across);
        let cells = nx * ny;
        let mut bed = vec![0.0; cells];
        for k in 0..grid.along {
            let center = (k as f64 + 0.5) * grid.dx;
            let elevation = -self.slope * center;
            for row in 0..grid.across {
                bed[grid.index(row, k)] = elevation;
            }
        }
        let (qx, qy) = grid.axis.xy(discharge, 0.0);
        StudyRun {
            label,
            study: HydraulicStudy {
                schema_version: 1,
                nx,
                ny,
                dx: grid.dx,
                dy: grid.dx,
                gravity: self.gravity,
                cfl: self.cfl,
                dry_depth: self.dry_depth,
                structures: vec![],
                division: None,
                stop: Stop::Time(self.final_time),
                bed,
                h: vec![self.depth; cells],
                qx: vec![qx; cells],
                qy: vec![qy; cells],
                scheme: None,
                boundaries: Some(boundaries),
                manning,
            },
        }
    }
}
