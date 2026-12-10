use std::process::ExitCode;

const USAGE: &str = "usage: jptr <doc.json> <pointer>\n";

fn main() -> ExitCode {
    eprint!("{}", USAGE);
    ExitCode::from(2)
}
