//! SI quantities. Use explicit unit suffixes in persisted numeric field names.

use crate::ModelError;

/// Calculation precision for the initial model.
pub type Real = f64;

/// Finite signed distance, position component or elevation in metres.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Metres(Real);

impl Metres {
    pub fn new(value: Real) -> Result<Self, ModelError> {
        if !value.is_finite() {
            return Err(ModelError::NonFinite { quantity: "length" });
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> Real {
        self.0
    }
}

/// Finite non-negative elapsed simulation time, measured from the run origin.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Seconds(Real);

impl Seconds {
    pub fn new(value: Real) -> Result<Self, ModelError> {
        if !value.is_finite() {
            return Err(ModelError::NonFinite {
                quantity: "elapsed time",
            });
        }
        if value < 0.0 {
            return Err(ModelError::NegativeElapsedTime);
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> Real {
        self.0
    }
}
