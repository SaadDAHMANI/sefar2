// export results

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use super::error::Error;
use super::result::SingleResult;

fn io_err(path: &Path, e: io::Error) -> Error {
    Error::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    }
}

impl SingleResult<Vec<f64>> {
    /// write `iteration,best_fitness`, one row per iteration (row 0 = initial population).
    pub fn write_history_csv<W: Write>(&self, mut w: W) -> io::Result<()> {
        writeln!(w, "algorithm   :, {}", self.algo_name)?;
        writeln!(w, "algo. config:, {}", self.algo_config)?;
        writeln!(w, "iteration,best_fitness")?;
        for (i, f) in self.history.iter().enumerate() {
            writeln!(w, "{i},{f}")?;
        }
        w.flush()
    }

    /// write `index,value`, one row per decision variable of the best solution.
    pub fn write_solution_csv<W: Write>(&self, mut w: W) -> io::Result<()> {
        writeln!(w, "index,value")?;
        for (j, x) in self.best_genome.iter().enumerate() {
            writeln!(w, "{j},{x}")?;
        }
        w.flush()
    }

    /// Human-readable summary.
    pub fn write_summary_txt<W: Write>(&self, mut w: W) -> io::Result<()> {
        writeln!(w, "algorithm    : {}", self.algo_name)?;
        writeln!(w, "algo. config : {}", self.algo_config)?;
        writeln!(w, "best fitness : {}", self.best_fitness)?;
        writeln!(w, "iterations   : {}", self.iterations)?;
        writeln!(w, "evaluations  : {}", self.evaluations)?;
        writeln!(w, "stop reason  : {:?}", self.stop_reason)?;
        writeln!(w, "elapsed (s)  : {:.6}", self.elapsed.as_secs_f64())?;
        writeln!(w, "Eval. mode   : {}", self.evaluation_mode)?;
        writeln!(w, "best genome  :")?;
        for (j, x) in self.best_genome.iter().enumerate() {
            writeln!(w, "  x[{j}] = {x}")?;
        }
        w.flush()
    }

    pub fn write_summary_history_txt<W: Write>(&self, mut w: W) -> io::Result<()> {
        // Save Summary:
        writeln!(w, "algorithm    : {}", self.algo_name)?;
        writeln!(w, "algo. config : {}", self.algo_config)?;
        writeln!(w, "best fitness : {}", self.best_fitness)?;
        writeln!(w, "iterations   : {}", self.iterations)?;
        writeln!(w, "evaluations  : {}", self.evaluations)?;
        writeln!(w, "stop reason  : {:?}", self.stop_reason)?;
        writeln!(w, "elapsed (s)  : {:.6}", self.elapsed.as_secs_f64())?;
        writeln!(w, "Eval. mode   : {}", self.evaluation_mode)?;
        writeln!(w, "best genome  :")?;
        for (j, x) in self.best_genome.iter().enumerate() {
            writeln!(w, "  x[{j}] = {x}")?;
        }
        //
        writeln!(w, "iteration,best_fitness")?;
        for (i, f) in self.history.iter().enumerate() {
            writeln!(w, "{i},{f}")?;
        }
        w.flush()
    }

    // Path-based wrappers
    pub fn save_history_csv(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let p = path.as_ref();
        let f = File::create(p).map_err(|e| io_err(p, e))?;
        self.write_history_csv(BufWriter::new(f))
            .map_err(|e| io_err(p, e))
    }

    pub fn save_summary_txt(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let p = path.as_ref();
        let f = File::create(p).map_err(|e| io_err(p, e))?;
        self.write_summary_txt(BufWriter::new(f))
            .map_err(|e| io_err(p, e))
    }

    pub fn save_summary_history_txt(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let p = path.as_ref();
        let f = File::create(p).map_err(|e| io_err(p, e))?;
        self.write_summary_history_txt(BufWriter::new(f))
            .map_err(|e| io_err(p, e))
    }

    pub fn write_runs_csv<W: Write>(runs: &[SingleResult<Vec<f64>>], mut w: W) -> io::Result<()> {
        writeln!(
            w,
            "run,best_fitness,iterations,evaluations,elapsed_s,stop_reason"
        )?;

        for (i, r) in runs.iter().enumerate() {
            writeln!(
                w,
                "{i},{},{},{},{:.6},{:?}",
                r.best_fitness,
                r.iterations,
                r.evaluations,
                r.elapsed.as_secs_f64(),
                r.stop_reason
            )?
        }

        w.flush()
    }
}
