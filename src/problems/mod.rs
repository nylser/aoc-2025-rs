use clap::ValueEnum;

mod problem_1;
mod problem_2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Problem {
    Problem1,
    Problem2,
}

impl Problem {
    pub fn solve(&self, input: String) {
        match self {
            Self::Problem1 => problem_1::solve(input),
            Self::Problem2 => problem_2::solve(input),
        }
    }
}
