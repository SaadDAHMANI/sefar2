// bound validate file
// core/validate.rs
use super::error::Error;
use super::problem::Bounds;

pub fn validate_bounds(bounds: &Bounds) -> Result<(), Error> {
    if bounds.lower.is_empty() {
        return Err(Error::InvalidProblem("dimension must be > 0".into()));
    }
    if bounds.lower.len() != bounds.upper.len() {
        return Err(Error::InvalidProblem(
            "lower and upper bounds differ in length".into(),
        ));
    }
    if bounds
        .lower
        .iter()
        .zip(&bounds.upper)
        .any(|(l, u)| !l.is_finite() || !u.is_finite() || l > u)
    {
        return Err(Error::InvalidProblem(
            "each bound must be finite with lower <= upper".into(),
        ));
    }
    Ok(())
}

pub fn check_not_nan(fitness: &[f64]) -> Result<(), Error> {
    if fitness.iter().any(|f| f.is_nan()) {
        Err(Error::NonFiniteFitness)
    } else {
        Ok(())
    }
}

pub fn check_not_nan_one(fitness: f64) -> Result<(), Error> {
    if fitness.is_nan() {
        Err(Error::NonFiniteFitness)
    } else {
        Ok(())
    }
}
