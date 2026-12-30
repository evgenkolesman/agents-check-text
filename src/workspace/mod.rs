//! A folder the agent may look into. There is no way to write through it and no way out of it.

mod secrets;

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use crate::error::AppError;
use secrets::is_secret;

const MAX_FILES: usize = 500;
const MAX_BYTES: u64 = 20_000;
const MAX_UPLOAD_BYTES: usize = 100_000;
// not the project's own text, and far too much of it
const SKIPPED_DIRS: [&str; 5] = [".git", ".idea", ".venv", "node_modules", "target"];

pub struct Workspace {
    root: PathBuf, // canonical: no "..", links resolved
}

pub struct Entry {
    /// Relative to the folder, with '/' between the parts.
    pub path: String,
    /// Listed, but never read.
    pub secret: bool,
}

impl Workspace {
    pub fn new(root: &Path) -> io::Result<Self> {
        Ok(Self {
            root: root.canonicalize()?,
        })
    }

    /// Narrows the workspace to a folder inside it: this is all a request may ask for.
    pub fn open(&self, folder: &str) -> Result<Self, AppError> {
        let path = self.resolve(folder).map_err(AppError::BadRequest)?;
        if !path.is_dir() {
            return Err(AppError::BadRequest(format!("not a folder: {folder}")));
        }
        Ok(Self { root: path })
    }

    pub fn list(&self) -> io::Result<Vec<Entry>> {
        let mut entries = Vec::new();
        self.walk(&self.root, &mut entries)?;
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(entries)
    }

    fn walk(&self, dir: &Path, entries: &mut Vec<Entry>) -> io::Result<()> {
        for item in fs::read_dir(dir)? {
            let item = item?;
            let kind = item.file_type()?; // does not follow links
            let name = item.file_name().to_string_lossy().into_owned();
            if kind.is_dir() && !SKIPPED_DIRS.contains(&name.as_str()) {
                self.walk(&item.path(), entries)?;
            } else if kind.is_file() && entries.len() < MAX_FILES {
                let full = item.path();
                let relative = full.strip_prefix(&self.root).unwrap_or(&full);
                let parts: Vec<_> = relative
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy())
                    .collect();
                entries.push(Entry {
                    path: parts.join("/"),
                    secret: is_secret(&name),
                });
            }
        }
        Ok(())
    }

    /// The beginning of a text file. An error is a sentence for the model to read.
    pub fn read(&self, path: &str) -> Result<String, String> {
        let full = self.resolve(path)?;
        let name = full.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        if is_secret(name) {
            return Err(format!("{path} may hold secrets and is not read"));
        }
        let mut bytes = Vec::new();
        File::open(&full)
            .and_then(|file| file.take(MAX_BYTES + 1).read_to_end(&mut bytes))
            .map_err(|error| format!("cannot read {path}: {error}"))?;
        if bytes.contains(&0) {
            return Err(format!("{path} is not a text file"));
        }
        let cut = bytes.len() as u64 > MAX_BYTES;
        bytes.truncate(MAX_BYTES as usize);
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        if cut {
            text.push_str("\n... (the rest of the file is not shown)");
        }
        Ok(text)
    }

    /// A real path inside the workspace, or why it is refused.
    fn resolve(&self, path: &str) -> Result<PathBuf, String> {
        let relative = Path::new(path);
        let plain = relative
            .components()
            .all(|part| matches!(part, Component::Normal(_) | Component::CurDir));
        if !plain {
            return Err(format!("only relative paths without '..' are allowed: {path}"));
        }
        let full = self
            .root
            .join(relative)
            .canonicalize()
            .map_err(|_| format!("no such path: {path}"))?;
        // a link may point outside, so look at where the path really leads
        if !full.starts_with(&self.root) {
            return Err(format!("outside the folder: {path}"));
        }
        Ok(full)
    }
}

/// The text of a file that came with a request, under the same rules as a file on disk.
pub fn uploaded_text(name: &str, bytes: &[u8]) -> Result<String, AppError> {
    let last = name.rsplit(['/', '\\']).next().unwrap_or(name); // a name may come with folders
    let refuse = |why: String| Err(AppError::BadRequest(why));
    if is_secret(last) {
        return refuse(format!("{name} may hold secrets and is not read"));
    }
    if bytes.len() > MAX_UPLOAD_BYTES {
        return refuse(format!("{name} is larger than 100 KB"));
    }
    if bytes.contains(&0) {
        return refuse(format!("{name} is not a text file"));
    }
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> (tempfile::TempDir, Workspace) {
        let dir = tempfile::tempdir().unwrap();
        for sub in ["src", "target"] {
            fs::create_dir(dir.path().join(sub)).unwrap();
        }
        fs::write(dir.path().join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(dir.path().join(".env"), "PASSWORD=1").unwrap();
        fs::write(dir.path().join("target/junk"), "x").unwrap();
        fs::write(dir.path().join("picture.bin"), [1, 0, 2]).unwrap();
        let workspace = Workspace::new(dir.path()).unwrap();
        (dir, workspace) // the folder is removed when `dir` goes out of scope
    }

    #[test]
    fn lists_files_without_build_output_and_marks_secrets() {
        let (_dir, workspace) = folder();

        let entries = workspace.list().unwrap();

        let listed: Vec<_> = entries
            .iter()
            .map(|entry| (entry.path.as_str(), entry.secret))
            .collect();
        assert_eq!(listed, [(".env", true), ("picture.bin", false), ("src/main.rs", false)]);
    }

    #[test]
    fn reads_text_and_refuses_secrets_and_binaries() {
        let (_dir, workspace) = folder();

        assert_eq!(workspace.read("src/main.rs").unwrap(), "fn main() {}");
        assert!(workspace.read(".env").unwrap_err().contains("secrets"));
        assert!(workspace.read("picture.bin").unwrap_err().contains("not a text file"));
    }

    #[test]
    fn nothing_outside_the_folder_is_reachable() {
        let (dir, workspace) = folder();
        let inner = workspace.open("src").unwrap();
        let absolute = dir.path().join(".env");

        for path in ["..", "../.env", "../picture.bin", absolute.to_str().unwrap()] {
            assert!(inner.read(path).is_err(), "{path}");
            assert!(inner.open(path).is_err(), "{path}");
        }
    }

    #[test]
    fn a_long_file_is_cut() {
        let (dir, workspace) = folder();
        fs::write(dir.path().join("long.txt"), "a".repeat(30_000)).unwrap();

        let text = workspace.read("long.txt").unwrap();

        assert!(text.len() < 20_100);
        assert!(text.ends_with("(the rest of the file is not shown)"));
    }
}
