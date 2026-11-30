mod common;

#[test]
fn markdown() {
    common::run(std::process::Command::new("npm").args(["--prefix", "assets/markdown", "test"]));
}
