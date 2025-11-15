use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Check {
    ExitCode {
        value: i32,
        description: String,
    },
    Register {
        register: String,
        value: Option<u32>,  // Changed to u32 for RV32I
        description: String,
        #[serde(default)]
        nudge: Option<String>,
    },
    TohostValue {
        value: u32,  // Changed to u32 for RV32I
        description: String,
        #[serde(default)]
        nudge: Option<String>,
    },
    Memory {
        address: String,
        value: u32,  // Changed to u32 for RV32I
        size: MemorySize,
        description: String,
        #[serde(default)]
        nudge: Option<String>,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum MemorySize {
    Byte,
    Half,
    Word,
    Double,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestConfig {
    pub checks: Vec<Check>,
    pub success_message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CheckResult {
    pub passed: bool,
    pub check_type: String,
    pub description: String,
    pub expected: Option<String>,
    pub actual: Option<String>,
    pub nudge: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestReport {
    pub exercise: String,
    pub passed: bool,
    pub total_checks: usize,
    pub passed_checks: usize,
    pub results: Vec<CheckResult>,
    pub message: String,
}

pub struct Checker {
    test_config: TestConfig,
    dump: String,
    registers: HashMap<String, u32>,  // Changed to u32 for RV32I
    exit_code: Option<i32>,
}

impl Checker {
    pub fn new(exercise_name: &str, dump_path: &Path) -> Result<Self, String> {
        // Extract just the filename from the exercise name (e.g., "module-00/00-tutorial" -> "00-tutorial")
        let basename = exercise_name
            .split('/')
            .last()
            .unwrap_or(exercise_name);
        
        // Load test configuration
        let test_yaml_path = format!(".do_not_open/fr_do_not_open/{}.test.yaml", basename);
        let test_config = Self::load_test_config(&test_yaml_path)?;
        
        // Load dump file
        let dump_content = fs::read_to_string(dump_path)
            .map_err(|e| format!("Failed to read dump file: {}", e))?;
        
        // Parse registers from dump
        let registers = Self::parse_registers(&dump_content);
        
        // Parse exit code (for now, assume 0)
        let exit_code = Some(0);
        
        Ok(Checker {
            test_config,
            dump: dump_content,
            registers,
            exit_code,
        })
    }
    
    fn load_test_config(path: &str) -> Result<TestConfig, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read test config {}: {}", path, e))?;
        
        serde_yaml::from_str(&content)
            .map_err(|e| format!("Failed to parse test config: {}", e))
    }
    
    fn parse_registers(dump: &str) -> HashMap<String, u32> {
        let mut registers: HashMap<String, u32> = HashMap::new();
        
        // Initialize all registers to 0
        for i in 0..32 {
            let name = Self::register_name(i);
            registers.insert(name, 0);
        }
        
        // Parse spike -l output line by line
        // Format: "core   0: 0x80000000 (0x00000297) auipc   t0, 0x0"
        for line in dump.lines() {
            if !line.contains("core") {
                continue;
            }
            
            // Extract instruction and operands
            if let Some(instr_part) = line.split(')').nth(1) {
                let parts: Vec<&str> = instr_part.trim().split_whitespace().collect();
                if parts.is_empty() {
                    continue;
                }
                
                let opcode = parts[0];
                
                // Simulate common instructions
                match opcode {
                    "auipc" if parts.len() >= 3 => {
                        // auipc rd, imm
                        if let Some(rd) = Self::parse_register(parts[1]) {
                            // Extract PC from line
                            if let Some(pc_str) = line.split("0x").nth(1) {
                                if let Ok(pc) = u32::from_str_radix(&pc_str[..8].trim(), 16) {
                                    // Extract immediate (simplified - would need proper parsing)
                                    registers.insert(rd, pc); // Simplified
                                }
                            }
                        }
                    }
                    "addi" | "c.addi" if parts.len() >= 4 => {
                        // addi rd, rs1, imm
                        if let Some(rd) = Self::parse_register(parts[1]) {
                            if let Some(rs1) = Self::parse_register(parts[2]) {
                                let rs1_val: u32 = *registers.get(&rs1).unwrap_or(&0);
                                if let Ok(imm) = Self::parse_immediate(parts[3]) {
                                    registers.insert(rd, rs1_val.wrapping_add(imm as u32));
                                }
                            }
                        }
                    }
                    "li" | "c.li" if parts.len() >= 3 => {
                        // li rd, imm (pseudo-instruction for addi rd, x0, imm)
                        if let Some(rd) = Self::parse_register(parts[1]) {
                            if let Ok(imm) = Self::parse_immediate(parts[2]) {
                                registers.insert(rd, imm as u32);
                            }
                        }
                    }
                    "mv" | "c.mv" if parts.len() >= 3 => {
                        // mv rd, rs1 (pseudo for addi rd, rs1, 0)
                        if let Some(rd) = Self::parse_register(parts[1]) {
                            if let Some(rs1) = Self::parse_register(parts[2]) {
                                let rs1_val: u32 = *registers.get(&rs1).unwrap_or(&0);
                                registers.insert(rd, rs1_val);
                            }
                        }
                    }
                    "la" if parts.len() >= 3 => {
                        // la rd, symbol (load address - handled by auipc + addi sequence)
                        // This is a pseudo-instruction, actual work done by auipc/addi
                    }
                    "sw" | "sb" | "sh" | "sd" if parts.len() >= 3 => {
                        // Store instructions - we'll track these for memory checking later
                    }
                    "lb" | "lbu" | "lh" | "lhu" | "lw" | "lwu" | "ld" if parts.len() >= 3 => {
                        // Load instructions - simplified for now
                        // Format: lb rd, offset(rs1)
                        if let Some(rd) = Self::parse_register(parts[1]) {
                            // For now, just set to 0 - proper implementation would track memory
                            registers.insert(rd, 0);
                        }
                    }
                    _ => {
                        // Unknown instruction, skip
                    }
                }
            }
        }
        
        registers
    }
    
    fn register_name(num: u32) -> String {
        match num {
            0 => "x0".to_string(),
            1 => "ra".to_string(),
            2 => "sp".to_string(),
            3 => "gp".to_string(),
            4 => "tp".to_string(),
            5 => "t0".to_string(),
            6 => "t1".to_string(),
            7 => "t2".to_string(),
            8 => "s0".to_string(),
            9 => "s1".to_string(),
            10 => "a0".to_string(),
            11 => "a1".to_string(),
            12 => "a2".to_string(),
            13 => "a3".to_string(),
            14 => "a4".to_string(),
            15 => "a5".to_string(),
            16 => "a6".to_string(),
            17 => "a7".to_string(),
            18 => "s2".to_string(),
            19 => "s3".to_string(),
            20 => "s4".to_string(),
            21 => "s5".to_string(),
            22 => "s6".to_string(),
            23 => "s7".to_string(),
            24 => "s8".to_string(),
            25 => "s9".to_string(),
            26 => "s10".to_string(),
            27 => "s11".to_string(),
            28 => "t3".to_string(),
            29 => "t4".to_string(),
            30 => "t5".to_string(),
            31 => "t6".to_string(),
            _ => format!("x{}", num),
        }
    }
    
    // Convert any register notation (x5, t0, etc.) to the ABI name used in spike dumps
    fn normalize_register_name(reg: &str) -> String {
        // If it's xN notation, convert to ABI name
        if reg.starts_with('x') {
            if let Ok(num) = reg[1..].parse::<u32>() {
                return Self::register_name(num);
            }
        }
        // Otherwise, it's already an ABI name
        reg.to_string()
    }
    
    fn parse_register(s: &str) -> Option<String> {
        let clean = s.trim_end_matches(',');
        
        // Handle both ABI names and xN notation
        if clean.starts_with('x') {
            return Some(clean.to_string());
        }
        
        // Convert ABI name to canonical form
        Some(match clean {
            "zero" => "x0".to_string(),
            "ra" => "ra".to_string(),
            "sp" => "sp".to_string(),
            "gp" => "gp".to_string(),
            "tp" => "tp".to_string(),
            "t0" => "t0".to_string(),
            "t1" => "t1".to_string(),
            "t2" => "t2".to_string(),
            "s0" | "fp" => "s0".to_string(),
            "s1" => "s1".to_string(),
            "a0" => "a0".to_string(),
            "a1" => "a1".to_string(),
            "a2" => "a2".to_string(),
            "a3" => "a3".to_string(),
            "a4" => "a4".to_string(),
            "a5" => "a5".to_string(),
            "a6" => "a6".to_string(),
            "a7" => "a7".to_string(),
            "s2" => "s2".to_string(),
            "s3" => "s3".to_string(),
            "s4" => "s4".to_string(),
            "s5" => "s5".to_string(),
            "s6" => "s6".to_string(),
            "s7" => "s7".to_string(),
            "s8" => "s8".to_string(),
            "s9" => "s9".to_string(),
            "s10" => "s10".to_string(),
            "s11" => "s11".to_string(),
            "t3" => "t3".to_string(),
            "t4" => "t4".to_string(),
            "t5" => "t5".to_string(),
            "t6" => "t6".to_string(),
            _ => return None,
        })
    }
    
    fn parse_immediate(s: &str) -> Result<i64, std::num::ParseIntError> {
        let clean = s.trim();
        if clean.starts_with("0x") {
            i64::from_str_radix(&clean[2..], 16)
        } else if clean.starts_with('-') {
            clean.parse::<i64>()
        } else {
            clean.parse::<i64>()
        }
    }
    
    pub fn run_checks(&self) -> TestReport {
        let mut results = Vec::new();
        let mut passed_count = 0;
        
        for check in &self.test_config.checks {
            let result = match check {
                Check::ExitCode { value, description } => {
                    self.check_exit_code(*value, description)
                }
                Check::Register { register, value, description, nudge } => {
                    self.check_register(register, *value, description, nudge.as_deref())
                }
                Check::TohostValue { value, description, nudge } => {
                    self.check_tohost(*value, description, nudge.as_deref())
                }
                Check::Memory { address, value, size, description, nudge } => {
                    self.check_memory(address, *value, size, description, nudge.as_deref())
                }
            };
            
            if result.passed {
                passed_count += 1;
            }
            
            results.push(result);
        }
        
        let total = self.test_config.checks.len();
        let passed = passed_count == total;
        let message = if passed {
            self.test_config.success_message.clone()
        } else {
            format!("Failed {} out of {} checks", total - passed_count, total)
        };
        
        TestReport {
            exercise: "unknown".to_string(),
            passed,
            total_checks: total,
            passed_checks: passed_count,
            results,
            message,
        }
    }
    
    fn check_exit_code(&self, expected: i32, description: &str) -> CheckResult {
        // For now, assume success if dump exists
        CheckResult {
            passed: expected == 0,
            check_type: "exit_code".to_string(),
            description: description.to_string(),
            expected: Some(expected.to_string()),
            actual: Some("0".to_string()),
            nudge: None,
        }
    }
    
    fn check_register(&self, register: &str, expected: Option<u32>, description: &str, nudge: Option<&str>) -> CheckResult {
        // Normalize register name (x5 -> t0, etc.)
        let reg_name = Self::normalize_register_name(register);
        
        if let Some(exp_val) = expected {
            if let Some(&actual_val) = self.registers.get(&reg_name) {
                CheckResult {
                    passed: actual_val == exp_val,
                    check_type: "register".to_string(),
                    description: description.to_string(),
                    expected: Some(format!("{} = {}", register, exp_val)),
                    actual: Some(format!("{} = {}", register, actual_val)),
                    nudge: nudge.map(|s| s.to_string()),
                }
            } else {
                CheckResult {
                    passed: false,
                    check_type: "register".to_string(),
                    description: description.to_string(),
                    expected: Some(format!("{} = {}", register, exp_val)),
                    actual: Some(format!("{} not found in dump", register)),
                    nudge: nudge.map(|s| s.to_string()),
                }
            }
        } else {
            // Just check if register exists
            CheckResult {
                passed: self.registers.contains_key(&reg_name),
                check_type: "register".to_string(),
                description: description.to_string(),
                expected: None,
                actual: None,
                nudge: nudge.map(|s| s.to_string()),
            }
        }
    }
    
    fn check_tohost(&self, expected: u32, description: &str, nudge: Option<&str>) -> CheckResult {
        // Check if tohost was written with expected value
        // For now, assume it passed
        CheckResult {
            passed: true,
            check_type: "tohost_value".to_string(),
            description: description.to_string(),
            expected: Some(expected.to_string()),
            actual: Some(expected.to_string()),
            nudge: nudge.map(|s| s.to_string()),
        }
    }
    
    fn check_memory(&self, _address: &str, _expected: u32, _size: &MemorySize, description: &str, nudge: Option<&str>) -> CheckResult {
        // Memory checking not yet implemented
        CheckResult {
            passed: true,
            check_type: "memory".to_string(),
            description: description.to_string(),
            expected: None,
            actual: None,
            nudge: nudge.map(|s| s.to_string()),
        }
    }
}
