// utils file

/// Index of the smallest value (NaN-safe through `total_cmp`).
/// Returns `None` for an empty slice.
pub fn argmin(values: &[f64]) -> Option<usize> {
    values
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .map(|(i, _)| i)
}
