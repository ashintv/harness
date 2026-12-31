use std::{fmt::format, path::Path};

use serde::Serialize;
use serde_json::{Value, json};

use crate::config::{Config, Runtime};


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
    fn execute(&self, args: Value , cfg: &Runtime) -> String;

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

     fn execute(&self, args: Value , cfg:&Runtime) -> String {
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


pub struct ReadFile{
    name: String,
    description: String,
    params: Value,
}

impl Tool for ReadFile{
    fn name(&self) -> &str{
        return  &self.name
    }

    fn description(&self) -> &str {
        return  &self.description
    }

    fn parameters(&self) -> Value {
        return self.params.clone()
    }

    fn execute(&self, args: Value , cfg:&Runtime) -> String {
        match args["path"].as_str(){
            //if  a valid path as string
            Some(path) => match std::fs::read_to_string(
                Path::new(&cfg.cwd).join(path)
            ) {
                Ok(content)=> content,
                Err(e) => format!("Error reading '{path}': {e}"),
            }, 
                
            Nonw => String::from("Please provide a valid path")
        }
    }
}

impl ReadFile{
    pub fn new()-> Self{
        ReadFile { 
            name: String::from("read_file"),
            description: String::from("read a file by relative path from cwd"), 
            params: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "path to file from root provide relative path from cwd"
                    }
                },
                "required": ["path"]
            }),
        }
    }
}


pub struct Cwd{
    name: String,
    description: String,
    params: Value,
}

impl Tool for Cwd{
    fn name(&self) -> &str{
        return  &self.name
    }

    fn description(&self) -> &str {
        return  &self.description
    }

    fn parameters(&self) -> Value {
        return self.params.clone()
    }

    fn execute(&self, _args: Value , cfg:&Runtime) -> String {
        cfg.cwd.to_string_lossy().to_string()
    }
}


impl Cwd {
    pub fn new() -> Self {
        Self {
            name: String::from("get_cwd"),
            description: String::from("Get the current working directory"),
            params: json!({
                "type": "object",
                "properties": {}
            }),
        }
    }
}


pub struct WriteFile {
    name: String,
    description: String,
    params: Value,
}

impl WriteFile {
    pub fn new() -> Self {
        Self {
            name: String::from("write_file"),
            description: String::from("Create or overwrite a file with the given content"),
            params: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Relative path of the file to write"
                    },
                    "content": {
                        "type": "string",
                        "description": "Text content to write into the file"
                    }
                },
                "required": ["path", "content"]
            }),
        }
    }
}

impl Tool for WriteFile {
    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn parameters(&self) -> Value { self.params.clone() }

    fn execute(&self, args: Value, cfg: &Runtime) -> String {
        let Some(path) = args["path"].as_str() else {
            return String::from("Error: please provide a valid 'path'");
        };
        let Some(content) = args["content"].as_str() else {
            return String::from("Error: please provide valid 'content'");
        };

        let full_path = Path::new(&cfg.cwd).join(path);

        if let Some(parent) = full_path.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                return format!("Error creating directories for '{path}': {e}");
            }
        }

        match std::fs::write(&full_path, content) {
            Ok(_) => format!("Successfully wrote '{path}'"),
            Err(e) => format!("Error writing '{path}': {e}"),
        }
    }
}

use std::process::Command;

pub struct ShellTool {
    name: String,
    description: String,
    params: Value,
}

impl ShellTool {
    pub fn new() -> Self {
        Self {
            name: String::from("run_shell"),
            description: String::from("Run a shell command in the current working directory"),
            params: json!({
                "type": "object",
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "Shell command to execute"
                    }
                },
                "required": ["command"]
            }),
        }
    }
}

impl Tool for ShellTool {
    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn parameters(&self) -> Value { self.params.clone() }

    fn execute(&self, args: Value, cfg: &Runtime) -> String {
        let Some(cmd) = args["command"].as_str() else {
            return String::from("Error: please provide a valid 'command'");
        };

        let output = Command::new("sh")
            .arg("-c")
            .arg(cmd)
            .current_dir(&cfg.cwd)
            .output();

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);
                format!(
                    "exit_code: {}\nstdout:\n{stdout}\nstderr:\n{stderr}",
                    out.status.code().unwrap_or(-1)
                )
            }
            Err(e) => format!("Error running command: {e}"),
        }
    }
}
