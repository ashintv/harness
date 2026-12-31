use crate::cli::{self, Cli};
use crate::config::{Config, Runtime};
use crate::messages::Role::User;
use crate::messages::{Message, Role, ToolCall};
use crate::provider::{self, Provider};
use crate::tools::{self, Tool};

pub struct Harness {
    max_iter: i32,
    tools: Vec<Box<dyn Tool>>,
    messages: Vec<Message>,
    cli: Cli,
    provider: Box<dyn Provider>,
    cfg: Runtime,
}

impl Harness {
    pub fn new(cfg: Config) -> Self {
        let llm = provider::OpenAi::new(cfg.openai);
        let cli = cli::Cli::new("Rusk", "Your ai assistant");
        cli.greet(&["Type a message to chat", "Type 'exit' to quit"]);

        //register tool here
        let weather_tool = tools::WeatherTool::new();

        Harness {
            //max iterat if llm take more that 100 step
            // it will automatically stoped
            max_iter: 100,

            //register list of tools upon creation itself
            tools: vec![
                Box::new(tools::WeatherTool::new()),
                Box::new(tools::ReadFile::new()),
                Box::new(tools::WriteFile::new()),
                Box::new(tools::Cwd::new()),
                Box::new(tools::ShellTool::new()),
            ],

            //vec for holder conversation
            // context
            messages: vec![],

            //contains functions for priting assiatnt ot user messages
            cli: cli,

            //llm provider open ai schema
            // any provider follows llm/open ai schema supportes this
            provider: Box::new(llm),

            //save configs for cwd and more setttings
            cfg: cfg.runtime,
        }
    }

    pub fn run(&mut self) {
        //take input
        loop {
            let Some(user) = self.cli.read_input() else {
                self.cli.info_msg("Bye!");
                break;
            };

            if user.is_empty() {
                continue;
            }
            // clean exit (works for "exit", "EXIT", "quit", etc.)
            if user.eq_ignore_ascii_case("exit") || user.eq_ignore_ascii_case("quit") {
                self.cli.info_msg("Bye!");
                break;
            }
            
            self.messages.push(Message {
                role: Role::User,
                content: user,
                tool_calls: None,
                tool_call_id: None,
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
            
            let res = match self.provider.post(&self.messages, &self.tools){
                Ok(msg)=> msg,
                Err(e) => {
                    self.cli.error_msg(&e);
                    return;
                }
            };
        
            // save the assistant's reply (text, tool_calls, or both) ONCE
            self.messages.push(Message {
                role: Role::Assistant,
                content: res.content.clone().unwrap_or_default(),
                tool_calls: res.tool_calls.clone(),
                tool_call_id: None,
            });

            match res.tool_calls {
                Some(calls) => {
                    if !calls.is_empty() {
                        for call in calls {
                            let call_id = call.id.clone();
                            let result = self.handle_tool(call);
                            self.messages.push(Message {
                                role: Role::Tool,
                                content: result,
                                tool_calls: None,
                                tool_call_id: Some(call_id),
                            });
                        }
                    }
                }
                _ => {
                    let reply = res.content.unwrap_or_default();
                    self.cli.assistant_msg(&reply);
                    return;
                }
            }
        }
    }

    fn handle_tool(&self, call: ToolCall) -> String {
        self.cli.tool_msg(&call.function.name);

        let tool = self.tools.iter().find(|t| t.name() == call.function.name);
        match tool {
            Some(t) => {
                println!("  args: {}", call.function.arguments);
                let args: serde_json::Value = serde_json::from_str(&call.function.arguments)
                    .unwrap_or(serde_json::Value::Null);

                let results = t.execute(args, &self.cfg);
                return results;
            }

            None => format!("Error: unknown tool '{}'", call.function.name),
        }
    }
}
