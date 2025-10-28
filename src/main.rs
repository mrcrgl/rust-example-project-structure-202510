use std::process::exit;

mod cli;
mod domain;

fn main() {
    if let Err(err) = cli::run() {
        eprintln!("Ooops: {}", err.error_message());
        exit(err.exit_code());
    }
}
