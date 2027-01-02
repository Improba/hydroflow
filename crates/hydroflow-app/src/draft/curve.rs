//! A value that holds for the whole study, or a series of it in time, read as a study file reads it.
use hydroflow_model::{
    contract::{Count, Finite, POSITIVE_NUMBER},
    hydraulic::{Interpolation, Sample, Signal},
    study::Edge,
};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use serde_json::Value;

use super::{
    DraftAnswers, Outflow,
    study::{Ground, Missing, ask},
};
use crate::phrases::fill;

const RIVER: &str = "discharge_m3_s";
const OUTFLOW: &str = "outflow";

/// Two full series fit in one MCP reply.
const MAX_POINTS: usize = 1000;
pub(crate) const TOO_MANY_POINTS: &str = "give 1000 points at most, for example one per hour";
pub(crate) const LATE_START: &str = "the first time must be 0, the start of the study";
pub(crate) const NOT_LATER: &str = "each time must be later than the one before";
pub(crate) const NEGATIVE: &str = "a discharge cannot be below zero";
/// The end of the series, then the duration.
pub(crate) const TOO_SHORT: &str = "These values stop after {} s and the study lasts {} s. \
    Give the rest of the values, or a shorter duration.";

/// The lowest level, then the bed.
pub(crate) const LOW_LEVEL: &str = "The level where the water leaves goes down to {} m, but the lowest ground there is at {} m. \
    Correct the level, or show another outlet.";

/// One value, or a series in time.
#[derive(JsonSchema)]
#[schemars(untagged)]
pub(super) enum Curve {
    Constant(Finite),
    Series(Series),
}

/// Points [seconds since the start, value], linear in between. The first is at 0 and the last at the end of the
/// study or later.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Series {
    series: Vec<[Finite; 2]>,
}

/// An untagged enum would hide why a value is refused.
impl<'de> Deserialize<'de> for Curve {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let read = if value.is_object() {
            serde_json::from_value(value).map(Curve::Series)
        } else {
            serde_json::from_value(value).map(Curve::Constant)
        };
        read.map_err(D::Error::custom)
    }
}

/// What a value does during the study. Show it to the person to confirm, the volume above all.
#[derive(Serialize, JsonSchema)]
pub(super) struct CurveFacts {
    answer: &'static str,
    lowest: f64,
    highest: f64,
    highest_time_s: f64,
    /// All the water of the river over the study, or over the series until the duration is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    volume_m3: Option<f64>,
}

impl Curve {
    fn check(&self, discharge: bool) -> Result<(), &'static str> {
        let points = match self {
            Curve::Constant(value) if discharge && value.get() <= 0.0 => {
                return Err(POSITIVE_NUMBER);
            }
            Curve::Constant(_) => return Ok(()),
            Curve::Series(Series { series }) => series,
        };
        if points.first().is_none_or(|[time, _]| time.get() != 0.0) {
            Err(LATE_START)
        } else if points.len() > MAX_POINTS {
            Err(TOO_MANY_POINTS)
        } else if points.windows(2).any(|pair| pair[1][0] <= pair[0][0]) {
            Err(NOT_LATER)
        } else if discharge && points.iter().any(|[_, value]| value.get() < 0.0) {
            Err(NEGATIVE)
        } else {
            Ok(())
        }
    }

    pub(super) fn signal(&self) -> Signal {
        match self {
            Curve::Constant(value) => Signal::Constant(value.get()),
            Curve::Series(Series { series }) => Signal::Series {
                interpolation: Interpolation::Linear,
                samples: (series.iter().map(|point| point.map(Finite::get)))
                    .map(|[time_s, value]| Sample { time_s, value })
                    .collect(),
            },
        }
    }

    /// Time of the last point. A single value has none.
    fn end_s(&self) -> Option<f64> {
        match self {
            Curve::Constant(_) => None,
            Curve::Series(Series { series }) => series.last().map(|point| point[0].get()),
        }
    }

    fn facts(&self, answer: &'static str, duration_s: Option<f64>) -> CurveFacts {
        let signal = self.signal();
        let known = self.end_s().or(duration_s);
        let end = known.map_or(0.0, |end| {
            duration_s.map_or(end, |duration| end.min(duration))
        });
        let mut points = vec![(0.0, signal.value_at(0.0))];
        while let Some(time) = signal.next_knot(points[points.len() - 1].0)
            && time < end
        {
            points.push((time, signal.value_at(time)));
        }
        points.push((end, signal.value_at(end)));
        let (highest_time_s, highest) = (points.iter().copied())
            .reduce(|best, next| if next.1 > best.1 { next } else { best })
            .unwrap_or_default();
        let trapezium =
            |pair: &[(f64, f64)]| (pair[1].0 - pair[0].0) * (pair[0].1 + pair[1].1) / 2.0;
        let volume = || points.windows(2).map(trapezium).sum();
        CurveFacts {
            answer,
            lowest: points.iter().map(|point| point.1).fold(highest, f64::min),
            highest,
            highest_time_s,
            volume_m3: (answer == RIVER && known.is_some()).then(volume),
        }
    }
}

impl DraftAnswers {
    fn level(&self) -> Option<&Curve> {
        match &self.outflow {
            Some(Outflow::Level { level_m }) => Some(level_m),
            _ => None,
        }
    }

    /// The values given that can change in time.
    fn changing(&self) -> impl Iterator<Item = (&'static str, &Curve)> {
        let river = self.discharge_m3_s.iter().map(|curve| (RIVER, curve));
        river.chain(self.level().map(|curve| (OUTFLOW, curve)))
    }

    pub(super) fn check_curves(&self) -> Result<(), &'static str> {
        self.changing()
            .try_for_each(|(answer, curve)| curve.check(answer == RIVER))
    }

    pub(super) fn curves(&self) -> Vec<CurveFacts> {
        let duration = self.duration_s.map(|duration| f64::from(duration.get()));
        let facts = |(answer, curve): (_, &Curve)| curve.facts(answer, duration);
        self.changing().map(facts).collect()
    }

    pub(super) fn needs_bed(&self) -> bool {
        self.level().is_some() && self.outlet.is_some()
    }

    /// Lowest ground of the cells open to a known level. Heights go from the north and the west.
    pub(super) fn outlet_bed(&self, ground: &Ground, heights: &[Option<f64>]) -> Option<Finite> {
        let reach = self.outlet.as_ref().filter(|_| self.needs_bed())?;
        let [columns, rows] = [Edge::North, Edge::West].map(|edge| ground.length(edge) as usize);
        let (first, step) = match reach.edge {
            Edge::North => (0, 1),
            Edge::South => ((rows - 1) * columns, 1),
            Edge::West => (0, columns),
            Edge::East => (columns - 1, columns),
        };
        let cells = ground.cells(reach)?;
        let heights = cells.filter_map(|index| heights[first + step * index as usize]);
        Finite::new(heights.reduce(f64::min)?).ok()
    }

    pub(super) fn ask_curves(&self, ground: Option<&Ground>, missing: &mut Vec<Missing>) {
        let duration = self.duration_s.map_or(0, Count::get);
        for (answer, curve) in self.changing() {
            if let Some(end) = curve.end_s().filter(|end| *end < f64::from(duration)) {
                missing.push(ask(answer, fill(TOO_SHORT, &[&end, &duration])));
            }
        }
        let bed = ground
            .and_then(|ground| ground.outlet_bed_m)
            .map(Finite::get);
        let facts = self
            .curves()
            .into_iter()
            .find(|facts| facts.answer == OUTFLOW);
        if let (Some(CurveFacts { lowest, .. }), Some(bed)) = (facts, bed)
            && lowest <= bed
        {
            missing.push(ask(OUTFLOW, fill(LOW_LEVEL, &[&lowest, &bed])));
        }
    }
}
