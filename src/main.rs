use std::process::ExitCode;

mod error;
mod json;
mod pointer;

use error::PointerError;

const USAGE: &str = "usage: jptr <doc.json> <pointer>\n\nResolve an RFC 6901 JSON Pointer against a JSON document.\n";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{}", output);
            ExitCode::SUCCESS
        }
        Err(Failure::Usage) => {
            eprint!("{}", USAGE);
            ExitCode::from(2)
        }
        Err(Failure::Resolve(err)) => {
            eprintln!("jptr: {}", err);
            ExitCode::from(1)
        }
    }
}

enum Failure {
    Usage,
    Resolve(PointerError),
}

fn run(args: &[String]) -> Result<String, Failure> {
    if args.len() != 2 {
        return Err(Failure::Usage);
    }
    let text = std::fs::read_to_string(&args[0])
        .map_err(|err| Failure::Resolve(PointerError::ReadFailed(err.to_string())))?;
    let document = json::parse(&text).map_err(Failure::Resolve)?;
    let tokens = pointer::tokenize(&args[1]).map_err(Failure::Resolve)?;
    let value = pointer::resolve(&document, &tokens).map_err(Failure::Resolve)?;
    Ok(json::render(value))
}
