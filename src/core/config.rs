// config trait file

use super::error::{Error, Issue};
use super::stopping::Stopping;

pub trait AlgorithmConfig: Clone {
    /// Number of candidates evaluated per iteration (swarm size, population size...).
    fn population_size(&self) -> usize;

    fn stopping(&self) -> &Stopping;

    /// Algorithm-specific checks. Push one `Issue` per invalid field.
    fn check(&self, issues: &mut Vec<Issue>);

    /// Shared checks plus algorithm-specific ones, reported together.
    fn validate(&self) -> Result<(), Error> {
        let mut issues = Vec::new();
        self.stopping().collect_issues(&mut issues);

        if let Some(m) = self.stopping().max_evaluations {
            if m < self.population_size() {
                issues.push(Issue::new(
                    "stopping.max_evaluations",
                    m,
                    &format!("a value >= population size ({})", self.population_size()),
                ));
            }
        }

        self.check(&mut issues);

        if issues.is_empty() {
            Ok(())
        } else {
            Err(Error::InvalidConfig { issues })
        }
    }
}
