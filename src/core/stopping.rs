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
#[must_use = "builder methods return a new value"]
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

        if self.max_iterations == usize::MAX
            && self.max_evaluations.is_none()
            && self.target.is_none()
        {
            return Err(Error::InvalidConfig("no stopping criterion set".into()));
        }

        Ok(())
    }

    pub fn with_max_iterations(mut self, max_iterations: usize) -> Self {
        self.max_iterations = max_iterations;
        self
    }

    pub fn with_max_evaluations(mut self, max_evaluations: usize) -> Self {
        self.max_evaluations = Some(max_evaluations);
        self
    }

    pub fn with_target(mut self, target: f64) -> Self {
        self.target = Some(target);
        self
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builders_set_fields() {
        let s = Stopping::default()
            .with_max_iterations(10)
            .with_max_evaluations(100)
            .with_target(1e-3);
        assert_eq!(s.max_iterations, 10);
        assert_eq!(s.max_evaluations, Some(100));
        assert_eq!(s.target, Some(1e-3));
    }

    #[test]
    fn stopping_unlimited_iterations() {
        let s = Stopping::default().with_max_iterations(usize::MAX);
        assert_eq!(
            s.validate(),
            Err(Error::InvalidConfig("no stopping criterion set".into()))
        );
    }

    #[test]
    fn builders_set_fields2() {
        let s = Stopping::default()
            .with_max_iterations(10)
            .with_target(1e-3);
        assert_eq!(s.max_iterations, 10);
        assert_eq!(s.target, Some(1e-3));
    }

    #[test]
    fn check_reports_budget() {
        let s = Stopping::default().with_max_evaluations(100);
        assert_eq!(s.check(0, 95, 10, 1.0), Some(StopReason::MaxEvaluations));
    }
}
