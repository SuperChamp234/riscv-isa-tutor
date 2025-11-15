mod exercise;
mod runner;
mod toolchain;
mod checker;
mod tui;

use colored::*;
use exercise::{load_exercises, Exercise};
use runner::Runner;
use std::env;
use std::path::PathBuf;
use toolchain::Toolchain;
use tui::App;

fn main() {
    println!("{}", "🎓 RISC-V ISA Tutor".bright_cyan().bold());
    println!("{}", "====================".bright_cyan());
    println!();

    // Check toolchain
    let toolchain = match Toolchain::check() {
        Ok(tc) => tc,
        Err(e) => {
            eprintln!("{} {}", "✗".red().bold(), e.red());
            eprintln!("\n{}", "Installation instructions:".yellow().bold());
            eprintln!("  1. Install RISC-V GNU Toolchain:");
            eprintln!("     https://github.com/riscv-collab/riscv-gnu-toolchain");
            eprintln!("  2. Install Spike (RISC-V ISA Simulator):");
            eprintln!("     https://github.com/riscv-software-src/riscv-isa-sim");
            std::process::exit(1);
        }
    };

    println!();

    // Load exercises
    let exercises_dir = PathBuf::from("exercises");
    let exercises = match load_exercises(&exercises_dir) {
        Ok(ex) => ex,
        Err(e) => {
            eprintln!("{} Failed to load exercises: {}", "✗".red().bold(), e);
            std::process::exit(1);
        }
    };

    if exercises.is_empty() {
        eprintln!("{} No exercises found in {}", 
            "✗".red().bold(), 
            exercises_dir.display()
        );
        std::process::exit(1);
    }

    // Check if user wants to run a specific exercise
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 {
        match args[1].as_str() {
            "start" => {
                // Launch TUI
                let mut app = App::new(exercises, toolchain);
                if let Err(e) = app.run() {
                    eprintln!("{} TUI error: {}", "✗".red().bold(), e);
                    std::process::exit(1);
                }
            }
            exercise_name => {
                run_specific_exercise(&exercises, exercise_name, &toolchain);
            }
        }
    } else {
        println!("Usage:");
        println!("  {} start              - Launch interactive TUI", "rvt".cyan());
        println!("  {} <exercise-name>    - Run specific exercise", "rvt".cyan());
        println!();
        println!("Available exercises:");
        for ex in &exercises {
            let status = if ex.is_done() { "✓" } else { " " };
            println!("  [{}] {}", status, ex.name);
        }
    }
}

fn run_specific_exercise(exercises: &[Exercise], name: &str, toolchain: &Toolchain) {
    let exercise = exercises.iter().find(|e| e.name == name);
    
    match exercise {
        Some(ex) => {
            let runner = Runner::new(toolchain.clone());
            match runner.run_exercise(ex) {
                Ok(_) => {
                    println!("\n{}", "🎉 Success!".green().bold());
                }
                Err(e) => {
                    eprintln!("\n{} {}", "✗".red().bold(), e.red());
                    ex.display_hint();
                    std::process::exit(1);
                }
            }
        }
        None => {
            eprintln!("{} Exercise '{}' not found", "✗".red().bold(), name);
            println!("\nAvailable exercises:");
            for ex in exercises {
                println!("  - {}", ex.name);
            }
            std::process::exit(1);
        }
    }
}

fn run_all_exercises(exercises: &[Exercise], toolchain: &Toolchain) {
    println!("{} Found {} exercises\n", "→".blue(), exercises.len());
    
    let runner = Runner::new(toolchain.clone());
    let mut failed = Vec::new();
    
    for exercise in exercises {
        match runner.run_exercise(exercise) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("{} {}", "✗".red().bold(), e.red());
                failed.push(exercise.clone());
            }
        }
    }
    
    println!();
    
    if failed.is_empty() {
        println!("{}", "🎉 All exercises completed successfully!".green().bold());
    } else {
        println!("{} {} exercise(s) failed:", "✗".red().bold(), failed.len());
        for ex in &failed {
            println!("  - {}", ex.name);
        }
        println!("\n{}", "Run with exercise name for hints:".yellow());
        println!("  cargo run -- {}", failed[0].name);
        std::process::exit(1);
    }
}

