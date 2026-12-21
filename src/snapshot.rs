use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io, path::Path};

#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub bytes: usize,
    pub sha256: String,
}
pub type Manifest = BTreeMap<String, Entry>;

#[derive(Clone, Default)]
pub struct Snapshot(BTreeMap<String, Vec<u8>>);

impl Snapshot {
    pub fn capture(shared: &Path) -> io::Result<Self> {
        if !shared.symlink_metadata()?.is_dir() {
            return Err(io::Error::other("Expected a real shared directory"));
        }
        let mut files = BTreeMap::new();
        for item in fs::read_dir(shared)? {
            let item = item?;
            let name = item
                .file_name()
                .into_string()
                .map_err(|_| io::Error::other("Non-UTF8 filename"))?;
            if !item.file_type()?.is_file() {
                return Err(io::Error::other(format!(
                    "Unsupported entry {name}: symlinks and non-regular files rejected"
                )));
            }
            files.insert(name, fs::read(item.path())?);
        }
        Ok(Self(files))
    }

    pub fn manifest(&self) -> Manifest {
        self.0
            .iter()
            .map(|(path, data)| {
                (
                    path.clone(),
                    Entry {
                        bytes: data.len(),
                        sha256: format!("{:x}", Sha256::digest(data)),
                    },
                )
            })
            .collect()
    }

    pub fn materialize(&self, shared: &Path) -> io::Result<()> {
        fs::create_dir(shared)?;
        for (path, data) in &self.0 {
            fs::write(shared.join(path), data)?;
        }
        Ok(())
    }

    pub fn without(&self, name: &str) -> io::Result<Self> {
        let mut result = self.clone();
        result
            .0
            .remove(name)
            .ok_or_else(|| io::Error::other(format!("Missing snapshot file {name}")))?;
        Ok(result)
    }

    pub fn restore(&mut self, source: &Self, name: &str) -> io::Result<()> {
        let data = source
            .0
            .get(name)
            .ok_or_else(|| io::Error::other(format!("Missing original {name}")))?;
        self.0.insert(name.into(), data.clone());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restores_original_bytes() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("x"), [0, 255])?;
        let original = Snapshot::capture(dir.path())?;
        let mut removed = original.without("x")?;
        assert!(removed.manifest().is_empty());
        removed.restore(&original, "x")?;
        let fresh = dir.path().join("fresh");
        removed.materialize(&fresh)?;
        assert_eq!(fs::read(fresh.join("x"))?, [0, 255]);
        assert_eq!(Snapshot::capture(&fresh)?.manifest(), original.manifest());
        assert!(Snapshot::capture(dir.path()).is_err());
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn rejects_links() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        std::os::unix::fs::symlink("missing", dir.path().join("link"))?;
        assert!(Snapshot::capture(dir.path()).is_err());
        Ok(())
    }
}
