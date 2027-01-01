// Binary Equilibrium Optimizer
//

use rand::distr::{Distribution, Uniform};
use rayon::range_inclusive;
use serde::Serialize;
use std::fmt::Display;
use std::ops::ControlFlow;
use std::primitive::u8;
use std::time::{Duration, Instant};

use crate::operators::init::{binary_uniform_as_u8, fill_by_random_uniform, real_uniform};
use crate::{
    core::{
        callback::{Callback, Progress},
        config::AlgorithmConfig,
        error::{Error, Issue},
        evaluator::Evaluator,
        optimizer::Optimizer,
        problem::SingleObjectiveBinary,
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

    // Return a mut reference to config.
    pub fn config_mut(&mut self) -> &mut EoConfig {
        &mut self.config
    }

    pub fn evaluator_mut(&mut self) -> &mut E {
        &mut self.evaluator
    }

    pub fn evaluator(&self) -> &E {
        &self.evaluator
    }
}

impl<'a, P, E> Optimizer<P> for BiEo<'a, E>
where
    P: SingleObjectiveBinary,
    E: Evaluator<P>,
{
    type Output = SingleResult<Vec<bool>>;
    type Config = EoConfig;

    fn name(&self) -> &'static str {
        "bieo"
    }

    fn config(&self) -> &Self::Config {
        &self.config
    }

    fn optimize(&mut self, problem: &mut P) -> Result<Self::Output, Error> {
        //--------------------------------------------------
        let dim = problem.domain();
        let particles_no = self.config.pop_size;
        let max_iter: usize = self.config.stopping.max_iterations;

        let ub: Vec<u8> = vec![1u8; dim];
        let lb: Vec<u8> = vec![0u8; dim];
        let a1: f64 = self.config.a1;
        let a2: f64 = self.config.a2;
        let gp: f64 = self.config.gp;

        // -------------------------------------------------
        let (mut rng, seed) = crate::utils::make_rng(None);

        let info: RunInfo = RunInfo {
            algorithm: self.name().into(),
            parameters: self.config.parameters(),
            dimension: problem.domain(),
            evaluator: self.evaluator.mode(),
            seed: seed,
        };
        // --------------------------------------------------
        let mut ceq1 = vec![0u8; dim];
        let mut ceq2 = vec![0u8; dim];
        let mut ceq3 = vec![0u8; dim];
        let mut ceq4 = vec![0u8; dim];
        let mut ceq_ave = vec![0u8; dim];
        let mut ceq1_fit = f64::MAX;
        let mut ceq2_fit = f64::MAX;
        let mut ceq3_fit = f64::MAX;
        let mut ceq4_fit = f64::MAX;
        let mut ceq1_index: usize;
        //---------------------------------------------------
        // to store agents fitness values
        let mut fitness = vec![0.0f64; particles_no];
        let mut fit_old = vec![0.0f64; particles_no];
        let mut c_old: Vec<Vec<u8>>; // vec![vec![0u8; dim]; particles_no];

        //DeltaC=zeros(Particles_no,dim);
        let mut delta_c = vec![vec![0.0f64; dim]; particles_no];
        // V=zeros(Particles_no,dim);
        let mut v = vec![vec![0.0f64; dim]; particles_no];

        let mut c_pool = vec![vec![0u8; dim]; 5];

        let mut lambda = vec![0.0f64; dim];
        let mut r = vec![0.0f64; dim];
        let mut r1 = vec![0.0f64; dim];
        let mut r2 = vec![0.0f64; dim];
        let mut ceq = vec![0u8; dim];
        let mut f = vec![0.0f64; dim];
        let mut _gcp: f64 = 0.0;
        //------------------------------------------
        let interval = match Uniform::try_from(0..c_pool.len()) {
            Ok(range) => range,
            Err(_) => {
                let issues = vec![Issue::new("BiEo pool rand", c_pool.len(), "index")];
                return Err(Error::InvalidConfig { issues });
            }
        };

        let interval01 = match Uniform::try_from(0.0..1.0) {
            Ok(range) => range,

            Err(_) => {
                let issues = vec![Issue::new(
                    "BiEo rand in [0, 1]",
                    c_pool.len(),
                    "real in [0.0, 1.0]",
                )];
                return Err(Error::InvalidConfig { issues });
            }
        };
        //---------------------------------------------------
        let mut c = binary_uniform_as_u8(particles_no, dim, &mut rng);

        // Iter=0; V=1;
        let mut iter = 0;

        // the main loop of EO
        while iter < max_iter {
            let fitness = self.evaluator.evaluate(problem, &c);

            for i in 0..c.len() {
                // space bound

                // check fitness with best
                if fitness[i] < ceq1_fit {
                    ceq1_index = i;
                    ceq1_fit = fitness[i];
                    ceq1.copy_from_slice(&c[i]);
                    //  copy_vector(&c[i].genes, &mut ceq1);
                } else if (fitness[i] < ceq2_fit) & (fitness[i] > ceq1_fit) {
                    //ceq2_index = i;
                    ceq2_fit = fitness[i];
                    ceq2.copy_from_slice(&c[i]);
                    // copy_vector(&c[i].genes, &mut ceq2);
                } else if (fitness[i] < ceq3_fit)
                    & (fitness[i] > ceq2_fit)
                    & (fitness[i] > ceq1_fit)
                {
                    //ceq3_index = i;
                    ceq3_fit = fitness[i];
                    ceq3.copy_from_slice(&c[i]);
                    // copy_vector(&c[i].genes, &mut ceq3);
                } else if (fitness[i] < ceq4_fit)
                    & (fitness[i] > ceq3_fit)
                    & (fitness[i] > ceq2_fit)
                    & (fitness[i] > ceq1_fit)
                {
                    //ceq4_index = i;
                    ceq4_fit = fitness[i];
                    // copy_vector(&c[i].genes, &mut ceq4);
                    ceq3.copy_from_slice(&c[i]);
                }
            }

            //-- Memory saving--------------------------------
            if iter == 0 {
                fit_old.copy_from_slice(&fitness);
                c_old = c.clone();
            }

            for i in 0..particles_no {
                if fit_old[i] < fitness[i] {
                    fitness[i] = fit_old[i];
                    c[i].copy_from_slice(&c_old[i]);
                    // copy_vector2genome(&c_old[i], &mut c[i]);
                }
            }

            //C_old=C;  fit_old=fitness;
            for i in 0..particles_no {
                c_old[i].copy_from_slice(&c[i]);
            }
            fit_old.copy_from_slice(&fitness);
            // copy_matrix(&c, &mut c_old);
            // copy_vector(&fitness, &mut fit_old);
            // ----------------------------------------------

            // compute averaged candidate Ceq_ave
            for i in 0..dim {
                ceq_ave[i] = (ceq1[i] + ceq2[i] + ceq3[i] + ceq4[i]) / 4;
            }

            //Equilibrium pool
            for i in 0..dim {
                c_pool[0][i] = ceq1[i];
                c_pool[1][i] = ceq2[i];
                c_pool[2][i] = ceq3[i];
                c_pool[3][i] = ceq4[i];
                c_pool[4][i] = ceq_ave[i];
            }
            // comput t using Eq 09
            // t=(1-Iter/Max_iter)^(a2*Iter/Max_iter); % Eq(4)
            let tmpt = (iter / max_iter) as f64;
            let t: f64 = (1.0 - tmpt).powf(a2 * tmpt);
            // let chronos = Instant::now();
            let mut _alpha: f64 = 0.0;

            for i in 0..particles_no {
                // randomize(&mut lambda); //  lambda=rand(1,dim);  lambda in Eq(3)
                // randomize(&mut r); //  r=rand(1,dim);
                fill_by_random_uniform(&mut lambda, &mut rng, 0.0, 1.0);
                //-------------------------------------------------------
                // Ceq=C_pool(randi(size(C_pool,1)),:);
                // random selection of one candidate from the pool
                let index = interval.sample(&mut rng);
                ceq.copy_from_slice(&c_pool[index]);
                // copy_vector(&c_pool[_index], &mut ceq);
                //--------------------------------------------------------
                // compute F using Eq(3)
                // F=a1*sign(r-0.5).*(exp(-lambda.*t)-1);  %Eq(3)
                for j in 0..dim {
                    f[j] = a1 * f64::signum(r[j] - 0.5) * (f64::exp(-1.0 * lambda[j] * t) - 1.0);
                }

                // r1 and r2 to use them in Eq(15)
                // randomize(&mut r1);
                // randomize(&mut r2);
                fill_by_random_uniform(&mut r1, &mut rng, 0.0, 1.0);
                fill_by_random_uniform(&mut r2, &mut rng, 0.0, 1.0);

                //GCP=0.5*rand()*ones(1,dim)*(rand>=GP);  % Eq(7)
                for j in 0..dim {
                    // Eq. 15
                    if r2[j] > gp {
                        _gcp = 0.5 * r1[j];
                    } else {
                        _gcp = 0.0f64;
                    }

                    // G0=GCP.*(Ceq-lambda.*C(i,:));   % Eq(6)
                    let g0 = _gcp * (ceq[j] - lambda[j] * f64::from(c[i][j]));

                    // G=G0.*F;   % Eq(5)
                    _g = _g0 * f[j];

                    // Alpha=GP*(rand>GP);   % Eq(13)
                    _alpha = 0.0;
                    if interval01.sample(&mut rng) > gp {
                        _alpha = gp;
                    }
                    // DeltaC(i,:)=((Alpha+C(i,:)-Ceq).*F+(G./lambda).*(1-F)); % Eq(12)
                    delta_c[i][j] =
                        ((_alpha + c[i][j] - ceq[j]) * f[j]) + ((_g / lambda[j]) * (1.0 - f[j]));

                    //  V(i,:)=abs((2/pi)*atan((pi/2)*DeltaC(i,:))); % Eq(11)
                    // const A: f64 = 2.0/ std::f64::consts::PI;
                    // const B: f64 = std::f64::consts::PI/2.0;                            //
                    v[i][j] = (A * f64::atan(B * delta_c[i][j])).abs();
                }

                //Eq.14
                if interval01.sample(&mut rng) < 0.5 {
                    for j in 0..dim {
                        if interval01.sample(&mut rng) < v[i][j] {
                            if c[i].genes[j] == 0.0 {
                                c[i].genes[j] = 1.0;
                            } else {
                                c[i].genes[j] = 0.0;
                            }
                        }
                    }
                } else {
                    //Eq.14
                    for j in 0..dim {
                        if interval01.sample(&mut rng) < v[i][j] {
                            c[i].genes[j] = interval01.sample(&mut rng).round();
                        }
                    }
                }
            }

            convergence_curve[iter] = ceq1_fit;
        }

        // --------------------------------------------------
        let result = SingleResult {
            best_fitness: 0.0f64,
            best_genome: vec![true; 5],
            evaluations: 0,
            iterations: 0,
            history: vec![0.0; 5],
            stop_reason: StopReason::MaxIterations,
            elapsed: Duration::ZERO,
            info: info,
            bounds: None,
        };

        Ok(result)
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
