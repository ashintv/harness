use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
pub struct FunctionDef {
    pub name: String,
    pub description: String,
    pub parameters: Value, // dynamic per tool
}

#[derive(Serialize)]
pub struct Schema {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: FunctionDef,
}

pub trait Tool {
    // every tool MUST implement these
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> Value;
    fn execute(&self, args: Value) -> String;

    // every tool gets this for FREE (already written!)
    fn schema(&self) -> Schema {
        Schema {
            tool_type: String::from("function"),
            function: FunctionDef {
                name: self.name().to_string(),
                description: self.description().to_string(),
                parameters: self.parameters(),
            },
        }
    }
}
