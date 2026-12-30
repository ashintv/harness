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


pub struct WeatherTool{
    name: String,
    description: String,
    params: Value,
}

impl Tool for WeatherTool{
     fn name(&self) -> &str{
         return  &self.name
     }

     fn description(&self) -> &str {
         return  &self.description
     }

     fn parameters(&self) -> Value {
         return self.params.clone()
     }

     fn execute(&self, args: Value) -> String {
         let location = args["location"].as_str().unwrap_or("unknown");
     
         json!({
             "location": location,
             "temperature_c": 29,
             "feels_like_c": 32,
             "condition": "Partly Cloudy",
             "humidity": "74%",
             "wind_kph": 14,
             "forecast": "Warm breeze with light clouds in the evening"
         })
         .to_string()
     }

}

impl WeatherTool {
    pub fn new() -> Self {
        Self {
            name: String::from("get_weather"),
            description: String::from("Get the current weather for a location"),
            params: json!({
                "type": "object",
                "properties": {
                    "location": {
                        "type": "string",
                        "description": "City name, e.g. Tokyo"
                    }
                },
                "required": ["location"]
            }),
        }
    }
}
