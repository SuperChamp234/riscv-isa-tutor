use std::process::Command;
use colored::*;

#[derive(Clone)]
pub struct Toolchain {
    pub riscv_gcc: String,
    pub spike: String,
}

impl Toolchain {
    pub fn check() -> Result<Self, String> {
        println!("{}", "Checking RISC-V toolchain...".cyan().bold());
        
        // Check for riscv64-unknown-elf-gcc
        let riscv_gcc = Self::find_command(&[
            "riscv64-unknown-elf-gcc",
            "riscv64-linux-gnu-gcc",
        ])?;
        
        println!("  {} Found RISC-V GCC: {}", "✓".green().bold(), riscv_gcc);
        
        // Check for spike
        let spike = Self::find_command(&["spike"])?;
        println!("  {} Found Spike: {}", "✓".green().bold(), spike);
        
        // Note: We're running bare-metal, so pk is not required
        
        println!("{}", "All tools found!".green().bold());
        
        Ok(Toolchain {
            riscv_gcc,
            spike,
        })
    }
    
    fn find_command(candidates: &[&str]) -> Result<String, String> {
        for cmd in candidates {
            // Try running the command with --version or --help
            if let Ok(output) = Command::new(cmd).arg("--version").output() {
                if output.status.success() {
                    return Ok(cmd.to_string());
                }
            }
            // Some tools might only support --help
            if let Ok(output) = Command::new(cmd).arg("--help").output() {
                if output.status.success() {
                    return Ok(cmd.to_string());
                }
            }
        }
        
        Err(format!(
            "Could not find any of: {}. Please install the RISC-V toolchain.",
            candidates.join(", ")
        ))
    }
}
