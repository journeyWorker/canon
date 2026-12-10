//! Canon's error registry and the removal of its old naming exceptions (`atip.codestable.05`).

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The registry's code name, refusal condition and retryability must agree.
fn rule_problems<'a>(codes: impl IntoIterator<Item = (&'a str, bool, bool)>) -> Vec<String> {
    codes
        .into_iter()
        .filter_map(|(code, refused, retryable)| {
            atip::registration_problem(code, refused, retryable)
        })
        .collect()
}

/// atip.codestable.05: every code of the registry follows the name rule and no test names a list of codes that do not follow it yet.
#[test]
fn atip_codestable_05_every_code_follows_the_name_rule_and_no_list_of_exceptions_exists() {
    let problems = rule_problems(
        canon_cli::cli_error::all_codes()
            .iter()
            .map(|info| (info.code, info.refused, info.retryable)),
    );
    assert!(
        problems.is_empty(),
        "codes break the name rule: {problems:#?}"
    );
    // The two lists of codes still to rename or reclassify that the first changes kept are gone, and no source names them.
    let needles = [
        ["NOT_YET", "_RENAMED"].concat(),
        ["NOT_YET", "_RECLASSIFIED"].concat(),
    ];
    let mut files = Vec::new();
    collect(
        &repo_root().join("crates"),
        &["rs"],
        &["target", "node_modules"],
        &mut files,
    );
    assert!(!files.is_empty(), "the scan found no files");
    let hits: Vec<String> = files
        .iter()
        .filter_map(|file| std::fs::read_to_string(file).ok().map(|text| (file, text)))
        .flat_map(|(file, text)| {
            needles
                .iter()
                .filter(move |needle| text.contains(needle.as_str()))
                .map(move |needle| format!("{} names {needle}", file.display()))
        })
        .collect();
    assert!(
        hits.is_empty(),
        "a list of exceptions to the name rule is back: {hits:#?}"
    );
}

fn collect(dir: &Path, extensions: &[&str], skip: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if skip.contains(&name.as_str()) {
            continue;
        }
        if path.is_dir() {
            collect(&path, extensions, skip, out);
        } else if extensions.is_empty()
            || path
                .extension()
                .is_some_and(|e| extensions.contains(&e.to_string_lossy().as_ref()))
        {
            out.push(path);
        }
    }
}
