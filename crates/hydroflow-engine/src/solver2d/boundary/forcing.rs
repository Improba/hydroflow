//! Values that the open sides prescribe at a time or over a step.

use hydroflow_model::hydraulic::{Boundary, Interpolation, Signal};

use super::Limits;
use crate::Real;

/// When the outside data hold.
#[derive(Clone, Copy, Debug)]
pub(in super::super) enum Moment {
    At(Real),
    /// Second stage of a step. River levels count over all of it.
    Over(Real, Real),
}

impl Moment {
    /// A signal that jumps at the end of a step still has its value before it.
    pub fn time(self) -> Real {
        match self {
            Self::At(time) => time,
            Self::Over(_, end) => end.next_down(),
        }
    }

    fn first(self, signal: &Signal) -> Real {
        let (Self::At(start) | Self::Over(start, _)) = self;
        signal.value_at(start)
    }

    fn last(self, signal: &Signal) -> Real {
        match self {
            Self::At(time) => signal.value_at(time),
            Self::Over(start, end) => last_value(signal, start, end),
        }
    }
}

/// Value that a signal reaches by the end of a step without a knot inside it.
/// Only a signal that jumps keeps its earlier value.
pub(super) fn last_value(signal: &Signal, start: Real, end: Real) -> Real {
    let held = matches!(
        signal,
        Signal::Series {
            interpolation: Interpolation::Hold,
            ..
        }
    );
    signal.value_at(if held { start } else { end })
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Forcing {
    Closed,
    Outflow,
    Level {
        stage: Real,
        tangent: Real,
    },
    Discharge {
        q: Real,
        tangent: Real,
    },
    SupercriticalInflow {
        h: Real,
        q: Real,
        tangent: Real,
    },
    RiverInflow {
        total: Real,
    },
    /// Stages at the start and end of the step.
    RiverLevel {
        stage: [Real; 2],
    },
    NormalDepth {
        root: Real,
    },
}

impl Forcing {
    pub fn at(side: &Boundary, when: Moment, limits: &mut Limits) -> Self {
        let time = when.time();
        let mut read = |s: &Signal| {
            if let Some(t) = s.next_knot(time) {
                limits.next_knot = Some(limits.next_knot.map_or(t, |old| old.min(t)));
            }
            s.value_at(time)
        };
        match side {
            Boundary::Wall | Boundary::Periodic { .. } => Self::Closed,
            // Only the open faces of a partition enter this loop.
            Boundary::Outflow | Boundary::Partition { .. } => Self::Outflow,
            Boundary::Level {
                stage_m,
                tangent_m_s,
            } => Self::Level {
                stage: read(stage_m),
                tangent: read(tangent_m_s),
            },
            Boundary::Discharge {
                inflow_m2_s,
                tangent_m_s,
            } => Self::Discharge {
                q: read(inflow_m2_s),
                tangent: read(tangent_m_s),
            },
            Boundary::SupercriticalInflow {
                depth_m,
                inflow_m2_s,
                tangent_m_s,
            } => Self::SupercriticalInflow {
                h: read(depth_m),
                q: read(inflow_m2_s),
                tangent: read(tangent_m_s),
            },
            Boundary::RiverInflow { discharge_m3_s } => Self::RiverInflow {
                total: {
                    read(discharge_m3_s);
                    when.last(discharge_m3_s)
                },
            },
            Boundary::RiverLevel { stage_m } => Self::RiverLevel {
                stage: {
                    read(stage_m);
                    [when.first(stage_m), when.last(stage_m)]
                },
            },
            Boundary::NormalDepth { slope } => Self::NormalDepth { root: slope.sqrt() },
            Boundary::Segments { .. } => unreachable!("each segment has its own forcing"),
        }
    }

    /// What to do when a strict condition refuses the flow.
    pub fn advice(self) -> &'static str {
        match self {
            Self::Level { .. } => {
                ". Use river_level, which accepts dry cells and supercritical outflow, or move the side"
            }
            Self::Discharge { .. } => {
                ". Use river_inflow, which accepts dry cells and every regime, or move the side"
            }
            _ => "",
        }
    }

    pub fn is_river(self) -> bool {
        matches!(
            self,
            Self::RiverInflow { .. } | Self::RiverLevel { .. } | Self::NormalDepth { .. }
        )
    }
}
