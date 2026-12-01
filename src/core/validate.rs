// bound validate file
// core/validate.rs
use super::error::Error;
use super::problem::Bounds;

pub fn validate_bounds(bounds: &Bounds) -> Result<(), Error> {
    if bounds.lower.is_empty() {
        return Err(Error::problem(
            "the search space has zero dimensions !",
            None,
        ));
    }
    if bounds.lower.len() != bounds.upper.len() {
        return Err(Error::problem(
            format!(
                "lower has {} entries but upper has {}",
                bounds.lower.len(),
                bounds.upper.len()
            ),
            None,
        ));
    }
    for (d, (l, u)) in bounds.lower.iter().zip(&bounds.upper).enumerate() {
        if !l.is_finite() || !u.is_finite() {
            return Err(Error::problem("bounds must be finite", Some(d)));
        }
        if l > u {
            return Err(Error::problem(
                format!("lower bound {l} > upper bound {u}"),
                Some(d),
            ));
        }
    }
    Ok(())
}

pub fn first_nan(fitness: &[f64]) -> Option<usize> {
    fitness.iter().position(|f| f.is_nan())
}
