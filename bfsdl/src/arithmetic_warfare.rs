#![forbid(unsafe_code)]

#[path = "main.rs"]
mod application;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    application::main()
}
