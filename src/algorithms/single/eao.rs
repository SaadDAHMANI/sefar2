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
    config: EaoConfig,
    evaluator: E,
    callback: Option<Callback<'a>>,
}

impl<'a, E> Eao<'a, E> {
    pub fn new(config: EaoConfig, evaluator: E) -> Self {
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

    // Return a mut reference to config.
    pub fn config_mut(&mut self) -> &mut EaoConfig {
        &mut self.config
    }

    pub fn evaluator_mut(&mut self) -> &mut E {
        &mut self.evaluator
    }

    pub fn evaluator(&self) -> &E {
        &self.evaluator
    }
}

impl<'a, P, E> Optimizer<P> for Eao<'a, E>
where
    P: SingleObjectiveReal,
    E: Evaluator<P>,
{
    type Output = SingleResult<Vec<f64>>;
    type Config = EaoConfig;

    fn name(&self) -> &'static str {
        "eao"
    }

    fn config(&self) -> &EaoConfig {
        &self.config
    }

    fn optimize(&mut self, problem: &mut P) -> Result<Self::Output, Error> {
        let start = Instant::now();

        //----------------------------
        // check lower and upper bounds.
        validate_bounds(&problem.domain())?;

        // check PSO parameters.
        self.config.validate()?;
        //----------------------------
        let bounds = problem.domain();

        let enzyme_count: usize = self.params.population_size;
        let active_site_dimension: usize = self.params.problem_dimension;

        let max_iter: usize = self.params.max_iterations;
        let mut break_process: bool = false;

        let ub = self.params.upper_bounds;
        let lb = self.params.lower_bounds;

        let mut reaction_rate: Vec<f64> = vec![0.0; enzyme_count];

        let mut convergence_curve = vec![0.0f64; max_iter];

        // random vector of dim length
        let mut rand_vec: Vec<f64> = vec![0.0; active_site_dimension];

        // ----------------------------

        Err(Error::ThreadPool {
            message: "Not implemented yet.".into(),
        })
    }
}

// -----------------------------------------------------------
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
        self.population_size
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
        if self.ec < 0.0 || self.ec.is_nan() {
            issues.push(Issue::new("ec", self.ec, "a value >= 0"));
        }
    }
}
