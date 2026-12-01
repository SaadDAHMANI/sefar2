use std::ops::ControlFlow;

use sefar2::benchmarks::real::Sphere;
use sefar2::prelude::Parallel;
use sefar2::prelude::*;

fn main() {
    println!("Hello, Sefar2!");
    pso_sphere_sequential_test1();
    //  pso_sphere_parallel_test1();
}

#[allow(dead_code)]
fn pso_sphere_sequential_test1() {
    eprintln!("--> Sphere - PSO - Sequential.");

    let config = PsoConfig {
        c1: 1.0,
        c2: 2.0,
        swarm_size: 20,
        max_iterations: 100,
    };

    let mut problem = Sphere::new(5);

    let mut algox = Pso::new(config, Sequential).with_callback(|p| {
        if p.best_fitness > 1e-4 {
            eprintln!("iter: {}; best-fit: {:.5}.", p.iteration, p.best_fitness);
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    });

    if let Ok(output) = algox.optimize(&mut problem) {
        println!(
            "Final best-fit: {:?}, Final best.sol: {:?}, Fobj.evaluations: {}",
            output.best_fitness, output.best_genome, output.evaluations
        );
    }
}

#[allow(dead_code)]
fn pso_sphere_parallel_test1() {
    eprintln!("--> Sphere - PSO - Parallel.");

    let config = PsoConfig {
        c1: 2.0,
        c2: 2.0,
        swarm_size: 20,
        max_iterations: 100,
    };

    let mut problem = Sphere::new(5);

    let mut algo = Pso::new(config.clone(), Parallel::new(2));

    if let Ok(output) = algo.optimize(&mut problem) {
        println!(
            "best.sol : {:?}, best-fit : {:?} || {:?} threads were used.",
            output.best_genome,
            output.best_fitness,
            algo.evaluator.threads()
        );
    };
}
