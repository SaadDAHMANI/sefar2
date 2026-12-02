// GSK file
/*
/// GSK : Gaining-Sharing Knowedge algorithm.
/// Reference:
/// Mohamed, A. W., Hadi, A. A., & Mohamed, A. K. (2020).
/// Gaining-sharing knowledge based algorithm for solving optimization problems: a novel nature-inspired algorithm.
/// International Journal of Machine Learning and Cybernetics, 11(7), 1501-1529.
/// (https​://doi.org/10.1007/s1304​2-019-01053​-x)
/// Matlab original code : <https://sites.google.com/view/optimization-project/files?authuser=0>
///
/// Written in Rust by Dr. Saad Dahmani <sd.dahmani2000@gmail.com>
///
 */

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
    utils::{AlgoRng, make_rng},
};

pub struct Gsk<'a, E> {
    config: GskConfig,
    evaluator: E,
    callback: Option<Callback<'a>>,
}

impl<'a, E> Gsk<'a, E> {
    pub fn new(config: GskConfig, evaluator: E) -> Self {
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

    /// Return a mut reference to config.
    /// The config will be checked every time before optimise().
    pub fn config_mut(&mut self) -> &mut GskConfig {
        &mut self.config
    }

    pub fn evaluator_mut(&mut self) -> &mut E {
        &mut self.evaluator
    }

    pub fn evaluator(&self) -> &E {
        &self.evaluator
    }
}

impl<'a, P, E> Optimizer<P> for Gsk<'a, E>
where
    P: SingleObjectiveReal,
    E: Evaluator<P>,
{
    type Output = SingleResult<Vec<f64>>;
    type Config = GskConfig;

    fn name(&self) -> &'static str {
        "pso"
    }

    fn config(&self) -> &GskConfig {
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

        let pop_size: usize = self.config.population_size;
        let max_iter: usize = self.config.stopping.max_iterations;
        let bounds = problem.domain();
        let problem_size: usize = bounds.dimension();
        // --------------
        let mut bsf_fit_var: f64 = f64::MAX; // the best fitness value.
        let mut bsf_solution: Vec<f64> = vec![0.0; problem_size]; // the best solution

        let mut fitness: Vec<f64> = vec![0.0f64; pop_size];
        let mut children_fitness: Vec<f64> = vec![0.0f64; pop_size];
        let mut run_funcvals: Vec<f64> = vec![0.0f64; max_iter + 1];
        // ------------------------------------------------------------

        let mut gained_shared_junior = vec![vec![0.0f64; problem_size]; pop_size];
        let mut gained_shared_senior = vec![vec![0.0f64; problem_size]; pop_size];
        //------------------------------------------------------------------------
        let g_max_f64: f64 = max_iter as f64;
        // init random generator:
        let (mut rng, _seed) = make_rng(None);
        // intialize the old population
        let mut ui = real_uniform(pop_size, &bounds, &mut rng);

        // Initialize the main population:

        //
        Err(Error::problem("Not yet implemented", None))
    }
}
// *********************************************************************
#[derive(Clone, Copy, Debug)]
pub struct GskConfig {
    /// Number of search agents.
    pub population_size: usize,

    pub stopping: Stopping,

    pub boundary: BoundaryHandling,

    /// p is the partition size ratio (p in [0, 1], i.e p varies from 0% to 100%).
    /// Number of best individuals = p*100%;
    /// Number of middle individuals = population_size - 2*p*100%;
    /// Number of worst individuals = p*100%.
    pub partition_size_p: f64,

    /// kf is the knowledge factor parameter (kf > 0). The default value is kf = 0.5.
    pub kf: f64,

    /// kr is the knowledge ratio (kr in [0, 1]). The default value is kr = 0.9.
    pub kr: f64,

    /// k is the knowedge rate (k>0). The default value is k=10.
    pub k: f64,
}

impl AlgorithmConfig for GskConfig {
    fn population_size(&self) -> usize {
        self.population_size
    }

    fn stopping(&self) -> &Stopping {
        &self.stopping
    }

    fn check(&self, issues: &mut Vec<Issue>) {
        if self.population_size == 0 {
            issues.push(Issue::new(
                "population_size",
                self.population_size,
                "an integer >= 1",
            ));
        }
        if self.partition_size_p < 0.0
            || self.partition_size_p > 1.0
            || self.partition_size_p.is_nan()
        {
            issues.push(Issue::new(
                "patition_size_p",
                self.partition_size_p,
                "a value in intervall [0, 1]",
            ));
        }

        if self.kf < 0.0 || self.kf.is_nan() {
            issues.push(Issue::new("knowledge factor (kf)", self.kf, "a value > 0"));
        };

        if self.kr < 0.0 || self.kr > 1.0 || self.kr.is_nan() {
            issues.push(Issue::new(
                "knowledge ratio (kr)",
                self.kr,
                "a value in intervall [0, 1]",
            ));
        }

        if self.k < 0.0 || self.k.is_nan() {
            issues.push(Issue::new("knowledge rate (k)", self.k, "a value > 0"));
        };
    }
}

impl Default for GskConfig {
    ///
    /// Return the default values of parameters, as follows:
    ///
    /// ~~~
    /// use sefar2::prelude::*;
    ///
    ///  GskConfig {
    ///        population_size: 12,
    ///        stopping: Stopping {
    ///            max_iterations: 5,
    ///            max_evaluations: None,
    ///            target: None,
    ///        },
    ///         boundary: BoundaryHandling::Clamp,
    ///        partition_size_p: 0.1,
    ///        kf: 0.5f64,
    ///        kr: 0.9f64,
    ///        k: 10.0f64,
    ///    };
    /// ~~~
    ///
    fn default() -> Self {
        GskConfig {
            population_size: 12,
            stopping: Stopping {
                max_iterations: 5,
                max_evaluations: None,
                target: None,
            },

            boundary: BoundaryHandling::Clamp,
            partition_size_p: 0.1,
            kf: 0.5f64,
            kr: 0.9f64,
            k: 10.0f64,
        }
    }
}
