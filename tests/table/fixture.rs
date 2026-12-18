use std::path::{Path, PathBuf};
use std::{fs, io};

pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

pub(crate) fn write_generated_table(path: &Path, table: &str) -> io::Result<()> {
    fs::write(path, table)
}
