use crate::cli::{self, Cli};
use crate::config::Config;
use crate::messages::Role::User;
use crate::messages::{Message, Role, ToolCall};
use crate::provider::{self, Provider};
use crate::tools::Tool;

pub struct Harness {
    max_iter: i32,
    tools: Vec<Box<dyn Tool>>,
    messages: Vec<Message>,
    cli: Cli,
    provider: Box<dyn Provider>,
}

impl Harness {
    pub fn new(cfg: Config) -> Self {
        let llm = provider::OpenAi::new(cfg.model, cfg.base_url, cfg.api_key);
        let cli = cli::Cli::new("Rusk", "Your ai assistant");
        cli.greet(&["Type a message to chat", "Type 'exit' to quit"]);
        Harness { 
            max_iter:100,
            tools: vec![],
            messages: vec![], 
            cli: cli, 
            provider: Box::new(llm)
        }
    }
    
    pub fn run(&mut self) {
        //take input
        loop {
            let user = self.cli.read_input();
            self.messages.push(Message {
                role: Role::User,
                content: user,
            });
            self._run_harness();
        }
    }

    fn _run_harness(&mut self) {
        let mut iter = 0;
        //append inpu to messages
        loop {
            // turn/iter check
            if iter >= self.max_iter {
                self.cli.info_msg("Max turns/iter reached");
                return;
            };
            iter = iter + 1;
            let res = self.provider.post(&self.messages, &self.tools);

            match res.tool_calls {
                Some(calls) => {
                    if !calls.is_empty() {
                        for call in calls {
                            let result = self.handle_tool(call);
                            self.messages.push(Message {
                                role: Role::Tool,
                                content: result,
                            });
                        }
                    }
                }
                _ => {
                    let reply = res.content.unwrap_or_default();
                    self.cli.assistant_msg(&reply);
                    self.messages.push(Message {
                        role: Role::Assistant,
                        content: reply,
                    });
                    return;
                }
            }
        }
    }

    fn handle_tool(&self, call: ToolCall) -> String {
        // should check regostry before tool handling
        // from regisy  load tool excute return result
        self.cli.tool_msg(&call.function.name);
        return String::from("TODO: return tool res");
    }
}
