use std::path::PathBuf;

pub struct OpenAI {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

pub struct Runtime {
    pub cwd: PathBuf,
}

pub struct Config {
    pub openai: OpenAI,
    pub runtime: Runtime,
}

impl Config {
    pub fn new() -> Self {
        let project_env = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".env");
        dotenvy::from_path(project_env).ok();


        let openai: OpenAI = OpenAI {
            api_key: std::env::var("API_KEY").expect("API_KEY must be set"),
            base_url: std::env::var("BASE_URL").expect("BASE_URL must be set"),
            model: std::env::var("MODEL").expect("MODEL must be set"),
        };

        let runtime = Runtime {
            cwd: std::env::current_dir().expect("Failed to get current directory"),
        };
        return Self { openai, runtime };
    }
}
