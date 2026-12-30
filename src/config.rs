
pub struct Config {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl Config{
    pub fn new()->Self{
       dotenvy::dotenv().ok();
       return Self {
           api_key : std::env::var("API_KEY").expect("API_KEY must be set"),
           base_url: std::env::var("BASE_URL").expect("BASE_URL must be set"),
           model:std::env::var("MODEL").expect("MODEL must be set")
       };
    }
}