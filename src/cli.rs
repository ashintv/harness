use crate::tools::Tool;
use std::io::{self, Write};

pub struct Cli{
    name: String,
    welcome: String,
}

impl Cli{
    pub fn greet(&self , instr :Vec<String>){
        println!("> {}",self.name);
        println!("  {}", self.welcome);
        for ins in instr{
            println!("\t-{ins}")
        }
    }
    // statement for showing user max iter erros and more
    pub fn info_msg(&self, msg: String){
        println!("\n{}", msg)
    }
    //TODO: implement show params too here
    pub fn tool_msg<T: Tool>(t: T){
        println!("\t↳ [{}] -> ", t.name());
    }

    pub fn assistant_msg(){
        
    }

    pub fn read_input(&self)-> String{
          print!("\x1B[5m>\x1B[0m ");
           io::stdout().flush().unwrap();
           
           let mut input = String::new();
           io::stdin().read_line(&mut input).unwrap();
           return  input.trim().to_string();
    }
}