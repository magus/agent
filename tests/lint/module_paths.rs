use std::path::Path;
use syn::{Expr, Item, Lit, Meta, ext::IdentExt};

pub(super) fn check(path: &Path, items: &[Item], errors: &mut Vec<String>) {
    for item in items {
        let Item::Mod(module) = item else {
            continue;
        };
        if let Some((_, children)) = &module.content {
            check(path, children, errors);
            continue;
        }

        for attr in &module.attrs {
            let Some(target) = module_path(attr) else {
                continue;
            };
            let Some(expected) = module_name(Path::new(&target)) else {
                continue;
            };

            let name = &module.ident;
            if name.unraw() != expected {
                let line = name.span().start().line;
                errors.push(format!(
                    "{}:{line}: `mod {name}` points to `{target}`.\n\
                     Use `mod {expected}` or rename the target to match. \
                     For a directory, point to `{name}/mod.rs`.",
                    path.display(),
                ));
            }
        }
    }
}

fn module_path(attr: &syn::Attribute) -> Option<String> {
    if !attr.path().is_ident("path") {
        return None;
    }

    let Meta::NameValue(value) = &attr.meta else {
        return None;
    };
    let Expr::Lit(expr) = &value.value else {
        return None;
    };
    let Lit::Str(literal) = &expr.lit else {
        return None;
    };
    Some(literal.value())
}

fn module_name(path: &Path) -> Option<&str> {
    if path.ends_with("mod.rs") {
        return path.parent()?.file_name()?.to_str();
    }
    path.file_stem()?.to_str()
}

#[test]
fn paths_match_files_and_module_directories() {
    let source = r#"
        #[path = "shared/device.rs"] mod device;
        #[path = "screens/welcome/mod.rs"] mod welcome;
        #[path = "screens/workspace/mod.rs"] mod other;
        mod nested {
            #[cfg(test)] #[path = "build.rs"] mod test_build;
        }
    "#;
    let file = syn::parse_file(source).unwrap();
    let mut errors = Vec::new();
    check(Path::new("main.rs"), &file.items, &mut errors);

    assert_eq!(errors.len(), 2);
    assert!(errors[0].contains("main.rs:4"));
    assert!(errors[0].contains("Use `mod workspace`"));
    assert!(errors[1].contains("main.rs:6"));
    assert!(errors[1].contains("Use `mod build`"));
}
