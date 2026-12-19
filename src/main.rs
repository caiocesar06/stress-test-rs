use clap::Parser;
use std::path::PathBuf;

/// Teste de comentário na struct
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Solution
    #[arg(short, long = "sol", default_value = "sol.cpp")]
    solution: PathBuf,

    /// Brute
    #[arg(short, long, default_value = "brute.cpp")]
    brute: PathBuf,

    /// Generate
    #[arg(short, long = "gen", default_value = "gen.cpp")]
    generate: PathBuf,

    /// Tests
    #[arg(short, long, default_value_t = 1_000)]
    tests: u32,

    /// Keep Temp
    #[arg(short, long)]
    keep_temp: bool,
}

fn main() {
    let args = Args::parse();

    println!("{args:#?}");
}
