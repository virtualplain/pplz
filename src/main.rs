mod commands;
mod help;
mod parser;
mod platform;
mod ui;

use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let mut args = env::args_os();
    args.next();
    let args: Vec<_> = args.collect();
    if args.is_empty() && ui::interactive() {
        return finish(ui::menu());
    }
    if let Some(request) = help::request(&args) {
        return match request {
            Ok(name) => finish(help::print(name)),
            Err(e) => {
                ui::error(e);
                eprintln!("Try 'pplz help' for available commands.");
                ExitCode::from(2)
            }
        };
    }
    if args.len() == 1 && args[0] == "--version" {
        return finish(writeln!(
            io::stdout().lock(),
            "pplz {}",
            env!("CARGO_PKG_VERSION")
        ));
    }
    match parser::parse(&args) {
        Ok(intent) => finish(ui::execute(intent)),
        Err(message) => {
            ui::error(message);
            let name = help::command(&args);
            if name.is_empty() {
                eprintln!("Try 'pplz help' for available commands.");
            } else {
                eprintln!("Try 'pplz help {name}' for examples.");
            }
            ExitCode::from(2)
        }
    }
}
fn finish(result: io::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            ui::error(e);
            ExitCode::FAILURE
        }
    }
}
