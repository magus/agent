use crate::client::Args;
use std::io;

pub fn run() -> io::Result<()> {
    let argument_list: Vec<String> = std::env::args().skip(1).collect();
    if argument_list
        .first()
        .is_some_and(|command| matches!(command.as_str(), "windows" | "capture"))
    {
        return crate::devices::run_capture(&argument_list);
    }
    if let [command, path] = argument_list.as_slice()
        && command == "--device"
    {
        return crate::devices::run_client(path);
    }
    if let [command, path] = argument_list.as_slice()
        && command == "--copy"
    {
        return crate::devices::run_copy(path);
    }
    if let [command, directory] = argument_list.as_slice()
        && command == "--migrate-workspace"
    {
        return crate::service::migrate_workspace(std::path::Path::new(directory));
    }
    if argument_list == ["--service-install"] {
        return crate::service::install();
    }
    if argument_list == ["--service"] {
        return crate::service::run();
    }
    if let [command, path] = argument_list.as_slice()
        && command == "--service-device"
    {
        let directory = crate::platform::runtime_dir()?.join("service");
        return crate::devices::run_client_at(path, &directory);
    }
    let args = Args::parse(&argument_list)?;

    if args == Args::Help {
        println!(
            "Usage: Agent windows --device NAME_OR_ID\n       Agent capture --device NAME_OR_ID [--window-id ID] --output PATH\n       Agent [--setup | --chatgpt | --devices | --device REQUEST.json | --copy REQUEST.json | --service | --service-install | --service-device REQUEST.json]"
        );
        return Ok(());
    }

    Err(io::Error::other(
        "Open Agent.app to use the native interface.",
    ))
}
