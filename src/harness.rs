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
    pub fn run(&mut self){
        //take input
        let user = self.cli.read_input();
        self._run_harness(user);
       
    }
    
    fn _run_harness(&mut self , inp: String) {
    
        let mut iter = 0;

        //append inpu to messages
        loop {
            // turn/iter check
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
