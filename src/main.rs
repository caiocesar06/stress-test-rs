use clap::Parser;
use std::path::PathBuf;

/// Ferramenta de validação de soluções algorítmicas
#[derive(Debug, Parser)]
#[command(name = "stress", version, about, long_about = None)]
struct Args {
    /// Caminho para o arquivo da solução
    #[arg(short, long = "sol", default_value = "sol.cpp")]
    solution: PathBuf,

    /// Caminho para o arquivo da força bruta
    #[arg(short, long, default_value = "brute.cpp")]
    brute: PathBuf,

    /// Caminho para o arquivo do gerador de testes
    #[arg(short, long = "gen", default_value = "gen.cpp")]
    generate: PathBuf,

    /// Quantidade de testes a serem feitos
    #[arg(short, long, default_value_t = 1_000)]
    tests: u32,

    /// Mantém os arquivos temporários após a execução
    #[arg(short, long)]
    keep_temp: bool,
}

fn main() {
    let args = Args::parse();

    println!("{args:#?}");
}
