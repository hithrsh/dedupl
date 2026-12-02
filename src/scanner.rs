use std::fs::read_dir;
use std::path::PathBuf;
pub struct Scanner {
    rootpath: PathBuf,
}

impl Scanner {
    pub fn new(path: PathBuf) -> Self {
        Self { rootpath: path }
    }

    pub fn scan(&self) -> Result<Vec<PathBuf>, std::io::Error> {
        let mut paths = Vec::new();
        for entry in read_dir(&self.rootpath)? {
            let entry = entry?;
            paths.push(entry.path());
        }
        Ok(paths)
    }
}
