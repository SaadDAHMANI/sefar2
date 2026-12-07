// EAO : Enzyme action optimizer
use std::ops::ControlFlow;
use std::time::Instant;

use crate::operators::init::{fill_by_random_uniform, real_uniform, real_uniform_one};
use crate::{
    core::{
        callback::{Callback, Progress},
        config::AlgorithmConfig,
        error::{Error, Issue},
        evaluator::Evaluator,
        optimizer::Optimizer,
        problem::SingleObjectiveReal,
        result::SingleResult,
        stopping::{StopReason, Stopping},
        validate::{first_nan, validate_bounds},
    },
    operators::boundary::BoundaryHandling,
};

/// EAO : Enzyme action optimizer
///
/// Reference:
/// Enzyme action optimizer: a novel bio-inspired optimization algorithm
/// Rodan, A., Al-Tamimi, A. K., Al-Alnemer, L., Mirjalili, S., & Tiňo, P. (2025).
/// Enzyme action optimizer: a novel bio-inspired optimization algorithm.
/// The Journal of Supercomputing, 81(5), 686
/// Paper link: <https://link.springer.com/article/10.1007/s11227-025-07052-w>
/// Original source code : <https://github.com/AliRodan/Enzyme-Action-Optimizer>
///  
/// Written in Rust by Saad Dahmani <sd.dahmani2000@gmail.com>
///
pub struct Eao<'a, E> {
    config: PsoConfig,
    evaluator: E,
    callback: Option<Callback<'a>>,
}

#[derive(Clone, Copy, Debug)]
pub struct EaoConfig {
    pub population_size: usize,
    pub stopping: Stopping,

    /// Enzyme Concentration EC. The default value = 0.1
    pub ec: f64,

    /// Define how PSO update particle position if it is out of bounds.
    pub boundary: BoundaryHandling,
}

impl AlgorithmConfig for EaoConfig {
    fn population_size(&self) -> usize {
        self.swarm_size
    }

    fn stopping(&self) -> &Stopping {
        &self.stopping
    }

    /// Report specific issues for PsoConfig.
    fn check(&self, issues: &mut Vec<Issue>) {
        if self.population_size == 0 {
            issues.push(Issue::new(
                "population size",
                self.population_size,
                "an integer >= 1",
            ));
        }
        if self.c1 < 0.0 || self.c1.is_nan() {
            issues.push(Issue::new("c1", self.c1, "a value >= 0"));
        }
        if self.c2 < 0.0 || self.c2.is_nan() {
            issues.push(Issue::new("c2", self.c2, "a value >= 0"));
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
