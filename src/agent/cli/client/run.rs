use std::io;

pub(crate) fn run(argument_list: &[String]) -> io::Result<()> {
    match argument_list {
        [] => {}
        [flag] if flag == "-h" || flag == "--help" => {}
        _ => {
            return Err(io::Error::other(
                "Unsupported arguments. Use agent client --help.",
            ));
        }
    }

    let usage = crate::core::dedent(
        "
        Usage: agent client --help
        ",
    );
    println!("{usage}");
    Ok(())
}
