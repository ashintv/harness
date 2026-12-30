use std::io::Stderr;

use serde_json::{Value, json};

use crate::{
    messages::{self, ApiResponse, Message, ResponseMessage}, tools::Tool,
};

pub trait Provider {
    fn post(&self, messages: &[Message], tools: &[Box<dyn Tool>]) -> ResponseMessage;
    fn new(model: String, baseUrl: String , api_key: String) -> Self
    where
        Self:Sized;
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
pub struct OpenAi {
    model: String,
    base_url: String,
    apiKey: String
}

impl Provider for OpenAi {
    fn post(&self, messages: &[Message], tools: &[Box<dyn Tool>]) -> ResponseMessage{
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

        let res:ApiResponse = reqwest::blocking::Client::new()
            .post(&self.base_url)
            .bearer_auth(&self.apiKey)
            .json(&body)
            .send()
            .expect("Failed to send request")
            .json()
            .expect("Failed to read response");
        
        res.choices
            .into_iter()
            .next()
            .expect("No choices in response")
            .message

    }

    
    fn new(model: String, base_url: String, api_key: String ) -> Self {
        Self { 
            model: model,
            base_url: base_url,
            apiKey: api_key
        }
    }
}
