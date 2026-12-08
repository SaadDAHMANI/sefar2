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
use rand::distr::{Distribution, Uniform};

use crate::operators::init::real_uniform;
use crate::{
    core::{
        callback::{Callback, Progress},
        config::AlgorithmConfig,
        error::{Error, Issue},
        evaluator::Evaluator,
        optimizer::Optimizer,
        problem::{SingleObjectiveReal, Bounds},
        result::SingleResult,
        stopping::{StopReason, Stopping},
        validate::{first_nan, validate_bounds},
    },
    operators::boundary::BoundaryHandling,
    utils::{AlgoRng, make_rng, min_with_index},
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
    fn find_indices(&self, x: &[usize], target: usize) -> usize {
        let y: Vec<usize> = x
            .iter()
            .enumerate()
            .filter_map(|(index, &value)| if value == target { Some(index) } else { None })
            .collect();

        match y.first() {
            Some(index) => *index,
            None => 0usize,
        }
    }

    fn gained_shared_junior_r1r2r3(
        &self,
        ind_best: &[usize],
        pop_size: usize,
        rng: &mut AlgoRng
    ) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
        //let pop_size = self.params.population_size;
        // let mut rng = rand::thread_rng();

        // Initialize R1, R2, R3
        let mut r1: Vec<usize> = vec![0; pop_size];
        let mut r2: Vec<usize> = vec![0; pop_size];
        
        let interval3 = Uniform::try_from(0..pop_size).unwrap(); // pop_size cannot be null.  Uniform::from(0..pop_size);

        let mut r3: Vec<usize> = (0..pop_size).map(|_| interval3.sample(rng)).collect();

       //  eprintln!("interval3 : {:?}", interval3 );
       //  eprintln!("r3 : {:?}", r3);

        // R0: Vector from 0 to pop_size-1
        let r0: Vec<usize> = (0..pop_size).collect();

        // Fill R1 and R2 according to the position of each element in `ind_best`
        for i in 0..pop_size {
            let ind = self.find_indices(ind_best, i);
            if ind == 0 {
                // Best
                r1[i] = ind_best[1];
                r2[i] = ind_best[2];
            } else if ind == pop_size - 1 {
                // Worst
                r1[i] = ind_best[pop_size - 3];
                r2[i] = ind_best[pop_size - 2];
            } else {
                // Middle
                r1[i] = ind_best[ind - 1];
                r2[i] = ind_best[ind + 1];
            }

            //println!("i= {}; ind= {}; R1[i]= {}; R2[i]= {}", i, ind, r1[i], r2[i]);
        }

        //println!("R1 : {:?} \n R2 : {:?}", r1, r2);

        // Generate R3 such that it does not overlap with R1, R2, or R0
        let mut iterations = 0;
        loop {
            let mut conflicts = false;

            for i in 0..pop_size {
                if r3[i] == r1[i] || r3[i] == r2[i] || r3[i] == r0[i] {
                    r3[i] = interval3.sample(rng); //rng.gen_range(1..=pop_size);
                    conflicts = true;
                }
            }

            if !conflicts || iterations > 1000 {
                break;
            }
            iterations += 1;
        }

        //println!("R1: {:?}, \n R2: {:?}, \n R3: {:?}", r1, r2, r3);

        (r1, r2, r3)
    }


    fn update_gained_shared_junior (
        &self,
        gained_shared_junior: &mut [Vec<f64>],
        pop: &[Vec<f64>],
        fitness: &[f64],
        ind_best: &[usize],
        kf: f64,
        pop_size: usize,
        rng: &mut AlgoRng,
        problem_size : usize
    ) {
        let (rg1, rg2, rg3) = self.gained_shared_junior_r1r2r3(ind_best, pop_size, rng);
        
        for i in 0..pop_size {
            if fitness[i] > fitness[rg3[i]] {
                for j in 0..problem_size {
                    //Gained_Shared_Junior (ind1,:)= pop(ind1,:) +
                    // KF*ones(sum(ind1), problem_size) .* (pop(Rg1(ind1),:) - pop(Rg2(ind1),:)+
                    // pop(Rg3(ind1), :)-pop(ind1,:)) ;
                    gained_shared_junior[i][j] = pop[i][j]
                        + kf * ((pop[rg1[i]][j] - pop[rg2[i]][j])
                            + (pop[rg3[i]][j] - pop[i][j]));
                }
            } else {
                for j in 0..problem_size {
                    // Gained_Shared_Junior(ind1,:) = pop(ind1,:) +
                    // KF*ones(sum(ind1), problem_size) .* (pop(Rg1(ind1),:)
                    // - pop(Rg2(ind1),:)+pop(ind1,:)-pop(Rg3(ind1), :)) ;
                    gained_shared_junior[i][j] = pop[i][j]
                        + kf * ((pop[rg1[i]][j] - pop[rg2[i]][j])
                            + (pop[i][j] - pop[rg3[i]][j]));
                }
            }
        }
    }

     fn update_gained_shared_senior(
        &self,
        gained_shared_senior: &mut [Vec<f64>],
        pop: &[Vec<f64>],
        fitness: &[f64],
        ind_best: &[usize],
        p: f64,
        kf: f64,
        pop_size: usize,
        rng: &mut AlgoRng,
        
problem_size : usize,
   )-> Result<(), Error> {
        let (r1, r2, r3) = self.gained_shared_senior_r1r2r3(ind_best, p, rng)?;
        //let pop_size = self.params.population_size;
        // let problem_size = self.params.problem_dimension;

        for i in 0..pop_size {
            if fitness[i] > fitness[r2[i]] {
                for j in 0..problem_size {
                    // Gained_Shared_Senior(ind,:) = pop(ind,:) +
                    // KF*ones(sum(ind), problem_size) .* (pop(R1(ind),:) - pop(ind,:) +
                    // pop(R2(ind),:) - pop(R3(ind), :)) ;
                    gained_shared_senior[i][j] = pop[i][j]
                        + kf * ((pop[r1[i]][j] - pop[i][j])
                            + (pop[r2[i]][j] - pop[r3[i]][j]));
                }
            } else {
                for j in 0..problem_size {
                    // Gained_Shared_Senior(ind,:) = pop(ind,:) +
                    // KF*ones(sum(ind), problem_size) .* (pop(R1(ind),:) - pop(R2(ind),:) +
                    // pop(ind,:) - pop(R3(ind), :)) ;
                    gained_shared_senior[i][j] = pop[i][j]
                        + kf * ((pop[r1[i]][j] - pop[r2[i]][j])
                            + (pop[i][j] - pop[r3[i]][j]));
                }
            }
        }
        Ok(())
    }
    
    fn gained_shared_senior_r1r2r3(
        &self,
        ind_best: &[usize],
        p_ratio: f64,
        rng: &mut AlgoRng, 
    ) -> Result<(Vec<usize>, Vec<usize>, Vec<usize>), Error> {
        let pop_size = ind_best.len();
        //let p_ratio = self.params.get_partition_size_p();
        // Calculate the ranges for R1, R2, and R3
        let r1_size = (pop_size as f64 * p_ratio).round() as usize;
        let r2_size = (pop_size as f64 * (1.0 - 2.0 * p_ratio)).round() as usize;


        // R1: First 10% of `ind_best`, then shuffle with random indices
        let r1_slice = &ind_best[0..r1_size];
        
        // eprintln!("r1_slice = {:?}", r1_slice);
        if r1_slice.is_empty(){
            let issues = vec![Issue::new("Gsk partition_size_p", p_ratio, "reduce partition_size_p  and/or increase population.")];
            return Err(Error::InvalidConfig { issues });
        }

         let interval_1 = match Uniform::try_from(0..r1_slice.len()){
            Ok(range)=> range,
            Err(_) => {                
                   let issues = vec![Issue::new("Gsk partition_size_p", p_ratio, "adjust partition_size_p and/or increase population size.")];
                   return Err(Error::InvalidConfig { issues });
            }
        };

        let mut r1 = Vec::with_capacity(pop_size);
        for _ in 0..pop_size {
            let random_index = interval_1.sample(rng); //rng.gen_range(0..r1_slice.len());
            r1.push(r1_slice[random_index]);
        }

        // R2: Next 80% of `ind_best`, then shuffle with random indices
        let r2_slice = &ind_best[r1_size..r1_size + r2_size];

        // eprintln!("r2_slice = {:?}", r2_slice);

        if r2_slice.is_empty(){
            let issues = vec![Issue::new("Gsk partition_size_p", p_ratio, "reduce partition_size_p  and/or increase population.")];
            return Err(Error::InvalidConfig { issues });
        }
        
        let mut r2 = Vec::with_capacity(pop_size);
        let interval_2 = match Uniform::try_from(0..r2_slice.len()){
            Ok(range)=> range,
            Err(_) => {                
                  let issues = vec![Issue::new("Gsk partition_size_p", p_ratio, "adjust partition_size_p and/or increase population size.")];
                  return Err(Error::InvalidConfig { issues });
            }
        };

        for _ in 0..pop_size {
            let random_index = interval_2.sample(rng);
            r2.push(r2_slice[random_index]);
        }

        // R3: Last 10% of `ind_best`, then shuffle with random indices
        let r3_slice = &ind_best[r1_size + r2_size..];

        if r3_slice.is_empty(){                      
            let issues = vec![Issue::new("Gsk partition_size_p", p_ratio, "reduce partition_size_p  and/or increase population.")];
            return Err(Error::InvalidConfig { issues });
        }

       // eprintln!("r3_slice : {:?}", r3_slice);
        
        let mut r3 = Vec::with_capacity(pop_size);

        let interval_3 = match Uniform::try_from(0..r3_slice.len()){
           Ok(range)=> range,
            Err(_) => {                
                  let issues = vec![Issue::new("Gsk partition_size_p", p_ratio, "adjust partition_size_p and/or increase population size.")];
                  return Err(Error::InvalidConfig { issues });
            }          
        };
        
        for _ in 0..pop_size {
            let random_index = interval_3.sample(rng); //rng.gen_range(0..r3_slice.len());
            r3.push(r3_slice[random_index]);
        }
       Ok((r1, r2, r3))
    }


    fn generate_d_gained_shared_junior_mask(
        &self,
        d_gained_shared_junior: &[f64],
        pop_size: usize, problem_size : usize, rng: &mut AlgoRng
    ) -> Vec<Vec<bool>> {
        // let pop_size: usize = self.params.population_size;
        // let problem_size: usize = self.params.problem_dimension;

        // Initialize the mask matrix
        let mut mask = vec![vec![false; problem_size]; pop_size];
        let interval01 = Uniform::try_from(0.0f64..1.0f64).expect("Gsk : cannot generate uniform random numbers in [0, 1]");
        // let mut rng = rand::thread_rng();

        for i in 0..pop_size {
            for j in 0..problem_size {
                let random_value: f64 = interval01.sample(rng);
                // Compare random value to (D_Gained_Shared_Junior[i] / problem_size)
                mask[i][j] = random_value <= (d_gained_shared_junior[i] / problem_size as f64);
            }
        }
        mask
    }

    fn generate_d_gained_shared_rand_mask(&self, kr: f64, pop_size: usize, problem_size : usize, rng: &mut AlgoRng) -> Vec<Vec<bool>> {
        //let pop_size: usize = self.params.get_population_size;
        // let problem_size: usize = self.params.problem_dimension;
        let interval01 = Uniform::try_from(0.0f64..1.0f64).expect("Gsk : cannot generate uniform random value in [0, 1]!");

        let mut mask = vec![vec![false; problem_size]; pop_size];

        for i in 0..pop_size {
            for j in 0..problem_size {
                let random_value: f64 = interval01.sample(rng);
                mask[i][j] = random_value <= kr;
            }
        }
        mask
    }
    
  fn bound_constraint(&self, vi: &mut [Vec<f64>], _pop: &[Vec<f64>], np: usize, bounds :&Bounds, _rng: &mut AlgoRng) {

        //let np = self.params.get_population_size(); // Population size
        let d = bounds.dimension();
        let lb = &bounds.lower;
        let ub = &bounds.upper;

        // Check the lower bound
        for i in 0..np {
            for j in 0..d {
                // let _ = self.config.boundary.apply(&mut vi[i][j], lb[j], ub[j], rng);
                
                if vi[i][j] < lb[j] {
                    vi[i][j] = (_pop[i][j] + lb[j]) / 2.0;
                }
            }
        }
        // Check the upper bound
        for i in 0..np {
            for j in 0..d {

                // let _ = self.config.boundary.apply(&mut vi[i][j], lb[j], ub[j], rng);
                
                if vi[i][j] > ub[j] {
                    vi[i][j] = (_pop[i][j] + ub[j]) / 2.0;
                }
            }
        }
    }

    fn and_masks(
        &self,
        mask1: &[Vec<bool>],
        mask2: &[Vec<bool>],
        pop_size: usize, problem_size : usize
    ) -> Vec<Vec<bool>> {
        //let pop_size: usize = self.params.get_population_size;
        // let problem_size: usize = self.params.problem_dimension;

        let mut result_mask = vec![vec![false; problem_size]; pop_size];

        for i in 0..pop_size {
            for j in 0..problem_size {
                result_mask[i][j] = mask1[i][j] && mask2[i][j];
            }
        }
        result_mask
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
        "gsk"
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

        // let mut children_fitness: Vec<f64> = vec![0.0f64; pop_size];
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
        let mut pop = real_uniform(pop_size, &bounds, &mut rng);

        // eprintln!("pop: {:?}", pop);
        
        //  Objective function evaluation:
        //  self.evaluate_solutions(&mut pop, &mut fitness);
        let mut fitness = self.evaluator.evaluate(problem, &pop);

        // check if f_obj returned feasible fitness values
        if let Some(candidate) = first_nan(&fitness) {
            return Err(Error::NonFiniteFitness {
                iteration: 0,
                candidate,
                genome: pop[candidate].clone(),
            });
        }

        // get the best solution and its index
        let (bs_indx, bsfit) = min_with_index(&fitness).unwrap_or((0, fitness[0]));

        // Save the best fitness value for convergence trend:

        let mut bsf_solution = pop[bs_indx].clone(); // the best solution
        let mut  bsf_fit_var = bsfit; // the best fitness value.

        // Callback after init.
        if let Some(cb) = self.callback.as_mut() {
            let info = Progress::new(0, 1, bsf_solution.as_slice(), bsf_fit_var);
            if cb(&info).is_break() {
                return Ok(SingleResult {
                    best_genome: bsf_solution,
                    best_fitness: bsf_fit_var,
                    evaluations: 1,
                    iterations: 0,
                    stop_reason: StopReason::Callback,
                    history: vec![bsf_fit_var],
                    elapsed: start.elapsed(),
                });
            }
        }
        // ---------------------------------------
        run_funcvals[0] = bsf_fit_var; //save history of convergence.
 //--------------------------------------------------
     let p: f64 = self.config.partition_size_p; // partion size
     let kf = self.config.kf; //Knowledge Factor.
     let kr = self.config.kr; //Knowledge Ratio.
     let k = self.config.k; //Knowledge rate.
    let mut g: usize = 0;
    let mut d_gained_shared_junior = vec![0.0f64; pop_size];
    let mut d_gained_shared_senior = vec![0.0f64; pop_size];
    let problem_size_f64: f64 = problem_size as f64;

    let mut done_evaluations: usize;
 
      //THE MAIN LOOP
    let stop_reason = loop {
     g += 1;
     // ----------------------------------------------------------
         done_evaluations = (g - 1) * pop_size;
            let next_batch = (max_iter * pop_size) - done_evaluations;
            // eprintln!("iter : {} .. next_batch : {}", iter, next_batch);
            if let Some(r) =
                self.config
                    .stopping
                    .check(g, done_evaluations, next_batch, bsf_fit_var)
            {
                break r;
            }

     // ----------------------------------------------------------
       let d_gained_shared_value =
                                problem_size_f64 * ((g_max_f64 - g as f64) / g_max_f64).powf(k);
                            for j in 0..pop_size {
                                d_gained_shared_junior[j] = d_gained_shared_value;
                                //println!("d_gained_shared_junior[{}] = {}",j, d_gained_shared_junior[j]);
                                d_gained_shared_senior[j] =
                                    problem_size_f64 - d_gained_shared_junior[j];
                            }

// ------------------------------------------------------
                            //Sorte and sorting indexes:
                            let mut ind_best: Vec<usize> = (0..fitness.len()).collect();
                            ind_best.sort_by(|&a, &b| fitness[a].total_cmp(&fitness[b]));

                            //eprintln!("fit : {:?} \n sort indexes are : {:?}", fitness, ind_best);
                            //------------------------------------------------------------
                            // PSEUDO-CODE FOR JUNIOR GAINING SHARING KNOWLEDGE PHASE:
                                // Gained_Shared_Junior=zeros(pop_size, problem_size);
                                self.update_gained_shared_junior(
                                    &mut gained_shared_junior,
                                    &pop,
                                    &fitness,
                                    &ind_best,
                                    kf,
                                    pop_size,
                                    &mut rng, problem_size
                                );

                                // PSEUDO-CODE FOR SENIOR GAINING SHARING KNOWLEDGE PHASE:
                                self.update_gained_shared_senior(
                                    &mut gained_shared_senior,
                                    &pop,
                                    &fitness,
                                    &ind_best,
                                    p,
                                    kf,
                                    pop_size, &mut rng, problem_size
                                )?;

                                // check the lower and the upper bound.
                                 self.bound_constraint(&mut gained_shared_junior, &pop, pop_size,&bounds, &mut rng);
                                 self.bound_constraint(&mut gained_shared_senior, &pop, pop_size, &bounds, &mut rng);                             
// --------------------------------------------------------------
                                let d_gained_shared_junior_mask = self
                                .generate_d_gained_shared_junior_mask(
                                    &d_gained_shared_junior,
                                    pop_size, problem_size,  &mut rng
                                );

                            //D_Gained_Shared_Senior_mask=~D_Gained_Shared_Junior_mask;
                            let mut d_gained_shared_senior_mask: Vec<Vec<bool>> =
                                vec![vec![false; problem_size]; pop_size];

                            for i in 0..pop_size {
                                for j in 0..problem_size {
                                    d_gained_shared_senior_mask[i][j] =
                                        !d_gained_shared_junior_mask[i][j];
                                }
                            }

                             /*println!(
                                "d_gained_shared_senior_mask = {:?}",
                                d_gained_shared_senior_mask
                            );*/

                            let d_gained_shared_junior_rand_mask =
                                self.generate_d_gained_shared_rand_mask(kr, pop_size, problem_size, &mut rng);
                            /* println!(
                                "d_gained_shared_junior_rand_mask : {:?}",
                                d_gained_shared_junior_rand_mask
                            ); */

                             let d_gained_shared_junior_mask = self.and_masks(
                                &d_gained_shared_junior_mask,
                                &d_gained_shared_junior_rand_mask,
                                pop_size, problem_size
                            );

                            let d_gained_shared_senior_rand_mask =
                                self.generate_d_gained_shared_rand_mask(kr, pop_size, problem_size, &mut rng);

                            // D_Gained_Shared_Senior_mask=and(D_Gained_Shared_Senior_mask,D_Gained_Shared_Senior_rand_mask);
                            let d_gained_shared_senior_mask = self.and_masks(
                                &d_gained_shared_senior_mask,
                                &d_gained_shared_senior_rand_mask,
                                pop_size, problem_size
                            );
 //ui=pop;
                             for i in 0..pop_size {
                                  ui[i].copy_from_slice(pop[i].as_slice());
                                // copy_solution(&pop[i], &mut ui[i], problem_size);
                            }
                            
// eprintln!("pop:\n {:?}, \n ui: \n {:?}", pop, ui);
                             //ui(D_Gained_Shared_Junior_mask) = Gained_Shared_Junior(D_Gained_Shared_Junior_mask);

                            for i in 0..pop_size {
                                for j in 0..problem_size {
                                    if d_gained_shared_junior_mask[i][j] {
                                        ui[i][j] = gained_shared_junior[i][j];
                                    }
                                }
                            }

                             //ui(D_Gained_Shared_Senior_mask) = Gained_Shared_Senior(D_Gained_Shared_Senior_mask);
                            for i in 0..pop_size {
                                for j in 0..problem_size {
                                    if d_gained_shared_senior_mask[i][j] {
                                        ui[i][j] = gained_shared_senior[i][j];
                                    }
                                }
                            }
                          
                             // Objective function evaluation for childrens
                           //  self.evaluate_solutions(&mut ui, &mut children_fitness);
                           let children_fitness = self.evaluator.evaluate(problem, &ui);
                           // check fitness
                           if let Some(candidate) = first_nan(&children_fitness){
                              return  Err(Error::NonFiniteFitness { iteration: g, candidate, genome: ui[candidate].clone()});
                           };

                            // SAVE THE BEST SOLUTION:
                            // if children_fitness(i) < bsf_fit_var
                            //    bsf_fit_var = children_fitness(i);
                            //    bsf_solution = ui(i, :);
                            // end
                            for i in 0..pop_size {
                                if children_fitness[i] < bsf_fit_var {
                                    bsf_fit_var = children_fitness[i];
                                    // copy_solution(&ui[i], &mut bsf_solution, problem_size);
                                    bsf_solution.copy_from_slice(ui[i].as_slice());
                                }
                            }
                            
                            /* println!(
                                "iter : {} -- best_fit : {} -- best_sol:{:?}",
                                g, bsf_fit_var, bsf_solution
                            );*/

                              // UPDATE THE SEARCH POPULATION:
                            for i in 0..pop_size {
                                if children_fitness[i] < fitness[i] {
                                    //  popold[i] = ui[i].clone();
                                    // copy_solution(&ui[i], &mut popold[i], problem_size);

                                    // COPY BETTER SOULTIONS TO THE SEARCH POPULATION:
                                    // copy_solution(&ui[i], &mut pop[i], problem_size);

                                    pop[i].copy_from_slice(ui[i].as_slice());
                                    
                                    // COPY THE FITNESS OF THE BETTER SOLUTION TOO:
                                    fitness[i] = children_fitness[i];
                                }
   
                }
                               // SAVE THE BEST- FITNESS (convergence trend):
                      run_funcvals[g] = bsf_fit_var;                                      
 //---------- Call the callback -----------------------------
            if let Some(cb) = self.callback.as_mut() {
                let info = Progress {
                    iteration: g,
                    evaluations: done_evaluations,
                    best_genome: bsf_solution.as_slice(),
                    best_fitness: bsf_fit_var,
                };
                if cb(&info).is_break() {
                    break StopReason::Callback;
                }
            };                       
};

        //--------------------------------------
        let result = SingleResult {
            best_genome: bsf_solution,
            best_fitness: bsf_fit_var,
            iterations: g,
            evaluations: done_evaluations,
            history: run_funcvals,
            stop_reason,
            elapsed: start.elapsed(),
        };

        Ok(result)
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

impl GskConfig{

    pub fn new(population_size: usize, stopping: Stopping, boundary: BoundaryHandling, partition_size_p: f64, kf:f64, kr:f64, k: f64)-> Self{
        Self { population_size , stopping, boundary, partition_size_p, kf, kr, k }
    }
            
}

impl AlgorithmConfig for GskConfig {
    fn population_size(&self) -> usize {
        self.population_size.max(12)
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

       //----------Validate partition p parameter
       
        let group1_size: f64 = (self.population_size() as f64 * self.partition_size_p).round();
        if group1_size <1.0 {
            issues.push(Issue::new("GSK partition_size_p", self.partition_size_p, "the given value of patition_size_p is low, and do not allow search groups creation. Increase its value or increase the search population size."));
        }
            let group3_size: f64 = (self.population_size() as f64 - 2.0 * group1_size).round();
            if group3_size <1.0{

            issues.push(Issue::new("GSK partition_size_p", self.partition_size_p, "the given value of patition_size_p is high, and do not allow search groups creation. Decrease its value or increase the search population size."));
           }
               // -------------------------------------- 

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
    ///            max_iterations: 70,
    ///            max_evaluations: None,
    ///            target: None,
    ///        },
    ///         boundary: BoundaryHandling::Clamp,
    ///        partition_size_p: 0.2,
    ///        kf: 0.5f64,
    ///        kr: 0.9f64,
    ///        k: 10.0f64,
    ///    };
    /// ~~~
    ///
    fn default() -> Self {
        GskConfig {
            population_size: 20,
            stopping: Stopping {
                max_iterations: 10,
                max_evaluations: None,
                target: None,
            },

            boundary: BoundaryHandling::Clamp,
            partition_size_p: 0.2,
            kf: 0.5f64,
            kr: 0.9f64,
            k: 10.0f64,
        }
    }
}

#[cfg(test)]
mod gsk_test {
    use super::*;
    // use crate::benchmarks::real::Sphere;
    use crate::prelude::Sequential;
    #[test]
    fn gsk_gained_shared_junior_r1r2r3_test_1() {
        
        let config: GskConfig = GskConfig::new(12, Stopping::new(2, None, None), BoundaryHandling::Clamp, 0.2, 0.5, 0.9, 10.0);
        //let mut fo = Sphere::new(5);
        let mut rng = crate::utils::make_rng(None).0;
        let  gsk = Gsk::new(config, Sequential);
        // let _ = gsk.optimize(&mut fo);

        // matlab values : ind_best = [ 6  1  9  8 10  5  7  11  2  4 12  3]
        let ind_best: Vec<usize> = vec![5, 0, 8, 7, 9, 4, 6, 10, 1, 3, 11, 2];

        // matlab values : R1 =[ 6 11 4 2 10  1  5 9  1  8  7  4]
        let ans_r1: Vec<usize> = vec![5, 10, 3, 1, 9, 0, 4, 8, 0, 7, 6, 3];

        // matlab values : R2 = [9 4 12 12 7 9 11 10  8 5 2 3]
        let ans_r2: Vec<usize> = vec![8, 3, 11, 11, 6, 8, 10, 9, 7, 4, 1, 2];

        let (r1, r2, _r3) = gsk.gained_shared_junior_r1r2r3(&ind_best, config.population_size, &mut rng);

        //assert_eq!(gsk.params.population_size, ind_best.len());
        //assert_eq!(r1.len(), ind_best.len());
        assert_eq!(r1, ans_r1);
        assert_eq!(r2, ans_r2);
    }

    #[test]
    fn gsk_gained_shared_junior_r1r2r3_test_2() {

        let config: GskConfig = GskConfig::new(15, Stopping::new(2, None, None), BoundaryHandling::Clamp, 0.2, 0.5, 0.9, 10.0);
        //let fo = Sphere::new(5);

        let mut rng = crate::utils::make_rng(None).0;

        let  gsk = Gsk::new(config, Sequential);
        // let _ = gsk.optimize(&mut fo);

        //----------------------------------------------------------------------------------
        let ind_best: Vec<usize> = vec![3, 4, 10, 14, 9, 13, 7, 2, 12, 5, 8, 11, 0, 6, 1];

        let ans_r1: Vec<usize> = vec![11, 0, 7, 4, 3, 12, 0, 13, 5, 14, 4, 8, 2, 9, 10];

        let ans_r2: Vec<usize> = vec![6, 6, 12, 10, 10, 8, 1, 2, 11, 13, 14, 0, 5, 7, 9];

        let (r1, r2, _r3) = gsk.gained_shared_junior_r1r2r3(&ind_best, config.population_size,&mut rng );

        assert_eq!(r1, ans_r1);
        assert_eq!(r2, ans_r2);
    }

    #[test]
    fn gsk_gained_shared_senior_r1r2r3_test_1() {

        let config: GskConfig = GskConfig::new(12, Stopping::new(2, None, None), BoundaryHandling::Clamp, 0.2, 0.5, 0.9, 10.0);
        // let mut fo = Sphere::new(5);

        let mut rng = crate::utils::make_rng(None).0;

        let  gsk = Gsk::new(config, Sequential);
        // let _ = gsk.optimize(&mut fo);
                
//----------------------------------------------------
        let ind_best: Vec<usize> = vec![5, 0, 8, 7, 9, 4, 6, 10, 1, 3, 11, 2];

        let ans_r1: Vec<usize> = vec![5; config.population_size];

        let ans_r3: Vec<usize> = vec![2; config.population_size];

        let p = 0.1f64;

        let (r1, r2, r3) = gsk.gained_shared_senior_r1r2r3(&ind_best, p, &mut rng).unwrap();

        assert_eq!(r1, ans_r1);
        assert_eq!(r3, ans_r3);
        for i in 0..config.population_size {
            assert_ne!(r1[i], r2[i]);
            assert_ne!(r3[i], r2[i]);
        }
    }

    #[test]
    fn gsk_gained_shared_senior_r1r2r3_test_2() {

        let config: GskConfig = GskConfig::new(15, Stopping::new(2, None, None), BoundaryHandling::Clamp, 0.2, 0.5, 0.9, 10.0);
        // let mut fo = Sphere::new(5);
        let mut rng = crate::utils::make_rng(None).0;
        let  gsk = Gsk::new(config, Sequential);
       //  let _ = gsk.optimize(&mut fo);
 //------------------------------------------------------------
        let ind_best: Vec<usize> = vec![3, 4, 10, 14, 9, 13, 7, 2, 12, 5, 8, 11, 0, 6, 1];

        let ans_r3: Vec<usize> = vec![1; config.population_size];
        let p = 0.1f64;
        let (r1, r2, r3) = gsk.gained_shared_senior_r1r2r3(&ind_best, p, &mut rng).unwrap();

        let x1: usize = 3;
        let x2: usize = 4;

        assert_eq!(r1.contains(&x1), true);
        assert_eq!(r1.contains(&x2), true);

        for i in 2..ind_best.len() {
            assert_eq!(r1.contains(&ind_best[i]), false);
        }

        assert_eq!(r3, ans_r3);

        for i in 0..config.population_size {
            assert_ne!(r1[i], r2[i]);
            assert_ne!(r3[i], r2[i]);
        }
    }
    

    /*
            #[test]
            fn gsk_update_gained_shared_junior_test_1() {
                let settings: GSKparams = GSKparams::default();

                let mut fo = SumAbsFunction {};
                let gsk: GSK<SumAbsFunction> = GSK::new(&settings, &mut fo);

                let ind_best: Vec<usize> = vec![8, 2, 0, 11, 9, 4, 3, 6, 5, 7, 1, 10];

                //let ans_r1: Vec<usize> = vec![5, 10, 3, 1, 9, 0, 4, 8, 0, 7, 6, 3];

                //let ans_r2: Vec<usize> = vec![8, 3, 11, 11, 6, 8, 10, 9, 7, 4, 1, 2];

                let (_rg1, _rg2, _rg3) =
                    gsk.gained_shared_junior_r1r2r3(&ind_best, settings.population_size);
                //let rg1 : Vec<usize> = vec![]
                let _rg3: Vec<usize> = vec![9, 3, 9, 7, 7, 0, 11, 0, 3, 8, 5, 4];

                let g1: Genome = Genome {
                    id: 1,
                    genes: vec![-2.7754, 3.7144, -3.2501],
                    fitness: None,
                };
                let g2: Genome = Genome {
                    id: 2,
                    genes: vec![-4.0784, 6.5339, 8.2745],
                    fitness: None,
                };
                let g3: Genome = Genome {
                    id: 3,
                    genes: vec![-5.3083, 2.0748, -1.5022],
                    fitness: None,
                };
                let g4: Genome = Genome {
                    id: 4,
                    genes: vec![5.1778, -1.5360, 8.6996],
                    fitness: None,
                };
                let g5: Genome = Genome {
                    id: 5,
                    genes: vec![-3.2613, -8.8368, -0.6691],
                    fitness: None,
                };
                let g6: Genome = Genome {
                    id: 6,
                    genes: vec![-6.7042, -7.6470, 3.2823],
                    fitness: None,
                };

                let g7: Genome = Genome {
                    id: 7,
                    genes: vec![-4.3057, 4.6932, -7.0230],
                    fitness: None,
                };
                let g8: Genome = Genome {
                    id: 8,
                    genes: vec![-0.8740, 9.1076, -7.8404],
                    fitness: None,
                };
                let g9: Genome = Genome {
                    id: 9,
                    genes: vec![-6.1135, 1.1412, -0.2510],
                    fitness: None,
                };

                let g10: Genome = Genome {
                    id: 10,
                    genes: vec![0.8960, 7.1767, 2.7477],
                    fitness: None,
                };
                let g11: Genome = Genome {
                    id: 11,
                    genes: vec![-4.6326, -9.1553, -5.7893],
                    fitness: None,
                };
                let g12: Genome = Genome {
                    id: 12,
                    genes: vec![-4.1194, 1.3157, 5.3672],
                    fitness: None,
                };

                let mut pop: Vec<Genome> = vec![g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12];
                let mut fitness: Vec<f64> = vec![0.0; settings.population_size];
                for i in 0..settings.population_size {
                    fitness[i] = gsk.problem.objectivefunction(&mut pop[i].genes);
                    //pop[i].fitness = Some(fitness[i]);
                }

                assert_eq!(fitness[11], 10.8023);

                let mut gained_shared_junior =
                    vec![vec![0.0f64; settings.problem_dimension]; settings.population_size];
                let kf: f64 = 0.5;

                gsk.update_gained_shared_junior(
                    &mut gained_shared_junior,
                    &pop,
                    &fitness,
                    &ind_best,
                    kf,
                    settings.get_population_size(),
                );

                let ans0: Vec<f64> = vec![-5.205550000000001, 2.3628, -9.6837];
                let ans5 = vec![-6.45565, -4.173500000000001, 0.42479999999999984];
                let ans8 = vec![-13.0256, 1.6600000000000001, -3.8523499999999995];
                let ans11 = vec![-6.38415, 4.6608, 5.386450000000001];

                assert_eq!(gained_shared_junior[0], ans0);
                assert_eq!(gained_shared_junior[5], ans5);
                assert_eq!(gained_shared_junior[8], ans8);
                assert_eq!(gained_shared_junior[11], ans11);
            }

        #[test]
        fn gsk_update_gained_shared_senior_test_1() {
            let settings: GSKparams = GSKparams::default();

            let mut fo = SumAbsFunction {};
            let gsk: GSK<SumAbsFunction> = GSK::new(&settings, &mut fo);

            let ind_best: Vec<usize> = vec![5, 9, 7, 4, 1, 0, 3, 2, 11, 10, 6, 8];

            let (_r1, _r2, _r3) = gsk.gained_shared_senior_r1r2r3(&ind_best, 0.1);

            let r1: Vec<usize> = vec![5; settings.population_size];
            let r3: Vec<usize> = vec![8; settings.population_size];
            let _r2: Vec<usize> = vec![2, 7, 2, 4, 6, 10, 7, 6, 9, 0, 3, 1];

            //----check r1 and r3
            assert_eq!(_r1, r1);
            assert_eq!(_r3, r3);
            //-------------------

            let g1: Genome = Genome {
                id: 1,
                genes: vec![9.0244, 3.7681, -3.4864],
                fitness: None,
            };
            let g2: Genome = Genome {
                id: 2,
                genes: vec![9.7028, 1.0832, 4.8482],
                fitness: None,
            };
            let g3: Genome = Genome {
                id: 3,
                genes: vec![5.5498, -4.0074, 7.0592],
                fitness: None,
            };
            let g4: Genome = Genome {
                id: 4,
                genes: vec![9.8544, -2.9158, -3.6107],
                fitness: None,
            };
            let g5: Genome = Genome {
                id: 5,
                genes: vec![-8.0875, -6.3500, 0.2394],
                fitness: None,
            };
            let g6: Genome = Genome {
                id: 6,
                genes: vec![-2.9024, 4.2226, 4.1251],
                fitness: None,
            };

            let g7: Genome = Genome {
                id: 7,
                genes: vec![5.1473, -8.0609, 8.7191],
                fitness: None,
            };
            let g8: Genome = Genome {
                id: 8,
                genes: vec![3.1684, -3.1908, -7.5078],
                fitness: None,
            };
            let g9: Genome = Genome {
                id: 9,
                genes: vec![6.8101, -7.7669, -7.8793],
                fitness: None,
            };

            let g10: Genome = Genome {
                id: 10,
                genes: vec![5.1933, 2.3621, -3.8157],
                fitness: None,
            };
            let g11: Genome = Genome {
                id: 11,
                genes: vec![9.4040, -9.4681, 2.3743],
                fitness: None,
            };
            let g12: Genome = Genome {
                id: 12,
                genes: vec![7.3504, -5.9759, 5.0112],
                fitness: None,
            };

            let mut pop: Vec<Genome> = vec![g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12];
            let mut fitness: Vec<f64> = vec![0.0; settings.population_size];
            for i in 0..settings.population_size {
                fitness[i] = gsk.problem.objectivefunction(&mut pop[i].genes);
                //pop[i].fitness = Some(fitness[i]);
            }

            assert_eq!(fitness[11], 18.3375);

            let mut gained_shared_senior =
                vec![vec![0.0f64; settings.problem_dimension]; settings.population_size];
            let kf: f64 = 0.5;
            let p = 10.0;
            gsk.update_gained_shared_senior(
                &mut gained_shared_senior,
                &pop,
                &fitness,
                &ind_best,
                p,
                kf,
                settings.get_population_size(),
            );

            let ans: Vec<&[f64]> = vec![
                &[5.905449999999999, 13.6506, -2.7570000000000006],
                &[1.5793499999999998, 4.94095, 4.6724],
                &[0.6935499999999992, 1.9873500000000002, 13.061399999999999],
                &[-3.972800000000001, 1.3618499999999996, 4.316549999999999],
                &[-19.56115, 0.5002000000000004, 2.0017500000000004],
                &[-13.911850000000001, 17.0627, 11.0027],
                &[-0.6984000000000004, 0.3689, 6.607849999999999],
                &[-2.6773000000000007, 5.239000000000001, -9.61905],
                &[1.1454500000000003, 3.292349999999999, 0.15469999999999917],
                &[-1.578500000000001, 7.653849999999999, 2.0218499999999993],
                &[4.77295, -0.19720000000000049, 5.3839999999999995],
                &[3.670349999999999, 3.5484, 10.931899999999999],
            ];
            for i in 0..settings.population_size {
                assert_eq!(gained_shared_senior[i], ans[i]);
            }
        }
    */
}
