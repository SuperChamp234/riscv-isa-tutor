use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame, Terminal,
};
use std::io;

use crate::exercise::Exercise;
use crate::runner::Runner;
use crate::checker::Checker;
use crate::toolchain::Toolchain;

pub struct App {
    // Exercise state
    exercises: Vec<Exercise>,
    current_index: usize,
    
    // UI state
    input: String,
    message: Vec<String>,
    dump_content: String,
    registers: Vec<(String, u32)>,
    
    // Scroll state
    message_scroll: u16,
    dump_scroll: u16,
    
    // Components
    runner: Runner,
    
    // Control
    should_quit: bool,
}

impl App {
    pub fn new(exercises: Vec<Exercise>, toolchain: Toolchain) -> Self {
        let runner = Runner::new(toolchain);
        
        // Find first not-done exercise
        let mut current_index = 0;
        for (i, ex) in exercises.iter().enumerate() {
            if !ex.is_done() {
                current_index = i;
                break;
            }
        }
        
        App {
            exercises,
            current_index,
            input: String::new(),
            message: vec!["Welcome to RISC-V ISA Tutor!".to_string()],
            dump_content: String::new(),
            registers: Vec::new(),
            message_scroll: 0,
            dump_scroll: 0,
            runner,
            should_quit: false,
        }
    }
    
    pub fn run(&mut self) -> io::Result<()> {
        // Setup terminal
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;
        
        // Initial message
        self.add_message("Type 'r' to run, 'c' to check, 'hint' for hints, 'q' to quit");
        self.show_current_exercise();
        
        // Main loop
        while !self.should_quit {
            terminal.draw(|f| self.ui(f))?;
            self.handle_events()?;
        }
        
        // Restore terminal
        disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        terminal.show_cursor()?;
        
        Ok(())
    }
    
    fn ui(&self, f: &mut Frame) {
        // Split screen: left (prompt/messages) and right (dump/registers)
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(f.area());
        
        // Left pane: messages and input
        let left_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(3), Constraint::Length(3)])
            .split(chunks[0]);
        
        // Messages area
        self.render_messages(f, left_chunks[0]);
        
        // Input area
        self.render_input(f, left_chunks[1]);
        
        // Right pane: dump and registers
        let right_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
            .split(chunks[1]);
        
        // Dump area
        self.render_dump(f, right_chunks[0]);
        
        // Registers area
        self.render_registers(f, right_chunks[1]);
    }
    
    fn render_messages(&self, f: &mut Frame, area: Rect) {
        let messages: Vec<Line> = self.message.iter()
            .map(|m| Line::from(m.clone()))
            .collect();
        
        let block = Block::default()
            .title(" Messages (↑↓ to scroll) ")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Cyan));
        
        let paragraph = Paragraph::new(messages)
            .block(block)
            .wrap(Wrap { trim: true })
            .scroll((self.message_scroll, 0));
        
        f.render_widget(paragraph, area);
    }
    
    fn render_input(&self, f: &mut Frame, area: Rect) {
        let input_text = format!("> {}", self.input);
        
        let block = Block::default()
            .title(" Command ")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Green));
        
        let paragraph = Paragraph::new(input_text)
            .block(block);
        
        f.render_widget(paragraph, area);
    }
    
    fn render_dump(&self, f: &mut Frame, area: Rect) {
        let title = if self.dump_content.is_empty() {
            " Spike Dump (run 'r' to execute) "
        } else {
            " Spike Dump (PgUp/PgDn to scroll) "
        };
        
        let block = Block::default()
            .title(title)
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Yellow));
        
        let lines: Vec<Line> = self.dump_content
            .lines()
            .map(|line| Line::from(line.to_string()))
            .collect();
        
        let paragraph = Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((self.dump_scroll, 0));
        
        f.render_widget(paragraph, area);
    }
    
    fn render_registers(&self, f: &mut Frame, area: Rect) {
        let block = Block::default()
            .title(" Registers ")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Magenta));
        
        if self.registers.is_empty() {
            let paragraph = Paragraph::new("No register data yet")
                .block(block);
            f.render_widget(paragraph, area);
        } else {
            // Show registers in columns
            let mut lines = Vec::new();
            let mut current_line = Vec::new();
            
            for (i, (name, value)) in self.registers.iter().enumerate() {
                let reg_text = format!("{:4} = 0x{:08x}", name, value);
                current_line.push(Span::raw(reg_text));
                current_line.push(Span::raw("  "));
                
                // 4 registers per line
                if (i + 1) % 4 == 0 {
                    lines.push(Line::from(current_line.clone()));
                    current_line.clear();
                }
            }
            
            if !current_line.is_empty() {
                lines.push(Line::from(current_line));
            }
            
            let paragraph = Paragraph::new(lines)
                .block(block);
            f.render_widget(paragraph, area);
        }
    }
    
    fn handle_events(&mut self) -> io::Result<()> {
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                self.handle_key_event(key);
            }
        }
        Ok(())
    }
    
    fn handle_key_event(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c) => {
                self.input.push(c);
            }
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Enter => {
                let command = self.input.clone();
                self.input.clear();
                self.execute_command(&command);
            }
            KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Up => {
                // Scroll messages up
                self.message_scroll = self.message_scroll.saturating_sub(1);
            }
            KeyCode::Down => {
                // Scroll messages down
                self.message_scroll = self.message_scroll.saturating_add(1);
            }
            KeyCode::PageUp => {
                // Scroll dump up
                self.dump_scroll = self.dump_scroll.saturating_sub(10);
            }
            KeyCode::PageDown => {
                // Scroll dump down
                self.dump_scroll = self.dump_scroll.saturating_add(10);
            }
            _ => {}
        }
    }
    
    fn execute_command(&mut self, cmd: &str) {
        let cmd = cmd.trim();
        
        match cmd {
            "q" | "quit" => {
                self.should_quit = true;
            }
            "r" | "run" => {
                self.run_current_exercise();
            }
            "c" | "check" => {
                self.check_current_exercise();
            }
            "hint" => {
                self.show_hint(1);
            }
            "hint solution" => {
                self.show_hint(999);
            }
            "next" => {
                self.next_exercise();
            }
            "status" => {
                self.show_status();
            }
            "open" => {
                self.open_editor();
            }
            "" => {
                // Empty command, do nothing
            }
            _ => {
                self.add_message(&format!("Unknown command: {}", cmd));
            }
        }
    }
    
    fn run_current_exercise(&mut self) {
        let current_index = self.current_index;
        if current_index >= self.exercises.len() {
            return;
        }
        
        let exercise_name = self.exercises[current_index].name.clone();
        self.add_message(&format!("Running {}... (please wait)", exercise_name));
        
        // Reset scroll positions to show latest output
        self.dump_scroll = 0;
        
        // Note: This will block the UI briefly while compiling and running
        let result = self.runner.run_exercise(&self.exercises[current_index]);
        
        match result {
            Ok(_) => {
                self.add_message("✓ Execution completed");
                self.load_dump(&self.exercises[current_index].clone());
            }
            Err(e) => {
                self.add_message(&format!("✗ Error: {}", e));
            }
        }
    }
    
    fn check_current_exercise(&mut self) {
        let current_index = self.current_index;
        if current_index >= self.exercises.len() {
            return;
        }
        
        let exercise_name = self.exercises[current_index].name.clone();
        
        self.add_message(&format!("Checking {}...", exercise_name));
        
        // Build dump path
        let dump_path = std::env::temp_dir()
            .join("riscv-isa-tutor")
            .join(format!("{}.dump", exercise_name.replace("/", "-")));
        
        if !dump_path.exists() {
            self.add_message("✗ No dump file found. Run the exercise first with 'r'");
            return;
        }
        
        // Run checker
        match Checker::new(&exercise_name, &dump_path) {
            Ok(checker) => {
                let report = checker.run_checks();
                
                if report.passed {
                    self.add_message(&format!("✓ All checks passed!"));
                    if !report.message.is_empty() {
                        self.add_message(&report.message);
                    }
                    self.add_message("");
                    self.add_message("Remove '# I AM NOT DONE' to proceed to next exercise");
                } else {
                    let failed = report.total_checks - report.passed_checks;
                    self.add_message(&format!("✗ {} of {} checks failed", failed, report.total_checks));
                    for result in &report.results {
                        if !result.passed {
                            self.add_message(&format!("  - {}", result.description));
                            if let Some(nudge) = &result.nudge {
                                self.add_message(&format!("    💡 {}", nudge));
                            }
                        }
                    }
                }
            }
            Err(e) => {
                self.add_message(&format!("✗ Checker error: {}", e));
            }
        }
    }
    
    fn show_hint(&mut self, _level: usize) {
        self.add_message("Hint system not yet implemented");
    }
    
    fn next_exercise(&mut self) {
        let current_index = self.current_index;
        if current_index >= self.exercises.len() {
            return;
        }
        
        if self.exercises[current_index].is_done() {
            if current_index + 1 < self.exercises.len() {
                self.current_index += 1;
                self.show_current_exercise();
            } else {
                self.add_message("✓ You've completed all exercises!");
            }
        } else {
            self.add_message("Remove '# I AM NOT DONE' from current exercise first");
        }
    }
    
    fn show_status(&mut self) {
        let total = self.exercises.len();
        let done = self.exercises.iter().filter(|e| e.is_done()).count();
        self.add_message(&format!("Progress: {}/{} exercises completed", done, total));
    }
    
    fn open_editor(&mut self) {
        let current_index = self.current_index;
        if current_index < self.exercises.len() {
            let path = self.exercises[current_index].path.display().to_string();
            self.add_message(&format!("Opening {} in $EDITOR...", path));
            // TODO: Actually open editor
        }
    }
    
    fn show_current_exercise(&mut self) {
        let current_index = self.current_index;
        if current_index >= self.exercises.len() {
            self.add_message("✓ All exercises completed!");
            return;
        }
        
        let name = self.exercises[current_index].name.clone();
        let mode = self.exercises[current_index].mode.clone();
        let is_done = self.exercises[current_index].is_done();
        
        self.add_message("");
        self.add_message(&format!("=== Exercise {}: {} ===", current_index + 1, name));
        self.add_message(&format!("Mode: {:?}", mode));
        
        if is_done {
            self.add_message("✓ Already completed! Type 'next' to move on.");
        } else {
            self.add_message("📝 Remove '# I AM NOT DONE' when finished to proceed");
        }
    }
    
    fn load_dump(&mut self, exercise: &Exercise) {
        let dump_path = std::env::temp_dir()
            .join("riscv-isa-tutor")
            .join(format!("{}.dump", exercise.name.replace("/", "-")));
        
        if let Ok(content) = std::fs::read_to_string(&dump_path) {
            // Parse stderr for instruction trace
            if let Some(stderr_start) = content.find("=== STDERR ===") {
                let stderr = &content[stderr_start + 15..];
                self.dump_content = stderr.to_string();
                
                // Parse registers
                self.registers = self.parse_registers_from_dump(stderr);
            }
        }
    }
    
    fn parse_registers_from_dump(&self, dump: &str) -> Vec<(String, u32)> {
        use std::collections::HashMap;
        
        let mut registers: HashMap<String, u32> = HashMap::new();
        
        // Initialize all registers to 0
        for i in 0..32 {
            let name = self.register_name(i);
            registers.insert(name, 0);
        }
        
        // Parse instructions and track register writes
        for line in dump.lines() {
            if !line.contains("core") {
                continue;
            }
            
            if let Some(instr_part) = line.split(')').nth(1) {
                let parts: Vec<&str> = instr_part.trim().split_whitespace().collect();
                if parts.is_empty() {
                    continue;
                }
                
                let opcode = parts[0];
                
                match opcode {
                    "li" if parts.len() >= 3 => {
                        let rd = parts[1].trim_end_matches(',');
                        if let Ok(imm) = parts[2].parse::<i32>() {
                            registers.insert(rd.to_string(), imm as u32);
                        }
                    }
                    "addi" if parts.len() >= 4 => {
                        let rd = parts[1].trim_end_matches(',');
                        let rs1 = parts[2].trim_end_matches(',');
                        if let Ok(imm) = parts[3].parse::<i32>() {
                            let rs1_val = *registers.get(rs1).unwrap_or(&0);
                            registers.insert(rd.to_string(), rs1_val.wrapping_add(imm as u32));
                        }
                    }
                    "mv" if parts.len() >= 3 => {
                        let rd = parts[1].trim_end_matches(',');
                        let rs1 = parts[2].trim_end_matches(',');
                        let val = *registers.get(rs1).unwrap_or(&0);
                        registers.insert(rd.to_string(), val);
                    }
                    _ => {}
                }
            }
        }
        
        // Convert to sorted vec (show important registers first)
        let mut result: Vec<(String, u32)> = registers.into_iter().collect();
        result.sort_by(|a, b| {
            let order = |name: &str| -> usize {
                if name.starts_with('a') { 0 }
                else if name.starts_with('t') { 1 }
                else if name.starts_with('s') { 2 }
                else { 3 }
            };
            order(&a.0).cmp(&order(&b.0))
        });
        
        result
    }
    
    fn register_name(&self, num: u32) -> String {
        match num {
            0 => "x0", 1 => "ra", 2 => "sp", 3 => "gp", 4 => "tp",
            5 => "t0", 6 => "t1", 7 => "t2", 8 => "s0", 9 => "s1",
            10 => "a0", 11 => "a1", 12 => "a2", 13 => "a3", 14 => "a4",
            15 => "a5", 16 => "a6", 17 => "a7", 18 => "s2", 19 => "s3",
            20 => "s4", 21 => "s5", 22 => "s6", 23 => "s7", 24 => "s8",
            25 => "s9", 26 => "s10", 27 => "s11", 28 => "t3", 29 => "t4",
            30 => "t5", 31 => "t6", _ => return format!("x{}", num),
        }.to_string()
    }
    
    fn add_message(&mut self, msg: &str) {
        self.message.push(msg.to_string());
        
        // Keep only last 100 messages
        if self.message.len() > 100 {
            self.message.remove(0);
        }
    }
}
