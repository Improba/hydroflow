use std::{cmp::Reverse, collections::BinaryHeap};

use hydroflow_model::hydraulic::MAX_STEPS;
use serde::{Deserialize, Serialize};

/// Heaps index positive binary64 intervals by their monotonically ordered bit
/// patterns. Only chronological accepted times are written to the checkpoint.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(try_from = "Vec<f64>", into = "Vec<f64>")]
pub(super) struct Steps {
    times: Vec<f64>,
    lower: BinaryHeap<u64>,
    upper: BinaryHeap<Reverse<u64>>,
    minimum: Option<f64>,
}

impl Steps {
    pub fn times(&self) -> &[f64] {
        &self.times
    }

    pub fn len(&self) -> u32 {
        self.times.len() as u32
    }

    pub fn time(&self) -> f64 {
        self.times.last().copied().unwrap_or(0.0)
    }

    pub fn add(&mut self, time: f64) -> Result<(), &'static str> {
        let dt = time - self.time();
        if self.times.len() >= MAX_STEPS as usize || !dt.is_finite() || dt <= 0.0 {
            return Err("invalid accepted time in hydraulic diagnostics");
        }
        let bits = dt.to_bits();
        if self.lower.peek().is_none_or(|v| bits <= *v) {
            self.lower.push(bits);
        } else {
            self.upper.push(Reverse(bits));
        }
        if self.upper.len() > self.lower.len() {
            self.lower.push(self.upper.pop().unwrap().0);
        } else if self.lower.len() > self.upper.len() + 1 {
            self.upper.push(Reverse(self.lower.pop().unwrap()));
        }
        self.minimum = Some(self.minimum.map_or(dt, |m| m.min(dt)));
        self.times.push(time);
        Ok(())
    }

    pub fn stats(&self) -> (Option<f64>, Option<f64>) {
        let median = self.lower.peek().map(|&bits| {
            let left = f64::from_bits(bits);
            if self.lower.len() == self.upper.len() {
                left.midpoint(f64::from_bits(self.upper.peek().unwrap().0))
            } else {
                left
            }
        });
        (self.minimum, median)
    }
}

impl TryFrom<Vec<f64>> for Steps {
    type Error = &'static str;

    fn try_from(times: Vec<f64>) -> Result<Self, Self::Error> {
        let mut steps = Self::default();
        for time in times {
            steps.add(time)?;
        }
        Ok(steps)
    }
}

impl From<Steps> for Vec<f64> {
    fn from(steps: Steps) -> Self {
        steps.times
    }
}
