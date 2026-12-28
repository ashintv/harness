use crate::tools::Tool;

pub struct Cli{
    name: String,
    welcome: String,
}

impl Cli{
    fn Greet(&self , instr :Vec<String>){
        println!("> {}",self.name);
        println!("  {}", self.welcome);
        for ins in instr{
            println!("\t-{ins}")
        }
    }

    //TODO: implement show params too here
    fn tool_msg<T: Tool>(t: T){
        println!("\t↳ [{}] -> ", t.name());
    }

    fn assistant_msg(){
        
    }

    fn user_input(input: &mut String){

    }
}