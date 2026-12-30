#![allow(dead_code, unused_imports, unused_variables, non_snake_case)]
// T

mod harness;
mod tools;
mod messages;
mod cli;
mod provider;
mod config;

fn main(){
    let cfg = config::Config::new();

    let mut harness = harness::Harness::new(cfg);

    harness.run();
}