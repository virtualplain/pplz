mod commands;
mod help;
mod navigation;
mod parser;
mod platform;
mod shell;
mod shortcuts;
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
    if let [cmd, words @ ..] = args.as_slice()
        && cmd == "__complete"
    {
        return finish(shell::complete(words));
    }
    if let [cmd, words @ ..] = args.as_slice()
        && cmd == "__folder_alias"
    {
        return if shortcuts::is_folder(words) {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let (history, args) = match args.as_slice() {
        [cmd, back, forward, rest @ ..] if cmd == "__shell" => {
            (Some(navigation::History { back, forward }), rest)
        }
        words => (None, words),
    };
    if args.is_empty() && ui::interactive() {
        return finish(ui::menu(history.as_ref()));
    }
    if let Some(request) = help::request(args) {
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
    if let [verb, rest @ ..] = args
        && let Some(verb @ ("go" | "cd" | "init" | "completions")) = verb.to_str()
    {
        let action = match verb {
            "go" | "cd" => {
                navigation::parse(verb, rest).map(|target| navigation::go(target, history.as_ref()))
            }
            _ => shell::script(verb, rest).map(|script| writeln!(io::stdout().lock(), "{script}")),
        };
        return match action {
            Ok(result) => finish(result),
            Err(e) => {
                ui::error(e);
                eprintln!("Try 'pplz help {verb}' for examples.");
                ExitCode::from(2)
            }
        };
    }
    if let [verb, rest @ ..] = args {
        if verb == "alias" {
            return finish(shortcuts::manage(rest));
        }
        if verb != "--overwrite" && !help::commands().any(|cmd| verb == cmd) {
            return finish(shortcuts::invoke(args, history.as_ref()));
        }
    }
    match parser::parse(args) {
        Ok(intent) => finish(ui::execute(intent)),
        Err(message) => {
            ui::error(message);
            let name = help::command(args);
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
