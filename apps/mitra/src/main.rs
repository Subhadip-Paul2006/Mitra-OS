use std::process::ExitCode;

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("version" | "--version" | "-V") => {
            println!("mitra {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("foundation-status") => {
            println!("{}", mitra_core::foundation_status());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Usage: mitra <version|foundation-status>");
            ExitCode::from(2)
        }
    }
}
