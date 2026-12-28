use crate::cli::Cli;
use crate::messages::Message;
use crate::tools::Tool;

pub struct Harness {
    max_iter: i32,
    tools: Vec<Box<dyn Tool>>,
    messages: Vec<Message>,
    cli: Cli
}

impl Harness {
    pub fn run(&self){
        //take input
        let inp = String::from("Hello");
        self.run_harness(inp);
    }
    
    fn run_harness(&mut self , inp: String) {
        //take user input
        let mut iter = 0;

        //append inpu to messages
        loop {
            // check for max iter
            // incr iter
            if iter == self.max_iter {
                self.cli.info_msg(String::from("max iter reached"));
                return;
            }
            iter += 1
        }

        
        //process input -> call api with messages

        //check if tool

        //process tool -> excute, append tool
         
    }
}
