use serde_json::{Value, json};

use crate::{
    messages::{self, Message},
    tools::Tool,
};

pub trait Provider {
    fn post(&self, messages: Vec<Message>, tools: &[Box<dyn Tool>]);
    fn new(model: Option<String>, baseUrl: Option<String>) -> Self;
}

/**
* const completion = await openai.chat.completions.create({
    model: "nvidia/nemotron-3-ultra-550b-a55b",
    messages: [{"role":"user","content":"Write a limerick about the wonders of GPU computing."}],
    temperature: 1,
    top_p: 0.95,
    max_tokens: 16384,
    chat_template_kwargs: {"enable_thinking":true},
    stream: true
  })

*/

//for open ai spec
// a llm which follows open ai scheama can be added here
struct OpenAi {
    model: String,
    base_url: String,
}

impl Provider for OpenAi {
    fn post(&self, messages: Vec<Message>, tools: &[Box<dyn Tool>]) {
        let tools_schema: Vec<_> = tools.iter().map(|t| t.schema()).collect();
        let body = json!({
            "model": &self.model,
            "messages": messages,
            "tools":tools_schema,
            "temperature": 1.0,
            "top_p": 0.95,
            "max_tokens": 16384,
            "chat_template_kwargs": { "enable_thinking": true },
            "stream": false
        });

        //SEND POST req
    }

    fn new(model: Option<String>, base_url: Option<String>) -> Self {
        Self { 
            model: model.unwrap_or(String::from("TODO:UPDATE")),
            base_url: base_url.unwrap_or(String::from("TODO:UPDATE")),
        }
    }
}
