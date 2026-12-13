use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::{fs, io, process::Command};
use syn::{Item, spanned::Spanned};

// Inspect source before conditional compilation so every platform follows the same rule.
#[test]
fn rust_modules_follow_layout_rules() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let roots = crate_roots(root)?;
    let mut errors = Vec::new();
    for directory in ["src", "tests", "assets"] {
        check_directory(&root.join(directory), &roots, &mut errors)?;
    }

    errors.sort();
    assert!(errors.is_empty(), "\n{}", errors.join("\n\n"));
    Ok(())
}

// Cargo also supports custom entry points. A filename alone cannot identify a crate root.
fn crate_roots(root: &Path) -> io::Result<HashSet<PathBuf>> {
    let output = Command::new(env!("CARGO"))
        .current_dir(root)
        .args([
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }

    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let mut roots = HashSet::new();
    for package in metadata["packages"].as_array().expect("Cargo packages") {
        for target in package["targets"].as_array().expect("Cargo targets") {
            roots.insert(PathBuf::from(
                target["src_path"].as_str().expect("Cargo target path"),
            ));
        }
    }
    Ok(roots)
}

fn check_directory(
    directory: &Path,
    roots: &HashSet<PathBuf>,
    errors: &mut Vec<String>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            check_directory(&path, roots, errors)?;
            continue;
        }
        let rust_file = kind.is_file() && path.extension().is_some_and(|ext| ext == "rs");
        if !rust_file {
            continue;
        }

        let source = fs::read_to_string(&path)?;
        let file = match syn::parse_file(&source) {
            Ok(file) => file,
            Err(error) => {
                let line = error.span().start().line;
                errors.push(format!("{}:{line}: {error}", path.display()));
                continue;
            }
        };

        super::module_paths::check(&path, &file.items, errors);
        if !roots.contains(&path)
            && let Some(error) = check_index(&path, &source, &file)
        {
            errors.push(error);
        }
    }
    Ok(())
}

fn check_file(path: &Path, source: &str) -> Option<String> {
    let file = syn::parse_file(source).unwrap();
    check_index(path, source, &file)
}

fn check_index(path: &Path, source: &str, file: &syn::File) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let child = file.items.iter().find(|item| declares_child(item));
    if name != "mod.rs" && child.is_none() {
        return None;
    }

    let mut lines = Vec::new();
    for item in &file.items {
        match item {
            Item::Use(_) => continue,
            Item::Mod(module) if module.content.is_none() => continue,
            _ => {}
        }
        lines.push(location(item, source));
    }

    if !lines.is_empty() {
        return Some(format!(
            "{}: module index contains implementation\n{}\n\
             Keep module declarations, imports and re-exports in mod.rs.\n\
             Move implementations into named files. Put shared code outside collection directories.\n\
             Renaming the index does not fix this violation.",
            path.display(),
            lines.join("\n"),
        ));
    }

    if name != "mod.rs" {
        return Some(format!(
            "{}: use mod.rs for this module index\n{}",
            path.display(),
            location(child?, source),
        ));
    }
    None
}

fn declares_child(item: &Item) -> bool {
    let Item::Mod(module) = item else {
        return false;
    };
    let test_only = module.attrs.iter().any(|attr| {
        attr.path().is_ident("cfg") && attr.parse_args::<syn::Ident>().is_ok_and(|id| id == "test")
    });
    module.content.is_none() && !test_only
}

fn location(item: &Item, source: &str) -> String {
    let span = match item {
        Item::Fn(item) => item.sig.ident.span(),
        Item::Impl(item) => item.impl_token.span,
        Item::Mod(item) => item.ident.span(),
        Item::Struct(item) => item.ident.span(),
        Item::Trait(item) => item.ident.span(),
        Item::Const(item) => item.ident.span(),
        Item::Type(item) => item.ident.span(),
        _ => item.span(),
    };
    let line = span.start().line;
    let text = source.lines().nth(line - 1).unwrap_or_default().trim();
    format!("{line:4} | {text}")
}

#[test]
fn renaming_an_index_still_reports_all_definitions() {
    let source = "mod welcome;\n#[derive(Debug)]\nstruct Context;\nimpl Context {}";
    for name in ["mod.rs", "scenarios.rs", "lib.rs", "main.rs"] {
        let error = check_file(Path::new(name), source).unwrap();
        assert!(error.contains(name));
        assert!(error.contains("3 | struct Context;"));
        assert!(error.contains("4 | impl Context {}"));
    }
}

#[test]
fn indexes_allow_imports_and_external_modules_only() {
    let index = Path::new("mod.rs");
    let source = "use std::io; pub mod welcome; pub use welcome::run;";
    assert!(check_file(index, source).is_none());
    assert!(check_file(index, "mod nested {}").is_some());
    assert!(check_file(index, "fn run() {}").is_some());
    assert!(check_file(Path::new("screens.rs"), source).is_some());
}

#[test]
fn only_test_companions_can_accompany_implementation() {
    let path = Path::new("store.rs");
    let companion = r#"#[cfg(test)] #[path = "checks.rs"] mod checks; struct Store;"#;
    assert!(check_file(path, companion).is_none());
    assert!(check_file(path, "#[cfg(unix)] mod os; struct Store;").is_some());
    assert!(check_file(path, "#[cfg(test)] mod tests; mod os; struct Store;").is_some());
}
