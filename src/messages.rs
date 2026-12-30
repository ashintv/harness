use serde::{Deserialize, Serialize};
// After:
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool
}

#[derive(Serialize)]
pub struct Message{
   pub role: Role,
   pub content: String
}


#[derive(Deserialize)]
pub struct ApiResponse {
    pub choices: Vec<Choice>,
}

#[derive(Deserialize)]
pub struct Choice {
    pub message: ResponseMessage,
    pub finish_reason: Option<String>,
}

#[derive(Deserialize)]
pub struct ResponseMessage {
    pub role: Role,
    pub content: Option<String>, // null when the model calls a tool
    pub reasoning_content: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub function: ToolCallFunction,
}

#[derive(Deserialize)]
pub struct ToolCallFunction {
    pub name: String,
    pub arguments: String, // JSON string, e.g. "{\"city\": \"Tokyo\"}"
}
