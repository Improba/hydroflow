//! Synchronous execution of synthetic studies and technical 2D verification runs.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use std::{error::Error, fmt};

use hydroflow_model::{
    contract::ContractError,
    study::{
        DummyWarning, FieldDimensions, FieldName, Model, Numerics, OutputField, Study, Terrain,
        VerticalSampling,
    },
};

pub use hydroflow_model::units::Real;
pub mod base;
pub mod divided;
pub mod hazard;
pub mod solver2d;

/// Capabilities supported by this engine build.
pub const CAPABILITIES: &[&str] = &[
    "dummy",
    "swe-2d",
    "bc-wall",
    "wet-dry",
    "manning",
    "bc-discharge",
    "bc-level",
    "bc-supercritical-inflow",
    "bc-outflow",
    "bc-periodic",
    "worker-count",
];

/// Display label for dummy model results.
pub const SYNTHETIC_LABEL: &str = "Synthetic dummy model";
/// Message for the study's configured synthetic warning.
pub const SYNTHETIC_WARNING_MESSAGE: &str = "Synthetic dummy warning at the configured step";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SyntheticStep {
    /// Number of completed steps. The initial state has step zero.
    pub step: u32,
    pub total_steps: u32,
    pub elapsed_s: u32,
}

pub enum SyntheticEvent<'a> {
    /// Progress and synthetic diagnostics for one completed step.
    Progress(SyntheticProgress<'a>),
    /// Values for one scheduled output time.
    Frame(SyntheticFrame<'a>),
    /// The configured synthetic warning, with its step and elapsed time.
    Warning(SyntheticStep),
}

pub struct SyntheticProgress<'a> {
    pub step: SyntheticStep,
    fields: &'a [FieldBuffer<'a>],
}

impl SyntheticProgress<'_> {
    /// Synthetic minima and maxima, in the study's field order.
    pub fn diagnostics(&self) -> impl ExactSizeIterator<Item = SyntheticDiagnostic> + '_ {
        self.fields.iter().map(|field| SyntheticDiagnostic {
            name: field.definition.name,
            min: field.values[0],
            max: field.values[field.values.len() - 1],
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SyntheticDiagnostic {
    pub name: FieldName,
    pub min: Real,
    pub max: Real,
}

pub struct SyntheticFrame<'a> {
    pub step: SyntheticStep,
    fields: &'a [FieldBuffer<'a>],
}

impl SyntheticFrame<'_> {
    /// Fields in the study's declared order, borrowing the engine's reusable buffers.
    /// Each slice contains one scalar or a grid flattened in row-major storage order.
    pub fn fields(&self) -> impl ExactSizeIterator<Item = (&OutputField, &[Real])> + '_ {
        self.fields
            .iter()
            .map(|field| (field.definition, field.values.as_slice()))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SyntheticOutcome {
    Completed(SyntheticStep),
    Cancelled(SyntheticStep),
}

#[derive(Debug)]
pub enum RunError<E> {
    InvalidStudy(ContractError),
    Consumer(E),
}

impl<E: fmt::Display> fmt::Display for RunError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStudy(error) => {
                write!(formatter, "invalid synthetic dummy study: {error}")
            }
            Self::Consumer(error) => write!(formatter, "synthetic output consumer failed: {error}"),
        }
    }
}

impl<E: Error + 'static> Error for RunError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidStudy(error) => Some(error),
            Self::Consumer(error) => Some(error),
        }
    }
}

/// Validate and run a resolved study, streaming borrowed synthetic output to the consumer.
///
/// The initial frame is always emitted for a valid study. Each completed step
/// emits progress, the warning if configured for this step, then a frame if due.
/// The engine checks cancellation before each next step. A cancellation at an
/// unscheduled step produces no extra frame. Once final events succeed, the run
/// is complete. A consumer error ends execution immediately.
///
/// All field buffers are allocated before emitting the initial frame and reused
/// throughout execution. The caller manages any allocations in its callbacks.
pub fn run_dummy<E>(
    study: &Study,
    mut consume: impl FnMut(SyntheticEvent<'_>) -> Result<(), E>,
    mut is_cancelled: impl FnMut() -> bool,
) -> Result<SyntheticOutcome, RunError<E>> {
    study.validate().map_err(RunError::InvalidStudy)?;
    let (
        Model::Dummy,
        Terrain::SyntheticFlat { elevation_m },
        Numerics::Dummy {
            time_step_s,
            warning,
        },
    ) = (study.model, &study.domain.terrain, &study.numerics)
    else {
        return Err(RunError::InvalidStudy(ContractError::new(
            "run_dummy requires the dummy model, synthetic flat terrain and dummy numerics",
        )));
    };
    let cells = study.domain.grid.cell_count() as usize;
    let mut fields: Vec<_> = study
        .outputs
        .fields
        .iter()
        .map(|field| FieldBuffer::new(field, cells, elevation_m.get()))
        .collect::<Result<_, _>>()
        .map_err(RunError::InvalidStudy)?;
    let mut boundary = SyntheticStep {
        step: 0,
        total_steps: study.step_count(),
        elapsed_s: 0,
    };
    let time_step_s = time_step_s.get();
    let every_steps = study.outputs.every_steps.get();

    fill_fields(&mut fields, boundary.elapsed_s);
    consume(SyntheticEvent::Frame(SyntheticFrame {
        step: boundary,
        fields: &fields,
    }))
    .map_err(RunError::Consumer)?;

    while boundary.step < boundary.total_steps {
        if is_cancelled() {
            return Ok(SyntheticOutcome::Cancelled(boundary));
        }

        boundary.step += 1;
        boundary.elapsed_s += time_step_s;
        fill_fields(&mut fields, boundary.elapsed_s);
        consume(SyntheticEvent::Progress(SyntheticProgress {
            step: boundary,
            fields: &fields,
        }))
        .map_err(RunError::Consumer)?;

        if let DummyWarning::AtStep { step } = warning
            && step.get() == boundary.step
        {
            consume(SyntheticEvent::Warning(boundary)).map_err(RunError::Consumer)?;
        }

        if boundary.step.is_multiple_of(every_steps) || boundary.step == boundary.total_steps {
            consume(SyntheticEvent::Frame(SyntheticFrame {
                step: boundary,
                fields: &fields,
            }))
            .map_err(RunError::Consumer)?;
        }
    }
    Ok(SyntheticOutcome::Completed(boundary))
}

struct FieldBuffer<'a> {
    definition: &'a OutputField,
    offset: Real,
    values: Vec<Real>,
}

impl<'a> FieldBuffer<'a> {
    fn new(
        definition: &'a OutputField,
        cells: usize,
        terrain_m: Real,
    ) -> Result<Self, ContractError> {
        let field_offset = match definition.name {
            FieldName::DummySignal => 0.0,
            FieldName::DummyEastComponent => 10.0,
            FieldName::DummyNorthComponent => 20.0,
            FieldName::Depth | FieldName::VelocityEast | FieldName::VelocityNorth => {
                return Err(ContractError::new(
                    "run_dummy cannot produce hydraulic fields",
                ));
            }
        };
        let (length, sampling_offset) = match &definition.dimensions {
            FieldDimensions::Scalar {} => (1, 0.0),
            FieldDimensions::HorizontalGrid { vertical } => {
                let offset = match vertical {
                    VerticalSampling::Surface {} => 1.0,
                    VerticalSampling::DepthAverage {} => 2.0,
                    VerticalSampling::Elevation { elevation_m } => 3.0 + elevation_m.get() / 4.0,
                };
                (cells, offset)
            }
        };
        Ok(Self {
            definition,
            offset: terrain_m / 4.0 + (field_offset + sampling_offset),
            values: vec![0.0; length],
        })
    }
}

fn fill_fields(fields: &mut [FieldBuffer<'_>], elapsed_s: u32) {
    for field in fields {
        let base = field.offset + Real::from(elapsed_s);
        for (index, value) in field.values.iter_mut().enumerate() {
            *value = base + index as Real;
        }
    }
}
