//! An unnamed file that holds bytes, for a child process to read as its stdin.
//!
//! A child's piped stdin makes canon write into a pipe whose reader may already be gone, and a write to such a
//! pipe ends canon with SIGPIPE (canon runs with the default disposition). A file has no reader to lose: canon
//! writes nothing to the child, and a child that stops reading early only decides its own exit status.
//!
//! The file has no name, so there is nothing to delete and nothing is left behind when canon dies.

use std::fs::File;
use std::io::{self, Seek, Write};

/// A new unnamed file that holds `bytes`, positioned at its start: hand it to `Stdio::from`.
pub fn from_bytes(bytes: &[u8]) -> io::Result<File> {
    let mut file = tempfile::tempfile()?;
    file.write_all(bytes)?;
    file.rewind()?;
    Ok(file)
}
