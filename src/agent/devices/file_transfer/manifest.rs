use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub(in crate::devices) struct Manifest {
    pub(super) entries: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Entry {
    pub path: PathBuf,
    pub mode: u32,
    #[serde(flatten)]
    pub kind: Kind,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum Kind {
    File { size: u64 },
    Directory,
    Link { target: PathBuf },
}

impl Manifest {
    pub fn scan(root: &Path) -> io::Result<Self> {
        let mut manifest = Self {
            entries: Vec::new(),
        };
        manifest.visit(root, Path::new(""))?;
        manifest.validate()?;
        Ok(manifest)
    }

    fn visit(&mut self, root: &Path, relative: &Path) -> io::Result<()> {
        if self.entries.len() >= 32_768 || relative.components().count() > 128 {
            return Err(io::Error::other(
                "Transfer tree exceeds the entry or depth limit",
            ));
        }
        let path = if relative.as_os_str().is_empty() {
            root.to_owned()
        } else {
            root.join(relative)
        };
        let metadata = fs::symlink_metadata(&path)?;
        let kind = if metadata.is_file() {
            Kind::File {
                size: metadata.len(),
            }
        } else if metadata.is_dir() {
            Kind::Directory
        } else if metadata.is_symlink() {
            Kind::Link {
                target: fs::read_link(&path)?,
            }
        } else {
            return Err(io::Error::other(
                "Only regular files, directories and symbolic links can be copied",
            ));
        };
        self.entries.push(Entry {
            path: relative.to_owned(),
            mode: metadata.permissions().mode() & 0o777,
            kind,
        });
        if metadata.is_dir() {
            let mut names = Vec::new();
            for child in fs::read_dir(path)? {
                if names.len() >= 32_768 {
                    return Err(io::Error::other(
                        "Transfer directory exceeds the entry limit",
                    ));
                }
                names.push(child?.file_name());
            }
            names.sort();
            for name in names {
                self.visit(root, &relative.join(name))?;
            }
        }
        Ok(())
    }

    pub fn validate(&self) -> io::Result<(u64, usize)> {
        if self.entries.is_empty() || self.entries.len() > 32_768 {
            return Err(io::Error::other("Invalid transfer entry count"));
        }
        let mut paths = HashSet::new();
        let mut directories = HashSet::new();
        let mut size = 0u64;
        let mut files = 0;
        for (index, entry) in self.entries.iter().enumerate() {
            let path = &entry.path;
            if index == 0 {
                if !path.as_os_str().is_empty() || matches!(entry.kind, Kind::Link { .. }) {
                    return Err(io::Error::other("Invalid transfer root"));
                }
            } else if !path
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
                || !path
                    .parent()
                    .is_some_and(|parent| directories.contains(parent))
            {
                return Err(io::Error::other("Invalid transfer entry path"));
            }
            if !paths.insert(path.as_path()) || entry.mode > 0o777 {
                return Err(io::Error::other("Duplicate transfer path or invalid mode"));
            }
            match &entry.kind {
                Kind::Directory => {
                    directories.insert(path.as_path());
                }
                Kind::File { size: length } => {
                    size = size
                        .checked_add(*length)
                        .ok_or_else(|| io::Error::other("Transfer is too large"))?;
                    files += 1;
                }
                Kind::Link { target } => {
                    // Bundled frameworks use relative links. Keep all link targets inside the tree.
                    let mut depth = path.components().count() - 1;
                    for part in target.components() {
                        match part {
                            Component::Normal(_) => depth += 1,
                            Component::CurDir => {}
                            Component::ParentDir if depth > 0 => depth -= 1,
                            _ => {
                                return Err(io::Error::other(
                                    "Link points outside the transfer tree",
                                ));
                            }
                        }
                    }
                }
            }
        }
        Ok((size, files))
    }

    #[cfg(not(target_os = "ios"))]
    pub fn screenshot_size(&self) -> io::Result<u64> {
        if let [entry] = self.entries.as_slice()
            && entry.path.as_os_str().is_empty()
            && let Kind::File { size } = entry.kind
            && (1..=32 * 1024 * 1024).contains(&size)
        {
            return Ok(size);
        }
        Err(io::Error::other(
            "Expected one screenshot file of at most 32 MiB",
        ))
    }

    pub fn digest(&self) -> io::Result<Sha256> {
        let mut hash = Sha256::new();
        if matches!(self.entries[0].kind, Kind::Directory) {
            hash.update(serde_json::to_vec(self)?);
        }
        Ok(hash)
    }
}
