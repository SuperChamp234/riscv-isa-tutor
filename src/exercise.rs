use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use colored::*;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Exercise {
    pub name: String,
    pub path: PathBuf,
    pub mode: ExerciseMode,
    pub hint: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ExerciseMode {
    /// Exercise should compile and run successfully
    Run,
    /// Exercise should compile and produce specific output
    Test,
}

impl Exercise {
    pub fn new(name: String, path: PathBuf, mode: ExerciseMode, hint: String) -> Self {
        Exercise {
            name,
            path,
            mode,
            hint,
        }
    }
    
    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read exercise file: {}", e))?;
        
        // Parse metadata from comments at the top of the file
        let (name, mode, hint) = Self::parse_metadata(&content)?;
        
        Ok(Exercise::new(
            name,
            path.to_path_buf(),
            mode,
            hint,
        ))
    }
    
    pub fn is_done(&self) -> bool {
        // Check if exercise file contains "# I AM NOT DONE"
        if let Ok(content) = fs::read_to_string(&self.path) {
            !content.lines().any(|line| line.trim() == "# I AM NOT DONE")
        } else {
            false
        }
    }
    
    fn parse_metadata(content: &str) -> Result<(String, ExerciseMode, String), String> {
        let mut name = String::new();
        let mut mode = ExerciseMode::Run;
        let mut hint = String::new();
        
        for line in content.lines() {
            let line = line.trim();
            if !line.starts_with('#') && !line.starts_with("//") {
                break;
            }
            
            let line = line.trim_start_matches('#').trim_start_matches("//").trim();
            
            if let Some(n) = line.strip_prefix("NAME:") {
                name = n.trim().to_string();
            } else if let Some(m) = line.strip_prefix("MODE:") {
                mode = match m.trim().to_lowercase().as_str() {
                    "run" => ExerciseMode::Run,
                    "test" => ExerciseMode::Test,
                    _ => ExerciseMode::Run,
                };
            } else if let Some(h) = line.strip_prefix("HINT:") {
                hint = h.trim().to_string();
            }
        }
        
        if name.is_empty() {
            return Err("Exercise missing NAME metadata".to_string());
        }
        
        Ok((name, mode, hint))
    }
    
    pub fn display_hint(&self) {
        println!("\n{}", "Hint:".yellow().bold());
        println!("{}", self.hint);
    }
}

pub fn load_exercises(exercises_dir: &Path) -> Result<Vec<Exercise>, String> {
    let mut exercises = Vec::new();
    
    // Find all .s files in exercises directory
    let pattern = exercises_dir.join("**/*.s").to_string_lossy().to_string();
    
    for entry in glob::glob(&pattern).map_err(|e| format!("Failed to read glob pattern: {}", e))? {
        match entry {
            Ok(path) => {
                match Exercise::load_from_file(&path) {
                    Ok(ex) => exercises.push(ex),
                    Err(e) => eprintln!("Warning: Failed to load {}: {}", path.display(), e),
                }
            }
            Err(e) => eprintln!("Warning: {}", e),
        }
    }
    
    // Sort exercises by name
    exercises.sort_by(|a, b| a.name.cmp(&b.name));
    
    Ok(exercises)
}
