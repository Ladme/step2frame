use clap::Parser;
use groan_rs::{
    prelude::{ProgressPrinter, TrajMasterRead},
    system::System,
};

/// Utility for converting step number in XTC files to frame number.
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// GRO, PDB or TPR file describing the system's structure and topology.
    #[arg(short = 's', required = true)]
    structure_file: String,

    /// XTC file(s) to read.
    #[arg(short = 'f', num_args = 1.., value_delimiter = ' ', required = true)]
    trajectory_file: Vec<String>,

    /// Output XTC file with frame numbers instead of step numbers.
    #[arg(short = 'o', required = true)]
    output_file: String,
}

fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args = Args::parse();

    let mut system = System::from_file(&args.structure_file)?;

    system.xtc_writer_init(&args.output_file)?;

    for (i, frame) in system
        .xtc_cat_iter(&args.trajectory_file)?
        .print_progress(ProgressPrinter::default())
        .enumerate()
    {
        let frame = frame?;
        frame.set_simulation_step(i as u64 + 1);
        frame.traj_write_frame()?;
    }

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{}", e);
    }
}
