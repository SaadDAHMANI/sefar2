// Real-coded PSO, single objective only

use std::fmt::Display;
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

pub struct Pso<'a, E> {
    config: PsoConfig,
    evaluator: E,
    callback: Option<Callback<'a>>,
}

impl<'a, E> Pso<'a, E> {
    pub fn new(config: PsoConfig, evaluator: E) -> Self {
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
    pub fn config_mut(&mut self) -> &mut PsoConfig {
        &mut self.config
    }

    pub fn evaluator_mut(&mut self) -> &mut E {
        &mut self.evaluator
    }

    pub fn evaluator(&self) -> &E {
        &self.evaluator
    }
}

impl<'a, P, E> Optimizer<P> for Pso<'a, E>
where
    P: SingleObjectiveReal,
    E: Evaluator<P>,
{
    type Output = SingleResult<Vec<f64>>;
    type Config = PsoConfig;

    fn name(&self) -> &'static str {
        "pso"
    }

    fn config(&self) -> &PsoConfig {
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

        let dim = bounds.dimension();
        let ub = &bounds.upper;
        let lb = &bounds.lower;

        let max_iter = self.config.stopping.max_iterations;
        let nop = self.config.swarm_size;
        // --------------------------------------
        // Define the PSO's paramters
        let c1: f64 = self.config.c1;
        let c2: f64 = self.config.c2;

        let w_max: f64 = 0.9;
        let w_min: f64 = 0.2;

        let mut v_max: Vec<f64> = Vec::with_capacity(dim);
        let mut v_min: Vec<f64> = Vec::with_capacity(dim);

        for i in 0..dim {
            v_max.push((ub[i] - lb[i]) * 0.2f64);
            v_min.push(-v_max[i]);
        }

        let mut cgcurve = vec![0.0f64; max_iter + 1]; // store the 1st evaluation (before the main loop).

        // Velocities initialization
        let mut v = vec![vec![0.0f64; dim]; nop];
        let mut rand1 = vec![0.0f64; dim];
        let mut rand2 = vec![0.0f64; dim];

        let max_iterf64 = match self.config.stopping.max_evaluations {
            Some(m) if self.config.stopping.max_iterations == usize::MAX => m as f64,
            _ => self.config.stopping.max_iterations as f64,
        };
        //------------------------------------
        // PSO algorithm
        // Particles initialization

        let mut iter: usize = 0;

        let mut rng = rand::rng();
        // init. a random best solution
        let mut gbest_x = real_uniform_one(&bounds, &mut rng);
        // evaluate the 1st best solution
        let mut gbest_x_fit: f64 = self.evaluator.evaluate_one(problem, &gbest_x);

        // check of f_obj fn returned feasible fitness values.
        if gbest_x_fit.is_nan() {
            return Err(Error::NonFiniteFitness {
                iteration: 0,
                candidate: 0,
                genome: gbest_x,
            });
        }
        //----------------------------------------------------
        cgcurve[0] = gbest_x_fit; // save the 1st evaluation.

        let mut particles = real_uniform(nop, &bounds, &mut rng);

        //initialize pbest_x population with (fitness = f64::MAX)
        let mut pbest_x = real_uniform(nop, &bounds, &mut rng);

        // Callback after init.
        if let Some(cb) = self.callback.as_mut() {
            let info = Progress {
                iteration: 0,
                evaluations: 1,
                best_genome: gbest_x.as_slice(),
                best_fitness: gbest_x_fit,
            };
            if cb(&info).is_break() {
                return Ok(SingleResult {
                    best_genome: gbest_x,
                    best_fitness: gbest_x_fit,
                    evaluations: 1,
                    iterations: 0,
                    stop_reason: StopReason::Callback,
                    history: vec![gbest_x_fit],
                    elapsed: start.elapsed(),
                    evaluation_mode: self.evaluator.mode(),
                    algo_name: self.name().into(),
                    algo_config: self.config.to_string(),
                });
            }
        }
        // ---------------------------
        // 1st evaluation of candidate solutions
        let fitness_pbest_x = self.evaluator.evaluate(problem, &pbest_x);
        // check computed fitnesses
        // return the candidate solution that produced nan fit.
        if let Some(candidate) = first_nan(&fitness_pbest_x) {
            return Err(Error::NonFiniteFitness {
                iteration: iter,
                candidate,
                genome: pbest_x[candidate].clone(),
            });
        }

        let mut done_evaluations: usize;
        // ------------------------------------
        // Main PSO loop
        // for iter in 0..max_iter {

        let stop_reason = loop {
            iter += 1;
            //----------------------------------------------------
            done_evaluations = (iter - 1) * nop;

            let next_batch = (max_iter * nop) - done_evaluations;
            // eprintln!("iter : {} .. next_batch : {}", iter, next_batch);

            if let Some(r) =
                self.config
                    .stopping
                    .check(iter, done_evaluations, next_batch, gbest_x_fit)
            {
                break r;
            }
            //------------------------------------------------------------
            //Objective function computation
            // Evaluate search agent using objective function
            let fitness_particles = self.evaluator.evaluate(problem, &particles);

            // check computed fitnesses
            // return the error where fitness = nan.
            if let Some(candidate) = first_nan(&fitness_particles) {
                return Err(Error::NonFiniteFitness {
                    iteration: iter,
                    candidate,
                    genome: particles[candidate].clone(),
                });
            }

            //Update the pbest
            for k in 0..nop {
                if fitness_particles[k] < fitness_pbest_x[k] {
                    pbest_x[k][..dim].clone_from_slice(&particles[k][..dim]);
                }

                //Update the gbest
                if fitness_particles[k] < gbest_x_fit {
                    gbest_x_fit = fitness_particles[k];
                    gbest_x[..dim].clone_from_slice(&particles[k][..dim]);
                }
            }
            //Update the x and v
            let tf64 = iter as f64;
            let w = w_max - ((tf64 * (w_max - w_min)) / max_iterf64);

            for k in 0..nop {
                fill_by_random_uniform(&mut rand1, &mut rng, 0.0, 1.0);
                fill_by_random_uniform(&mut rand2, &mut rng, 0.0, 1.0);

                for j in 0..dim {
                    v[k][j] = (w * v[k][j])
                        + (c1 * rand1[j] * (pbest_x[k][j] - particles[k][j]))
                        + (c2 * rand2[j] * (gbest_x[j] - particles[k][j]));
                }
                // -----------------------------------
                for j in 0..dim {
                    if v[k][j] > v_max[j] {
                        //index1.push(j);
                        v[k][j] = v_max[j];
                    }

                    if v[k][j] < v_min[j] {
                        //index2.push(j);
                        v[k][j] = v_min[j];
                    }
                }
                //------------------------------------
                // Update particles positions
                for j in 0..dim {
                    particles[k][j] += v[k][j];
                }
                //------------------------------------
                for j in 0..dim {
                    let _ =
                        self.config
                            .boundary
                            .apply(&mut particles[k][j], lb[j], ub[j], &mut rng);
                }
            }

            cgcurve[iter] = gbest_x_fit;
            //---------- Call the callback -----------------------------
            if let Some(cb) = self.callback.as_mut() {
                let info = Progress {
                    iteration: iter,
                    evaluations: done_evaluations,
                    best_genome: gbest_x.as_slice(),
                    best_fitness: gbest_x_fit,
                };
                if cb(&info).is_break() {
                    break StopReason::Callback;
                }
            };
        };

        //--------------------------------------
        let result = SingleResult {
            best_genome: gbest_x,
            best_fitness: gbest_x_fit,
            iterations: iter,
            evaluations: done_evaluations,
            history: cgcurve,
            stop_reason,
            elapsed: start.elapsed(),
            evaluation_mode: self.evaluator.mode(),
            algo_name: self.name().into(),
            algo_config: self.config.to_string(),
        };

        Ok(result)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PsoConfig {
    pub swarm_size: usize,
    pub stopping: Stopping,
    // pub inertia_start: f64,
    // pub inertia_end: f64,
    pub c1: f64,
    pub c2: f64,
    /// Define how PSO update particle position if it is out of bounds.
    pub boundary: BoundaryHandling,
}

impl Display for PsoConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Swarm size: {}, Max.iter: {}, c1: {}, c2: {}",
            self.swarm_size, self.stopping.max_iterations, self.c1, self.c2
        )
    }
}

impl AlgorithmConfig for PsoConfig {
    fn population_size(&self) -> usize {
        self.swarm_size
    }

    fn stopping(&self) -> &Stopping {
        &self.stopping
    }

    /// Report specific issues for PsoConfig.
    fn check(&self, issues: &mut Vec<Issue>) {
        if self.swarm_size == 0 {
            issues.push(Issue::new("swarm_size", self.swarm_size, "an integer >= 1"));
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

impl Default for PsoConfig {
    fn default() -> Self {
        Self {
            swarm_size: 10,
            stopping: Stopping {
                max_iterations: 100,
                max_evaluations: None,
                target: None,
            },
            c1: 2.0,
            c2: 2.0,
            boundary: BoundaryHandling::Clamp,
        }
    }
}

#[cfg(test)]
mod pso_test {
    use super::*;

    #[test]
    fn pso_default_config_test() {
        let cfg = PsoConfig::default();
        assert_eq!(cfg.validate(), Ok(()));
    }

    #[test]
    fn pso_swarm_null_test() {
        let cfg = PsoConfig {
            swarm_size: 0,
            stopping: Stopping::default().with_max_iterations(77),
            c1: 1.0,
            c2: 1.0,
            boundary: BoundaryHandling::Clamp,
        };
        assert_eq!(
            cfg.validate(),
            Err(Error::InvalidConfig {
                issues: vec![Issue::new("swarm_size", 0, "an integer >= 1")],
            })
        );
    }
}
