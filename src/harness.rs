use crate::tools::Tool;
use crate::messages::Message;

pub struct Harness{
    max_iter: i32,
    tools: Vec<Box<dyn Tool>>,
    messages:Vec<Message>
}

impl Harness{
    pub fn run_harness(){
        
    }
}
