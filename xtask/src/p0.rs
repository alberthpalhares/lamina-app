//! Fixtures, sumarização e comparação das medições de desempenho P0.

use std::path::Path;

mod compare;
mod fixtures;

#[cfg(test)]
#[path = "p0/tests.rs"]
mod tests;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Summary {
    min: u64,
    median: u64,
    max: u64,
}

#[cfg(test)]
fn summarize(mut samples: [u64; 3]) -> Summary {
    samples.sort_unstable();
    Summary {
        min: samples[0],
        median: samples[1],
        max: samples[2],
    }
}

pub fn run(args: &[String]) -> bool {
    match args {
        [command, first, second] if command == "comparar" => {
            match compare::compare_files(Path::new(first), Path::new(second)) {
                Ok(comparison) => {
                    compare::print_comparison(&comparison);
                    true
                }
                Err(error) => {
                    eprintln!("  ✘ comparação: {error}");
                    false
                }
            }
        }
        [command, folder] if command == "fixtures" => {
            match fixtures::create_fixtures(Path::new(folder)) {
                Ok(()) => {
                    println!("  fixtures P0 criadas em {folder}");
                    true
                }
                Err(error) => {
                    eprintln!("  ✘ fixtures P0: {error}");
                    false
                }
            }
        }
        _ => {
            eprintln!("uso: cargo xtask p0 <comparar <base> <candidato> | fixtures <pasta-vazia>>");
            false
        }
    }
}
