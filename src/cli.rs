use crate::tools::Tool;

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

    fn user_input(input: &mut String){

    }
}