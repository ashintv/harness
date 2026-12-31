use colored::Colorize;
use std::io::{self, Write};
use termimad::{Alignment, MadSkin};


pub struct Cli {
    name: String,
    welcome: String,
}

impl Cli {
    pub fn new(name: &str, welcome: &str) -> Self {
        Self {
            name: name.to_string(),
            welcome: welcome.to_string(),
        }
    }

    pub fn greet(&self, instr: &[&str]) {
        println!("\n{} {}", ">".green().bold(), self.name.green().bold());
        println!("  {}", self.welcome.dimmed());
        for ins in instr {
            println!("  {} {}", "-".dimmed(), ins.dimmed());
        }
        println!();
    }

    pub fn info_msg(&self, msg: &str) {
        println!("\n{} {}", "ℹ".yellow().bold(), msg.yellow());
    }

    pub fn error_msg(&self, msg: &str) {
        println!("\n{} {}", "✗".red().bold(), msg.red());
    }

    // works easily with Box<dyn Tool>: cli.tool_msg(tool.name())
    pub fn tool_msg(&self, name: &str) {
        println!("  {} {}", "↳".dimmed(), format!("[{name}]").cyan());
    }

    // AI reply: normal color for clean reading
    pub fn assistant_msg(&self, msg: &str) {
        let mut skin = MadSkin::default();
        skin.headers[0].align = Alignment::Left;
        skin.paragraph.align = Alignment::Left;
        skin.code_block.align = Alignment::Left;
    
        // `None` = no forced terminal-width padding/wrapping
        println!("{}", skin.text(msg, None));
    }

    // User input: blue prompt
    pub fn read_input(&self) -> Option<String> {
        print!("{} ", "\x1B[5m>\x1B[0m".blue().bold());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        let bytes = io::stdin().read_line(&mut input).unwrap_or(0);
        if bytes == 0{
            return  None;
        }
        Some(input.trim().to_string())
    }

}
