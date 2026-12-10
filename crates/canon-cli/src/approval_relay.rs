//! `approval-relay.json` (0.50, #167): where a relayed approval says what the human answered to.
//!
//! `canon briefs approve --relayed-via ask --relay-ref guillotine#169` records the reference here, in the change's directory
//! beside `brief.md`, as an entry `{digest, ref}` of the approved brief's digest. The `Approved:` line keeps the shape it has
//! always had, so a 0.49 reader still reads every approval; it only does not see the reference. The file is outside the brief's
//! digest. `canon status` reads the entry whose `digest` is the one on the approval line, so an entry of an older text of the brief
//! is ignored; a re-approval at a digest replaces or deletes that digest's entry, so no earlier approval's reference stays.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The file's name, in the directory of the brief.
pub const FILE: &str = "approval-relay.json";

/// The reference of the approval of the brief whose digest is `digest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub digest: String,
    #[serde(rename = "ref")]
    pub reference: String,
}

/// The file beside `brief`.
pub fn path(brief: &Path) -> PathBuf {
    brief.with_file_name(FILE)
}

/// The name the new content is written under before it replaces [`path`].
pub fn temp_path(brief: &Path) -> PathBuf {
    brief.with_file_name(format!("{FILE}.tmp"))
}

/// The entries beside `brief`; none when the file is absent or is not a list of entries (nothing there pairs with an approval).
pub fn read(brief: &Path) -> Vec<Entry> {
    canon_store::eio::read_to_string(path(brief))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// The reference recorded for the approval at `digest`.
pub fn reference_of(brief: &Path, digest: &str) -> Option<String> {
    read(brief)
        .into_iter()
        .find(|entry| entry.digest == digest)
        .map(|entry| entry.reference)
}

/// `entries` with the entry of `digest` replaced by `reference`, or deleted when there is none.
pub fn replaced(mut entries: Vec<Entry>, digest: &str, reference: Option<&str>) -> Vec<Entry> {
    entries.retain(|entry| entry.digest != digest);
    if let Some(reference) = reference {
        entries.push(Entry {
            digest: digest.to_string(),
            reference: reference.to_string(),
        });
    }
    entries
}

/// The file's bytes for `entries`.
pub fn render(entries: &[Entry]) -> String {
    let mut text = serde_json::to_string_pretty(entries).expect("entries serialize");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_digest_has_one_entry_and_a_missing_reference_deletes_it() {
        let entries = replaced(Vec::new(), "sha256:a", Some("one"));
        let entries = replaced(entries, "sha256:b", Some("two"));
        let entries = replaced(entries, "sha256:a", Some("three"));
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.digest == "sha256:a")
                .map(|entry| entry.reference.as_str())
                .collect::<Vec<_>>(),
            ["three"]
        );
        let entries = replaced(entries, "sha256:a", None);
        assert_eq!(
            entries,
            vec![Entry {
                digest: "sha256:b".into(),
                reference: "two".into()
            }]
        );
    }
}
