use std::path::Path;
use std::{fs, io};

// Check the source before conditional compilation so every platform follows the same rule.
#[test]
fn module_indexes_only_declare_modules_and_import_names() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for directory in ["src", "tests", "assets"] {
        check_directory(&root.join(directory))?;
    }
    Ok(())
}

fn check_directory(directory: &Path) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            check_directory(&path)?;
        } else if entry.file_name() == "mod.rs" {
            let source = fs::read_to_string(&path)?;
            let module = syn::parse_file(&source)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));

            for item in module.items {
                let allowed = match item {
                    syn::Item::Mod(module) => module.content.is_none(),
                    syn::Item::Use(_) => true,
                    _ => false,
                };
                assert!(
                    allowed,
                    "{}: move the definition into a named file",
                    path.display()
                );
            }
        }
    }
    Ok(())
}
