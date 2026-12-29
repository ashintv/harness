
pub struct Config {
    base_url: Option<String>,
    api_key: String,
    model: Option<String>,
}

impl Config{
    pub fn new()->Self{
       dotenvy::dotenv().ok();
       return Self {
           api_key : std::env::var("API_KEY").expect("API_KEY must be set"),
           base_url: std::env::var("BASE_URL").ok(),
           model:std::env::var("MODEL").ok()
       };
    }
}