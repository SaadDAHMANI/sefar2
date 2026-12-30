use std::ops::ControlFlow;

use sefar2::benchmarks::cec11::Cec11F1;
use sefar2::benchmarks::real::{Sphere, SumAbsFunction};

use sefar2::prelude::Parallel;
use sefar2::prelude::*;

fn main() {
    println!("Hello, Sefar2!");
    // gsk_sphere_sequential_test1();
    // gsk_cec11_f1_sequential_test1();
    // eao_sphere_sequential_test1();
    eao_sphere_parallel_test1();
    // pso_sphere_sequential_test1();
    // pso_sphere_sequential_print_simple_test();
    // pso_sphere_sequential_print_every_test();
    // let _ = pso_sphere_parallel_test1();
    // pso_sphere_parallel_print_every();
}

#[allow(dead_code)]
fn eao_sphere_sequential_test1() {
    eprintln!("--> Sphere - EAO - Sequential.");

    let stopping = Stopping::new(10, Some(3012), None);
    let enzyme_count = 30;
    let ec = 0.1;

    let config = EaoConfig::new(enzyme_count, stopping, ec, BoundaryHandling::Clamp);

    let mut problem = SumAbsFunction::new(10); // Sphere::new(10);

    let mut algox = Eao::new(config, Sequential).with_callback(|p| {
        if p.best_fitness > 1e-20 {
            eprintln!(
                "Eao -- iter: {}; best-fit: {:?}. Eval. {}",
                p.iteration, p.best_fitness, p.evaluations
            );
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    });

    match algox.optimize(&mut problem) {
        Ok(output) => println!(
            "Eao -- Final best-fit: {:?}, Final best.sol: {:?}, Fobj.evaluations: {}, TIME :{:?}",
            output.best_fitness, output.best_genome, output.evaluations, output.elapsed
        ),
        Err(eror) => println!("Gsk exit with error : {}", eror),
    };
}

#[allow(dead_code)]
fn eao_sphere_parallel_test1() {
    eprintln!("--> Sphere - EAO - Parallel.");

    let stopping = Stopping::new(10, Some(3012), None);
    let enzyme_count = 30;
    let ec = 0.1;

    let config = EaoConfig::new(enzyme_count, stopping, ec, BoundaryHandling::Clamp);

    let mut problem = SumAbsFunction::new(10); // Sphere::new(10);
    if let Ok(para_evaluator) = Parallel::new(4) {
        let mut algox = Eao::new(config, para_evaluator).with_callback(|p| {
            if p.best_fitness > 1e-20 {
                eprintln!(
                    "Para. Eao -- iter: {}; best-fit: {:?}. Eval. {}",
                    p.iteration, p.best_fitness, p.evaluations
                );
                ControlFlow::Continue(())
            } else {
                ControlFlow::Break(())
            }
        });

        match algox.optimize(&mut problem) {
            Ok(output) => {
                let _ = output.write_summary_txt(std::io::stdout());
            }
            Err(eror) => println!("Gsk exit with error : {}", eror),
        };
    }
}

#[allow(dead_code)]
fn gsk_sphere_sequential_test1() {
    eprintln!("--> Sphere - GSK - Sequential.");

    let stopping = Stopping::new(100, None, None);
    let population_size = 50;
    let partition_size_p = 0.10;
    let kf = 0.5;
    let kr = 0.9;
    let k = 15.0;

    let config = GskConfig::new(
        population_size,
        stopping,
        BoundaryHandling::Reflect,
        partition_size_p,
        kf,
        kr,
        k,
    );

    let mut problem = Sphere::new(10); // SumAbsFunction::new(10);
    //
    let mut algox = Gsk::new(config, Sequential).with_callback(|p| {
        if p.best_fitness > 1e-15 {
            eprintln!(
                "Gsk -- iter: {}; best-fit: {:?}.",
                p.iteration, p.best_fitness
            );
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    });

    match algox.optimize(&mut problem) {
        Ok(output) => println!(
            "Gsk -- Final best-fit: {:?}, Final best.sol: {:?}, Fobj.evaluations: {}, TIME :{:?}",
            output.best_fitness, output.best_genome, output.evaluations, output.elapsed
        ),
        Err(eror) => println!("Gsk exit with error : {}", eror),
    };
}

#[allow(dead_code)]
fn gsk_cec11_f1_sequential_test1() {
    eprintln!("--> F1 (CEC 2011) - GSK - Sequential.");

    let stopping = Stopping::new(100, Some(1000), None);
    let population_size = 50;
    let partition_size_p = 0.10;
    let kf = 0.5;
    let kr = 0.9;
    let k = 10.0;

    let config = GskConfig::new(
        population_size,
        stopping,
        BoundaryHandling::RandomReinit,
        partition_size_p,
        kf,
        kr,
        k,
    );

    let mut problem = Cec11F1::new(); // SumAbsFunction::new(10);
    //
    let mut algox = Gsk::new(config, Sequential).with_callback(|p| {
        if p.best_fitness > 1e-7 {
            eprintln!(
                "Gsk -- iter: {}; best-fit: {:?}. evaluations: {}",
                p.iteration, p.best_fitness, p.evaluations,
            );

            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    });

    if let Ok(_res) = algox.optimize(&mut problem) {
        // eprintln!("Summary:");
        // res.write_summary_txt(std::io::stdout())
        //   .expect("Cannot dispaly optimization summary!");
    };
}

#[allow(dead_code)]
fn pso_sphere_sequential_test1() {
    eprintln!("--> Sphere - PSO - Sequential.");

    let config = PsoConfig {
        c1: 1.0,
        c2: 2.0,
        swarm_size: 50,
        stopping: Stopping::new(100, None, None),
        boundary: BoundaryHandling::Clamp,
    };

    let mut problem = Sphere::new(5);

    let mut algox = Pso::new(config, Sequential).with_callback(|p| {
        if p.best_fitness > 1e-15 {
            eprintln!("iter: {}; best-fit: {:.5}.", p.iteration, p.best_fitness);
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    });

    if let Ok(output) = algox.optimize(&mut problem) {
        println!(
            "Pso -- Final best-fit: {:?}, Final best.sol: {:?}, Fobj.evaluations: {}",
            output.best_fitness, output.best_genome, output.evaluations
        );
    }
}

#[allow(dead_code)]
fn pso_sphere_sequential_print_simple_test() {
    eprintln!("--> Sphere - PSO - Sequential. Test 2.");

    let config = PsoConfig {
        c1: 2.0,
        c2: 2.0,
        swarm_size: 10,
        stopping: Stopping::new(20, Some(288), None),
        boundary: BoundaryHandling::Clamp,
    };

    let mut problem = Sphere::new(4);

    let mut algox = Pso::new(config, Sequential).with_callback(print_simple());

    if let Ok(output) = algox.optimize(&mut problem) {
        println!(
            "Pso -- Final best-fit: {:?}, Final best.sol: {:?}, Fobj.evaluations: {}",
            output.best_fitness, output.best_genome, output.evaluations
        );
    }
}

#[allow(dead_code)]
fn pso_sphere_sequential_print_every_test() {
    eprintln!("--> Sphere - PSO - Sequential. Test 3.");

    let config = PsoConfig {
        c1: 2.0,
        c2: 2.0,
        swarm_size: 5,

        boundary: BoundaryHandling::Clamp,
        stopping: Stopping::default(),
    };

    let mut problem = Sphere::new(4);

    let mut algox = Pso::new(config, Sequential).with_callback(print_every(10));

    if let Ok(output) = algox.optimize(&mut problem) {
        println!(
            "Final best-fit: {:?}, Final best.sol: {:?}, Fobj.evaluations: {}",
            output.best_fitness, output.best_genome, output.evaluations
        );
        for (iter, fit) in output.history.iter().enumerate() {
            eprintln!("History => iter : {}, fit: {}", iter, fit);
        }
    }
}

#[allow(dead_code)]
fn pso_sphere_parallel_test1() -> Result<(), sefar2::prelude::Error> {
    eprintln!("--> Sphere - PSO - Parallel.");

    let config = PsoConfig {
        c1: 2.0,
        c2: 2.0,
        swarm_size: 20,
        stopping: Stopping::default().with_max_iterations(100),
        boundary: BoundaryHandling::Clamp,
    };

    let mut problem = Sphere::new(5);

    let mut algo = Pso::new(config, Parallel::new(2)?).with_callback(print_every(10));

    if let Ok(output) = algo.optimize(&mut problem) {
        println!(
            "best.sol : {:?}, best-fit : {:?} || {:?} threads were used.",
            output.best_genome,
            output.best_fitness,
            algo.evaluator().threads()
        );
    };
    Ok(())
}

#[allow(dead_code)]
fn pso_sphere_parallel_print_every() -> Result<(), sefar2::prelude::Error> {
    eprintln!("--> Sphere - PSO - Parallel with print_every");

    let config = PsoConfig {
        c1: 2.0,
        c2: 2.0,
        swarm_size: 20,

        boundary: BoundaryHandling::Clamp,
        stopping: Stopping::default(),
    };

    let mut problem = Sphere::new(5);

    let mut algo = Pso::new(config, Parallel::new(2)?).with_callback(print_every(10));

    if let Ok(output) = algo.optimize(&mut problem) {
        println!(
            "Final best.sol : {:?}, Final best-fit : {:?}, ObjFn. evaluations: {}, || {:?} threads were used.",
            output.best_genome,
            output.best_fitness,
            output.evaluations,
            algo.evaluator().threads()
        );
    };
    Ok(())
}

///
/// Print simple message on optimization progression.
///
#[allow(dead_code)]
fn print_simple() -> impl FnMut(&Progress<'_, [f64]>) -> ControlFlow<()> {
    move |p| {
        eprintln!("iter: {}; best-fit: {:.5}.", p.iteration, p.best_fitness);
        ControlFlow::Continue(())
    }
}

///
/// Print optimization progression every n iterations
///
#[allow(dead_code)]
fn print_every(n: usize) -> impl FnMut(&Progress<'_, [f64]>) -> ControlFlow<()> {
    move |p| {
        if n != 0 && p.iteration % n == 0 {
            eprintln!(
                "From callback -> iter: {}; best-fit: {:.5}.",
                p.iteration, p.best_fitness
            );
        }
        ControlFlow::Continue(())
    }
}
