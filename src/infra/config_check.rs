use garde::rules::length::HasSimpleLength;
use garde::rules::range::{Bounds, OutOfBounds};

use crate::models::{Num, Str};

impl Bounds for Num {
    const MAX: f64 = f64::MAX;
    const MIN: f64 = f64::MIN;

    type Size = f64;

    fn validate_bounds(&self, lower_bound: f64, upper_bound: f64) -> Result<(), OutOfBounds> {
        self.0.validate_bounds(lower_bound, upper_bound)
    }
}

impl HasSimpleLength for Str {
    fn length(&self) -> usize {
        self.0.len()
    }
}
