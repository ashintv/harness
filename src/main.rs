mod harness;
mod tools;
mod messages;
mod cli;
mod provider;
mod config;

fn main(){
    let cfg = config::Config::new();
    
    print!("Welcome")
}