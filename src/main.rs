use std::{fs::File, io::Read, os, path::PathBuf};

use clap::Parser;

use crate::problems::Problem;

mod problems;

#[derive(Parser, Debug)]
#[command(version)]
struct Args {
    /// Which AOC 2025 problem to run
    #[arg(value_enum)]
    problem: Problem,

    #[arg(value_name = "File")]
    input: PathBuf,
}

fn main() {
    let args = Args::parse();

    println!("Running problem {:?}", args.problem);
    let input = std::fs::read_to_string(args.input).unwrap();
    args.problem.solve(input);
}
