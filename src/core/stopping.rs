// stopping criteria file
use super::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    MaxIterations,
    MaxEvaluations,
    TargetReached,
    Callback,
}

/// Stopping criteria shared by all algorithms.
#[derive(Debug, Clone, Copy)]
pub struct Stopping {
    pub max_iterations: usize,

    /// Max number of evaluations. The optimization algo  never exceeds it.
    pub max_evaluations: Option<usize>,

    /// Stop when the best fitness is <= this value.
    pub target: Option<f64>,
}
impl Default for Stopping {
    fn default() -> Self {
        Self {
            max_iterations: 10,
            max_evaluations: None,
            target: None,
        }
    }
}
impl Stopping {
    pub fn validate(&self) -> Result<(), Error> {
        if self.max_iterations == 0 && self.max_evaluations.is_none() && self.target.is_none() {
            return Err(Error::InvalidConfig("no stopping criterion set".into()));
        }
        if self.target.map_or(false, |t| t.is_nan()) {
            return Err(Error::InvalidConfig("target must not be NaN".into()));
        }
        Ok(())
    }

    /// Call before starting an iteration.
    /// `next_batch` is the number of evaluations the iteration will perform.
    pub fn check(
        &self,
        iterations: usize,
        evaluations: usize,
        next_batch: usize,
        best: f64,
    ) -> Option<StopReason> {
        if self.target.map_or(false, |t| best <= t) {
            return Some(StopReason::TargetReached);
        }
        if iterations > self.max_iterations {
            return Some(StopReason::MaxIterations);
        }

        if self
            .max_evaluations
            .map_or(false, |m| evaluations + next_batch > m)
        {
            return Some(StopReason::MaxEvaluations);
        }
        None
    }
}
