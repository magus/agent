use std::path::Path;
use std::process::Command;

#[test]
fn markdown() {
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

    let status = Command::new("npm")
        .args(["--prefix", "assets/markdown", "test"])
        .current_dir(root)
        .status()
        .expect("Could not run npm");
    assert!(status.success(), "Renderer tests failed with {status}");
}
