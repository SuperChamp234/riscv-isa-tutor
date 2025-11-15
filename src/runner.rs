use crate::exercise::{Exercise, ExerciseMode};
use crate::toolchain::Toolchain;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub struct Runner {
    toolchain: Toolchain,
    temp_dir: PathBuf,
}

impl Runner {
    pub fn new(toolchain: Toolchain) -> Self {
        let temp_dir = std::env::temp_dir().join("riscv-isa-tutor");
        fs::create_dir_all(&temp_dir).expect("Failed to create temp directory");
        
        Runner {
            toolchain,
            temp_dir,
        }
    }
    
    pub fn run_exercise(&self, exercise: &Exercise) -> Result<(), String> {
        // Compile the assembly file (silently for TUI)
        let binary_path = self.compile(exercise)?;
        
        // Run on spike (silently for TUI)
        let _output = self.run_on_spike(&binary_path)?;
        
        // Return success - TUI will handle display
        Ok(())
    }
    
    fn compile(&self, exercise: &Exercise) -> Result<PathBuf, String> {
        // Create safe filename from exercise name (replace / with -)
        let safe_name = exercise.name.replace("/", "-");
        let output_name = format!("{}.elf", safe_name);
        let output_path = self.temp_dir.join(&output_name);
        
        // Find the linker script
        let linker_script = PathBuf::from("helpers/link.ld");
        if !linker_script.exists() {
            return Err("Linker script 'helpers/link.ld' not found".to_string());
        }
        
        // Compile: riscv64-unknown-elf-gcc -march=rv32i -mabi=ilp32 -nostdlib -static -T link.ld -o output.elf input.s
        // Suppress output to avoid breaking TUI
        let output = Command::new(&self.toolchain.riscv_gcc)
            .arg("-march=rv32i")
            .arg("-mabi=ilp32")
            .arg("-nostdlib")
            .arg("-static")
            .arg("-T")
            .arg(&linker_script)
            .arg("-o")
            .arg(&output_path)
            .arg(&exercise.path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .output()
            .map_err(|e| format!("Failed to run compiler: {}", e))?;
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "Compilation failed:\n{}",
                stderr.lines().take(5).collect::<Vec<_>>().join("\n")
            ));
        }
        
        Ok(output_path)
    }
    
    fn run_on_spike(&self, binary_path: &PathBuf) -> Result<String, String> {
        // Create dump file path
        let dump_path = binary_path.with_extension("dump");
        
        // Run spike with a timeout to catch infinite loops
        // We'll use a simple approach: spawn the process and wait with timeout
        let mut child = Command::new(&self.toolchain.spike)
            .arg("--isa=rv32i")
            .arg("-l")
            .arg(binary_path)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn spike: {}", e))?;
        
        // Wait for up to 2 seconds
        let timeout = Duration::from_secs(2);
        let start = std::time::Instant::now();
        
        let output = loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    // Process finished
                    let mut stdout = Vec::new();
                    let mut stderr = Vec::new();
                    
                    if let Some(mut stdout_pipe) = child.stdout.take() {
                        std::io::Read::read_to_end(&mut stdout_pipe, &mut stdout).ok();
                    }
                    if let Some(mut stderr_pipe) = child.stderr.take() {
                        std::io::Read::read_to_end(&mut stderr_pipe, &mut stderr).ok();
                    }
                    
                    break (status, stdout, stderr, false);
                }
                Ok(None) => {
                    // Still running
                    if start.elapsed() > timeout {
                        // Timeout - kill the process
                        child.kill().ok();
                        child.wait().ok();
                        
                        let timeout_msg = "⚠ Spike timeout (2s) - likely infinite loop\n\
                                          Check your code for:\n\
                                          - Missing exit/tohost write\n\
                                          - Infinite jump (j 1b without tohost)\n\
                                          - Self-loop without termination".to_string();
                        
                        let mut dump_content = String::new();
                        dump_content.push_str("=== STDOUT ===\n");
                        dump_content.push_str("\n=== STDERR ===\n");
                        dump_content.push_str(&timeout_msg);
                        
                        fs::write(&dump_path, &dump_content)
                            .map_err(|e| format!("Failed to write dump: {}", e))?;
                        
                        return Err(timeout_msg);
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) => {
                    return Err(format!("Error waiting for spike: {}", e));
                }
            }
        };
        
        let (_status, stdout, stderr, _timed_out) = output;
        
        // Save stdout and stderr to dump file
        let mut dump_content = String::new();
        dump_content.push_str("=== STDOUT ===\n");
        dump_content.push_str(&String::from_utf8_lossy(&stdout));
        dump_content.push_str("\n=== STDERR ===\n");
        dump_content.push_str(&String::from_utf8_lossy(&stderr));
        
        fs::write(&dump_path, &dump_content)
            .map_err(|e| format!("Failed to write dump file: {}", e))?;
        
        // Spike returns 255 on normal exit via tohost
        let stdout_str = String::from_utf8_lossy(&stdout).to_string();
        Ok(stdout_str)
    }
}
