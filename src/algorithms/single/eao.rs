use std::fmt::Display;
// EAO : Enzyme action optimizer
use serde::Serialize;
use std::ops::ControlFlow;
use std::time::Instant;

use rand::distr::{Distribution, Uniform};

use crate::operators::init::{fill_by_random_uniform, real_uniform};
use crate::utils::{self, AlgoRng};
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

    fn pick_two_random_distinct_substrates(dim: usize, rng: &mut AlgoRng) -> (usize, usize) {
        let between = Uniform::try_from(0..dim).unwrap();

        let indx1: usize = between.sample(rng);
        let mut indx2: usize = indx1;
        let mut counter: usize = 0;

        while indx1 == indx2 {
            indx2 = between.sample(rng);
            counter += 1;
            if counter > 100 {
                break;
            }
            // println!("counter = {}", counter);
        }
        (indx1, indx2)
    }
    fn do_second_substrate_position(
        candidate_a: &mut [f64],
        candidate_b: &mut [f64],
        substrate: &[f64],
        best_substrate: &[f64],
        s1: &[f64],
        s2: &[f64],
        af: f64,
        active_dim: usize,
        ec: f64,
        rng: &mut AlgoRng,
        lb: &[f64],
        ub: &[f64],
    ) {
        let mut rand_vec = vec![0.0; active_dim];
        fill_by_random_uniform(&mut rand_vec, rng, 0.0, 1.0);

        //  println!("rand_vc : {:?}", rand_vec);

        let sca1: Vec<f64> = rand_vec.iter().map(|x| ec + (1.0 - ec) * x).collect();

        // println!("scA1: {:?}", sca1);

        fill_by_random_uniform(&mut rand_vec, rng, 0.0, 1.0);

        // println!("rand_vc : {:?}", rand_vec);
        let exa: Vec<f64> = rand_vec
            .iter()
            .map(|x| (ec + (1.0 - ec) * x) * af)
            .collect();

        // println!("exa : {:?}", exa);
        for j in 0..active_dim {
            candidate_a[j] = substrate[j]
                + sca1[j] * (s1[j] - s2[j])
                + (exa[j] * (best_substrate[j] - substrate[j]));
        }

        // Space bound
        for j in 0..active_dim {
            candidate_a[j] = f64::min(candidate_a[j], ub[j]);
            candidate_a[j] = f64::max(candidate_a[j], lb[j]);
        }
        // ==============================================================================================
        // Scalar random factors  for all dimensions

        let intervall = Uniform::try_from(0.0f64..=1.0).unwrap();

        let scb1 = ec + (1.0 - ec) * intervall.sample(rng);
        let exb = (ec + (1.0 - ec) * intervall.sample(rng)) * af;
        for j in 0..active_dim {
            candidate_b[j] =
                substrate[j] + scb1 * (s1[j] - s2[j]) + exb * (best_substrate[j] - substrate[j]);
        }

        // Space bound
        for j in 0..active_dim {
            candidate_b[j] = f64::min(candidate_b[j], ub[j]);
            candidate_b[j] = f64::max(candidate_b[j], lb[j]);
        }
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

        let enzyme_count: usize = self.config.enzyme_count;
        let active_site_dimension: usize = bounds.dimension();

        let max_iter: usize = self.config.stopping.max_iterations;

        let (mut rng, seed) = utils::make_rng(None);

        let ub = &bounds.upper;
        let lb = &bounds.lower;
        let ec = self.config.ec;
        let run_info = RunInfo {
            algorithm: self.name().into(),
            parameters: self.config.parameters(),
            evaluator: self.evaluator.mode(),
            dimension: active_site_dimension,
            seed,
        };

        // let mut reaction_rate: Vec<f64> = vec![0.0; enzyme_count];

        let mut convergence_curve = vec![0.0f64; max_iter + 1];

        // random vector of dim length
        let mut rand_vec: Vec<f64> = vec![0.0; active_site_dimension];

        let mut first_substrate_position: Vec<f64> = vec![0.0; active_site_dimension];
        let mut second_substrate_position = first_substrate_position.clone();
        let mut updated_position = first_substrate_position.clone();

        let mut _first_evaluation: f64 = 0.0;
        let mut _second_evaluation: f64 = 0.0;
        let mut _updated_fitness: f64 = 0.0;
        let mut s1 = first_substrate_position.clone();
        let mut s2 = first_substrate_position.clone();
        let mut candidate_a = first_substrate_position.clone();
        let mut candidate_b = first_substrate_position.clone();

        let mut _candidate_a_fitness: f64 = 0.0;
        let mut _candidate_b_fitness: f64 = 0.0;

        // =============================================================

        let mut substrate_pool = real_uniform(enzyme_count, &bounds, &mut rng); // self.initialize(self.params, InitializationMode::RealUniform);

        // ______________ fitness evaluation ___________________________
        //Evaluation of search agents
        // =============================================================
        let mut reaction_rate = self.evaluator.evaluate(problem, &mut substrate_pool);

        let mut done_evaluations: usize = enzyme_count;

        // check fitness is nan
        if let Some(candidate) = first_nan(&reaction_rate) {
            return Err(Error::NonFiniteFitness {
                iteration: 0,
                candidate,
                genome: substrate_pool[candidate].clone(),
            });
        }
        // ----------------------------
        // [OptimalCatalysis, idx] = min(ReactionRate);

        let best_idx: usize = reaction_rate
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(i, _)| i)
            .unwrap_or(0);

        // best fitness so-far
        let mut optimal_catalysis = reaction_rate[best_idx];

        // the best solution
        let mut best_substrate = substrate_pool[best_idx].clone();

        // Callback after init.
        if let Some(cb) = self.callback.as_mut() {
            let info = Progress {
                iteration: 0,
                evaluations: done_evaluations,
                best_genome: best_substrate.as_slice(),
                best_fitness: optimal_catalysis,
            };
            if cb(&info).is_break() {
                return Ok(SingleResult {
                    best_genome: best_substrate,
                    best_fitness: optimal_catalysis,
                    evaluations: done_evaluations,
                    iterations: 0,
                    stop_reason: StopReason::Callback,
                    history: vec![optimal_catalysis],
                    elapsed: start.elapsed(),
                    info: run_info,
                    bounds: Some(bounds),
                });
            }
        }
        // =============================================================
        let mut iter: usize = 0;

        // MAIN LOOP
        let stop_reason = loop {
            iter += 1;
            //-----------------------------------------
            if let Some(r) = self
                .config
                .stopping
                .check(iter, done_evaluations, optimal_catalysis)
            {
                break r;
            }
            // --------------------------------------------

            let af = f64::sqrt(iter as f64 / max_iter as f64);
            //-----------------------------------------------

            for i in 0..enzyme_count {
                // === 1) Update FirstSubstratePosition

                // FirstSubstratePosition = (BestSubstrate - SubstratePool(i,:)) +
                // rand(1, ActiveSiteDimension).* sin(AF * SubstratePool(i,:));
                fill_by_random_uniform(&mut rand_vec, &mut rng, 0.0, 1.0);

                for j in 0..active_site_dimension {
                    first_substrate_position[j] = (best_substrate[j] - substrate_pool[i][j])
                        + (rand_vec[j] * f64::sin(af * substrate_pool[i][j]));
                }

                // SPACE BOUND
                //
                // FirstSubstratePosition = max(min(FirstSubstratePosition, UB),LB);
                for j in 0..active_site_dimension {
                    first_substrate_position[j] = f64::min(first_substrate_position[j], ub[j]);
                    first_substrate_position[j] = f64::max(first_substrate_position[j], lb[j]);
                }
                //  FirstEvaluation = EvaluateCatalysis(FirstSubstratePosition);
                _first_evaluation = self
                    .evaluator
                    .evaluate_one(problem, &mut first_substrate_position);
                done_evaluations += 1;

                if _first_evaluation.is_nan() {
                    return Err(Error::NonFiniteFitness {
                        iteration: iter,
                        candidate: 1,
                        genome: first_substrate_position,
                    });
                }

                // === 2) Pick two random distinct Substrates
                let (indx1, indx2) =
                    Self::pick_two_random_distinct_substrates(active_site_dimension, &mut rng);
                // S1 = SubstratePool(Substrates(1), :);
                // S2 = SubstratePool(Substrates(2), :);
                s1.copy_from_slice(&substrate_pool[indx1]);
                s2.copy_from_slice(&substrate_pool[indx2]);
                // ====== 2.1) vector-valued random factors for each dimension

                // println!("(s1, s2) = ({}, {})", s1, s2);
                Self::do_second_substrate_position(
                    &mut candidate_a,
                    &mut candidate_b,
                    &substrate_pool[i],
                    &best_substrate,
                    &s1,
                    &s2,
                    af,
                    active_site_dimension,
                    ec,
                    &mut rng,
                    lb,
                    ub,
                );

                _candidate_a_fitness = self.evaluator.evaluate_one(problem, &mut candidate_a);
                if _candidate_a_fitness.is_nan() {
                    return Err(Error::NonFiniteFitness {
                        iteration: iter,
                        candidate: 2,
                        genome: candidate_a,
                    });
                };

                _candidate_b_fitness = self.evaluator.evaluate_one(problem, &mut candidate_b);

                if _candidate_b_fitness.is_nan() {
                    return Err(Error::NonFiniteFitness {
                        iteration: iter,
                        candidate: 3,
                        genome: candidate_b,
                    });
                }

                done_evaluations += 2;

                if _candidate_a_fitness < _candidate_b_fitness {
                    second_substrate_position.copy_from_slice(&candidate_a);
                    _second_evaluation = _candidate_a_fitness;
                } else {
                    second_substrate_position.copy_from_slice(&candidate_b);
                    _second_evaluation = _candidate_b_fitness;
                }

                //== 3) Compare FirstSubstratePosition vs. SecondSubstratePosition
                if _first_evaluation < _second_evaluation {
                    updated_position.copy_from_slice(&first_substrate_position);
                    _updated_fitness = _first_evaluation;
                } else {
                    updated_position.copy_from_slice(&second_substrate_position);
                    _updated_fitness = _second_evaluation;
                };

                // == 4) Update SubstratePool & Global Best
                if _updated_fitness < reaction_rate[i] {
                    substrate_pool[i].copy_from_slice(&updated_position);
                    reaction_rate[i] = _updated_fitness;

                    // Copy the best sol:
                    if _updated_fitness < optimal_catalysis {
                        optimal_catalysis = _updated_fitness;
                        best_substrate.copy_from_slice(&updated_position);
                    }
                };
            }
            //---------------------------------------------------
            convergence_curve[iter] = optimal_catalysis;
            //---------- Call the callback -----------------------------
            if let Some(cb) = self.callback.as_mut() {
                let info = Progress {
                    iteration: iter,
                    evaluations: done_evaluations,
                    best_genome: best_substrate.as_slice(),
                    best_fitness: optimal_catalysis,
                };
                if cb(&info).is_break() {
                    break StopReason::Callback;
                }
            };
        };

        let result = SingleResult {
            best_genome: best_substrate,
            best_fitness: optimal_catalysis,
            iterations: iter,
            evaluations: done_evaluations,
            history: convergence_curve,
            stop_reason,
            elapsed: start.elapsed(),
            info: run_info,
            bounds: Some(bounds),
        };

        Ok(result)
    }
}

// -----------------------------------------------------------
#[derive(Clone, Copy, Debug, Serialize)]
pub struct EaoConfig {
    pub enzyme_count: usize,
    pub stopping: Stopping,

    /// Enzyme Concentration EC. The default value = 0.1
    pub ec: f64,

    /// Define how PSO update particle position if it is out of bounds.
    pub boundary: BoundaryHandling,
}

impl EaoConfig {
    pub fn new(
        enzyme_count: usize,
        stopping: Stopping,
        ec: f64,
        boundary: BoundaryHandling,
    ) -> Self {
        Self {
            enzyme_count,
            stopping,
            ec,
            boundary,
        }
    }
}

impl Display for EaoConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Enzyme count: {}, Max.iter: {}, Ec: {}",
            self.enzyme_count, self.stopping.max_iterations, self.ec
        )
    }
}

impl AlgorithmConfig for EaoConfig {
    fn population_size(&self) -> usize {
        self.enzyme_count
    }

    fn stopping(&self) -> &Stopping {
        &self.stopping
    }

    /// Report specific issues for PsoConfig.
    fn check(&self, issues: &mut Vec<Issue>) {
        if self.enzyme_count == 0 {
            issues.push(Issue::new(
                "population size",
                self.enzyme_count,
                "an integer >= 1",
            ));
        }
        if self.ec < 0.0 || self.ec.is_nan() {
            issues.push(Issue::new("ec", self.ec, "a value >= 0"));
        }
    }
}
