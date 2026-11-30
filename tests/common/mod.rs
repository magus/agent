use std::path::Path;
use std::process::Command;

pub fn run(command: &mut Command) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let renderer_dependencies = root.join("assets/markdown/node_modules");
    for package in ["esbuild", "@pierre/words", "@pierre/highlights"] {
        assert!(
            renderer_dependencies
                .join(package)
                .join("package.json")
                .is_file(),
            "Install renderer dependencies: npm --prefix assets/markdown ci --ignore-scripts"
        );
    }

    let status = command.current_dir(root).status().unwrap_or_else(|error| {
        panic!("Could not run {command:?}: {error}. Install Node.js/npm and Xcode's command-line tools.")
    });
    assert!(status.success(), "{command:?} failed with {status}");
}
