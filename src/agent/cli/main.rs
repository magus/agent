mod client;
#[path = "../core/mod.rs"]
mod core;
mod service;

use std::io;

fn main() {
    if let Err(error) = run() {
        eprintln!("Agent: {error}");
        std::process::exit(1);
    }
}

fn run() -> io::Result<()> {
    let argument_list: Vec<_> = std::env::args().skip(1).collect();

    match argument_list.as_slice() {
        [cmd, rest @ ..] if cmd == "service" => service::run(rest),
        [cmd, rest @ ..] if cmd == "client" => client::run(rest),
        [flag] if flag == "-h" || flag == "--help" => {
            let usage = core::dedent(
                "
                Usage: agent <command>

                Commands:
                  service    Run and manage the workspace service
                  client     Workspace client commands
                ",
            );
            println!("{usage}");
            Ok(())
        }
        [] => Err(io::Error::other(
            "Open Agent.app to use the native interface.",
        )),
        _ => Err(io::Error::other("Unsupported arguments; use --help")),
    }
}
