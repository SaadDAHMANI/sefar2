// Binary Equilibrium Optimizer
//

use std::fmt::Display;
use std::ops::ControlFlow;
use std::time::Instant;

use serde::Serialize;

use crate::operators::init::{fill_by_random_uniform, real_uniform};
use crate::{
    core::{
        callback::{Callback, Progress},
        config::AlgorithmConfig,
        error::{Error, Issue},
        evaluator::Evaluator,
        optimizer::Optimizer,
        problem::SingleObjectiveReal,
        result::{RunInfo, SingleResult},
        stopping::{StopReason, Stopping},
        validate::{first_nan, validate_bounds},
    },
    operators::boundary::BoundaryHandling,
};
// ------------------------------
pub struct BiEo<'a, E> {
    config: EoConfig,
    evaluator: E,
    callback: Option<Callback<'a>>,
}

impl<'a, E> BiEo<'a, E> {
    pub fn new(config: EoConfig, evaluator: E) -> Self {
        Self {
            config,
            evaluator,
            callback: None,
        }
    }

    pub fn with_callback<F>(mut self, f: F) -> Self
    where
        F: FnMut(&Progress<'_, [f64]>) -> ControlFlow<()> + Send + 'a,
    {
        self.callback = Some(Box::new(f));
        self
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct EoConfig {
    pub pop_size: usize,
    pub stopping: Stopping,
    pub a1: f64,
    pub a2: f64,
    pub gp: f64,
    /// Define how PSO update particle position if it is out of bounds.
    pub boundary: BoundaryHandling,
}

impl Display for EoConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Swarm size: {}, Max.iter: {}, a1: {}, a2: {}",
            self.pop_size, self.stopping.max_iterations, self.a1, self.a2
        )
    }
}

impl AlgorithmConfig for EoConfig {
    fn population_size(&self) -> usize {
        self.pop_size
    }

    fn stopping(&self) -> &Stopping {
        &self.stopping
    }

    /// Report specific issues for PsoConfig.
    fn check(&self, issues: &mut Vec<Issue>) {
        if self.pop_size == 0 {
            issues.push(Issue::new("pop_size", self.pop_size, "an integer >= 1"));
        }
        if self.a1 < 0.0 || self.a1.is_nan() {
            issues.push(Issue::new("a1", self.a1, "a value >= 0"));
        }

        if self.a2 < 0.0 || self.a2.is_nan() {
            issues.push(Issue::new("a2", self.a2, "a value >= 0"));
        }

        if self.gp < 0.0 || self.a2.is_nan() {
            issues.push(Issue::new("a2", self.a2, "a value >= 0"));
        }

        /*
        if !(self.velocity_clamp > 0.0) {
            issues.push(Issue::new(
                "velocity_clamp",
                self.velocity_clamp,
                "a value > 0",
            ));
        }*/
    }
}

impl Default for EoConfig {
    fn default() -> Self {
        Self {
            pop_size: 10,
            stopping: Stopping {
                max_iterations: 100,
                max_evaluations: None,
                target: None,
            },
            a1: 2.0,
            a2: 1.0,
            gp: 0.5,
            boundary: BoundaryHandling::Clamp,
        }
    }
}
