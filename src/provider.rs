use std::io::Stderr;

use serde_json::{Value, json};

use crate::{
    config::OpenAI,
    messages::{self, ApiResponse, Message, ResponseMessage},
    tools::Tool,
};

pub trait Provider {
    fn post(
        &self,
        messages: &[Message],
        tools: &[Box<dyn Tool>],
    ) -> Result<ResponseMessage, String>;
    fn new(openai: OpenAI) -> Self
    where
        Self: Sized;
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
    apiKey: String,
}

impl Provider for OpenAi {
    fn post(
        &self,
        messages: &[Message],
        tools: &[Box<dyn Tool>],
    ) -> Result<ResponseMessage, String> {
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

        let res = match reqwest::blocking::Client::new()
            .post(&self.base_url)
            .bearer_auth(&self.apiKey)
            .json(&body)
            .send()
        {
            Ok(r) => r,
            Err(e) => return Err(format!("request failed : {e}")),
        };

        let data: ApiResponse = match res.json() {
            Ok(parsed) => parsed,
            Err(e) => return Err(format!("Failed to parse response: {e}")),
        };

        data.choices
            .into_iter()
            .next()
            .map(|c| c.message)
            .ok_or_else(|| String::from("No choices in response"))
    }

    fn new(openai: OpenAI) -> Self {
        Self {
            model: openai.model,
            base_url: openai.base_url,
            apiKey: openai.api_key,
        }
    }
}
