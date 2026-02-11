use std::path::PathBuf;
use tempfile::TempDir;
//
mod decompress;
mod download;
mod installer;
//
#[derive(Debug)]
pub struct Package {
    pub path: PathBuf,
    pub name: String,
    pub version: String,
    pub tempdir: TempDir,
}
