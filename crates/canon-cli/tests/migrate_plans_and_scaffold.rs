//! 0.52 `canon migrate`: F3 (#178) writes the `{ dialect: openspec, root: . }` source a repository with no `plans:` key needs, and
//! F5 (#182) brings the scaffold comment lines an earlier `canon init` wrote up to date. Against the built binary; machine values
//! only. The scaffold fixtures are the `canon.yaml` `canon init` 0.48.1 and 0.50.0 wrote.

#[path = "support/hermetic.rs"]
mod hermetic;
use std::path::Path;
use std::process::{Command, Output};

use canon_cli::scaffold_comments::ROWS;
use serde_json::{json, Value};

const STORAGE: &str = "storage:\n  mode: local\n  attachments: git\n";
const V0_48: &str = include_str!("fixtures/v0_48/canon.yaml.fixture");
const V0_50: &str = include_str!("fixtures/v0_50/canon.yaml.fixture");

fn canon(repo: &Path, args: &[&str]) -> Output {
    hermetic::canon()
        .args(args)
        .current_dir(repo)
        .env("CANON_ACTOR", "canon")
        .env_remove("CANON_SKILLS_SOURCE")
        .output()
        .expect("spawn canon")
}

fn ok(repo: &Path, args: &[&str]) -> Value {
    let out = canon(repo, args);
    assert!(
        out.status.success(),
        "canon {args:?}: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "one JSON document ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    })
}

fn git(repo: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(repo)
        .output()
        .expect("git on PATH");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(repo: &Path, path: &str, body: &str) {
    let file = repo.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, body).unwrap();
}

fn read(repo: &Path, path: &str) -> String {
    std::fs::read_to_string(repo.join(path)).unwrap()
}

/// A git repository holding `files`, committed.
fn repo(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    for (path, body) in files {
        write(dir.path(), path, body);
    }
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-q", "-m", "fixture"]);
    dir
}

fn preview(repo: &Path) -> Value {
    ok(repo, &["migrate", "--json"])
}

/// `canon migrate --commit` on the plan its preview printed.
fn migrate(repo: &Path) -> Value {
    let plan = preview(repo);
    let digest = plan["data"]["planDigest"]
        .as_str()
        .unwrap_or_else(|| panic!("a plan to commit: {plan}"))
        .to_string();
    ok(
        repo,
        &["migrate", "--commit", "--plan-digest", &digest, "--json"],
    )
}

/// The effects of a preview on `canon.yaml`.
fn config_effects(preview: &Value) -> Vec<Value> {
    preview["data"]["effects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|effect| effect["path"] == "canon.yaml")
        .cloned()
        .collect()
}

fn external(name: &str) -> [(String, &'static str); 2] {
    [
        (format!("{name}/proposal.md"), "## Why\n\nA human's plan.\n"),
        (format!("{name}/tasks.md"), "- [ ] 1 Do the thing\n"),
    ]
}

/// plans.release052.10: with no `plans:` key and two external changes under `openspec/changes/` (one archived), the preview plans
/// the openspec source and writes nothing; the commit appends it and changes no other byte, `canon tasks done` then finds the
/// change's task, a second run has nothing to do, and `canon migrate-revert` gives `canon.yaml` its bytes back.
#[test]
fn plans_release052_10_migrate_writes_the_openspec_source_a_repository_without_a_plans_key_reads() {
    let files: Vec<(String, &str)> = external("openspec/changes/ext-a")
        .into_iter()
        .chain(external("openspec/changes/archive/ext-b"))
        .chain([("canon.yaml".to_string(), STORAGE)])
        .collect();
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, body)| (path.as_str(), *body))
        .collect();
    let dir = repo(&files);
    let root = dir.path();

    let planned = preview(root);
    assert!(!config_effects(&planned).is_empty(), "{planned}");
    assert_eq!(
        read(root, "canon.yaml"),
        STORAGE,
        "a preview writes nothing"
    );

    migrate(root);
    let written = read(root, "canon.yaml");
    assert!(
        written.starts_with(STORAGE),
        "every byte before it is kept: {written}"
    );
    let value: Value = serde_yaml::from_str(&written).unwrap();
    assert_eq!(
        value["plans"],
        json!({ "sources": [{ "dialect": "openspec", "root": "." }] }),
        "{written}"
    );

    assert_eq!(
        config_effects(&preview(root)),
        Vec::<Value>::new(),
        "a second run has nothing to do"
    );

    let undo = ok(root, &["migrate-revert", "--json"]);
    let digest = undo["data"]["planDigest"]
        .as_str()
        .unwrap_or_else(|| panic!("{undo}"))
        .to_string();
    ok(
        root,
        &[
            "migrate-revert",
            "--commit",
            "--plan-digest",
            &digest,
            "--json",
        ],
    );
    assert_eq!(
        read(root, "canon.yaml"),
        STORAGE,
        "the revert gives canon.yaml its bytes back"
    );

    // Written again, the source is read: `canon tasks done` finds the external change's task.
    migrate(root);
    ok(
        root,
        &[
            "evidence",
            "add",
            "--task",
            "ext-a#1",
            "--class",
            "test-run",
            "--ref",
            "cargo test",
            "--role",
            "implementer",
            "--actor",
            "impl-agent",
            "--promote",
            "--json",
        ],
    );
    ok(root, &["tasks", "done", "1", "--parent", "ext-a", "--json"]);
    assert!(read(root, "openspec/changes/ext-a/tasks.md").starts_with("- [x] 1 Do the thing"));
}

/// plans.release052.12: a `plans:` key, even `sources: []`, is left as it is, and an `openspec/changes/` with no change material
/// gets no source.
#[test]
fn plans_release052_12_a_plans_key_or_an_empty_openspec_directory_gets_no_source() {
    let declared = format!("{STORAGE}plans:\n  sources: []\n");
    let mut files: Vec<(String, &str)> = external("openspec/changes/ext-a").into_iter().collect();
    files.push(("canon.yaml".into(), &declared));
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, body)| (path.as_str(), *body))
        .collect();
    let dir = repo(&files);
    assert_eq!(config_effects(&preview(dir.path())), Vec::<Value>::new());
    migrate(dir.path());
    assert_eq!(read(dir.path(), "canon.yaml"), declared);

    let empty = repo(&[("canon.yaml", STORAGE), ("openspec/changes/.gitkeep", "")]);
    assert_eq!(config_effects(&preview(empty.path())), Vec::<Value>::new());
    migrate(empty.path());
    assert_eq!(read(empty.path(), "canon.yaml"), STORAGE);
}

/// `text` with every old spelling of the table brought to the current one, line by line (the expected result).
fn brought_up(text: &str) -> String {
    canon_cli::scaffold_comments::rewrite(text).0
}

/// The `detail` of each line the preview plans for `text`, as the step words it.
fn planned_lines(text: &str) -> Vec<String> {
    canon_cli::scaffold_comments::rewrite(text)
        .1
        .iter()
        .map(|line| {
            format!(
                "line {}: `{}` becomes `{}`",
                line.line,
                line.old.trim(),
                line.new.trim()
            )
        })
        .collect()
}

/// The line details of a preview.
fn line_details(preview: &Value) -> Vec<String> {
    config_effects(preview)
        .iter()
        .filter_map(|effect| effect["detail"].as_str())
        .filter(|detail| detail.starts_with("line "))
        .map(str::to_string)
        .collect()
}

/// Every old spelling of the table, one line each.
fn old_lines() -> Vec<&'static str> {
    ROWS.iter()
        .flat_map(|row| row.old.iter().flat_map(|old| old.lines.iter().copied()))
        .collect()
}

/// migrate.release052.15: the 0.50 scaffold's `hot.db` line is planned with its number and both spellings and written, with the
/// 0.52 `plans` comment; the 0.48 scaffold has every row brought up to date; `\r\n` endings stay; no other byte changes and a
/// second run has nothing to do.
#[test]
fn migrate_release052_15_the_scaffold_comments_of_an_earlier_init_are_brought_up_to_date() {
    let dir = repo(&[("canon.yaml", V0_50)]);
    let root = dir.path();
    let row = ROWS
        .iter()
        .find(|row| row.since == "0.51.0")
        .expect("the progress.db row");
    let planned = preview(root);
    let details = line_details(&planned);
    assert!(
        details.contains(&format!(
            "line 3: `{}` becomes `{}`",
            row.old[0].lines[0], row.current[0]
        )),
        "{planned}"
    );
    assert_eq!(details, planned_lines(V0_50), "{planned}");
    assert_eq!(read(root, "canon.yaml"), V0_50, "a preview writes nothing");
    migrate(root);
    let written = read(root, "canon.yaml");
    assert_eq!(written, brought_up(V0_50));
    assert!(
        written.lines().any(|line| line == row.current[0]),
        "{written}"
    );
    assert_eq!(
        config_effects(&preview(root)),
        Vec::<Value>::new(),
        "a second run has nothing to do"
    );

    let crlf = V0_48.replace('\n', "\r\n");
    let dir = repo(&[("canon.yaml", &crlf)]);
    migrate(dir.path());
    let written = read(dir.path(), "canon.yaml");
    assert_eq!(written, brought_up(&crlf));
    assert_eq!(
        written.matches("\r\n").count(),
        crlf.matches("\r\n").count(),
        "every ending stays \\r\\n"
    );
    for old in old_lines() {
        assert!(
            !written
                .lines()
                .any(|line| line.trim_end_matches('\r') == old),
            "{old:?} is left"
        );
    }
    let changed = written
        .lines()
        .zip(crlf.lines())
        .filter(|(now, was)| now != was)
        .count();
    assert_eq!(
        changed,
        canon_cli::scaffold_comments::rewrite(&crlf).1.len()
    );
    assert!(
        changed >= 7,
        "rows 1 to 5 of the brief, the approval line and the two skills lines: {changed}"
    );
}

/// migrate.release052.16: a line changed by hand (words added, indent changed) is the user's: it is not planned and stays; a row of
/// two lines with another line between them stays.
#[test]
fn migrate_release052_16_a_line_changed_by_hand_or_split_by_another_stays() {
    let staged = ROWS
        .iter()
        .find(|row| row.current.len() == 2 && row.current[0].contains("Staged writes"))
        .expect("the staged writes row");
    let old = staged.old.last().expect("an old spelling");
    let progress = ROWS
        .iter()
        .find(|row| row.since == "0.51.0")
        .expect("the progress.db row");
    let task = "  # `canon task done` flips a task's checkbox in their tasks.md.";
    let (added, indented) = (
        format!("{} (and its WAL)", progress.old[0].lines[0]),
        format!("  {task}"),
    );
    let edited = V0_50.replace(progress.old[0].lines[0], &added);
    let dir = repo(&[("canon.yaml", &edited)]);
    let details = line_details(&preview(dir.path()));
    assert!(
        !details.iter().any(|detail| detail.starts_with("line 3:")),
        "a line with words added is not planned: {details:?}"
    );
    assert_eq!(details, planned_lines(&edited));
    migrate(dir.path());
    assert_eq!(read(dir.path(), "canon.yaml"), brought_up(&edited));
    assert!(read(dir.path(), "canon.yaml")
        .lines()
        .any(|line| line == added));

    let edited = V0_48
        .replace(progress.old[0].lines[0], &added)
        .replace(&format!("{task}\n"), &format!("{indented}\n"));
    let dir = repo(&[("canon.yaml", &edited)]);
    migrate(dir.path());
    let written = read(dir.path(), "canon.yaml");
    assert!(
        written.lines().any(|line| line == added) && written.lines().any(|line| line == indented),
        "{written}"
    );

    let split = V0_48.replace(
        &format!("{}\n{}\n", old.lines[0], old.lines[1]),
        &format!("{}\n  # (a line of mine)\n{}\n", old.lines[0], old.lines[1]),
    );
    assert_ne!(split, V0_48);
    let dir = repo(&[("canon.yaml", &split)]);
    migrate(dir.path());
    let written = read(dir.path(), "canon.yaml");
    assert!(
        written.contains(&format!(
            "{}\n  # (a line of mine)\n{}\n",
            old.lines[0], old.lines[1]
        )),
        "{written}"
    );
}

/// migrate.release052.16: the table holds what `canon init` writes: every current line is in its `canon.yaml` and no old one is.
#[test]
fn migrate_release052_16_init_writes_the_current_line_of_every_row() {
    let dir = tempfile::tempdir().unwrap();
    ok(
        dir.path(),
        &[
            "init",
            "--repo",
            ".",
            "--no-harness",
            "--no-agents-md",
            "--no-policy",
            "--json",
        ],
    );
    let written = read(dir.path(), "canon.yaml");
    let lines: Vec<&str> = written.lines().collect();
    for row in ROWS {
        assert!(
            lines
                .windows(row.current.len())
                .any(|window| window == row.current),
            "{:?} is not written",
            row.current
        );
    }
    for old in old_lines() {
        assert!(!lines.contains(&old), "{old:?} is written");
    }
}

/// The two lines of the `skills:` comment `canon init` writes from 0.53, after the line that names the harnesses.
const SKILLS_COMMENT: [&str; 2] = [
    "# (`[]` for none). `canon skills-install`, `canon skills-check` and `canon skills-doctor`",
    "# follow this list; `canon skills-install --harness <name>` (once per name) or `--no-harness` rewrites it.",
];

/// The index of the first of the two skills comment lines in `text` (`# (`[]` for none).`).
fn skills_comment_at(text: &str) -> usize {
    text.lines()
        .position(|line| line.starts_with("# (`[]` for none)."))
        .expect("the skills comment")
}

/// migrate.release053.09 (#195): the 0.37.0, 0.48.1 and 0.50.0 scaffolds' two `skills:` comment lines are planned with their numbers, the old
/// line and the new one, and written; every command name is in the result and no old line is; the second run has nothing to do; the
/// rewrite of the `skills:` section (`canon skills-install --harness`) and `canon init` write the same lines. Lines changed by hand
/// (words added, indent changed) stay, and `\r\n` endings stay.
#[test]
fn migrate_release053_09_the_skills_comment_names_all_three_commands_and_migrate_brings_the_old_lines_up(
) {
    // The scaffold of 0.17.0 to 0.37.0: the 0.48 one with the `--providers` wording of the second line (the option 0.38 replaced by `--harness`).
    let v0_37 = V0_48.replace(
        "# `canon skills install --harness <name>` (once per name) or `--no-harness` rewrites it.",
        "# `canon skills install --providers=<list>` rewrites it.",
    );
    assert_ne!(
        v0_37, V0_48,
        "the fixture holds the 0.38 wording of the line"
    );
    for yaml in [V0_50, V0_48, v0_37.as_str()] {
        let dir = repo(&[("canon.yaml", yaml)]);
        let root = dir.path();
        let at = skills_comment_at(yaml);
        let old: Vec<&str> = yaml.lines().skip(at).take(2).collect();
        let planned = preview(root);
        let details = line_details(&planned);
        for k in 0..2 {
            assert!(
                details.contains(&format!(
                    "line {}: `{}` becomes `{}`",
                    at + k + 1,
                    old[k].trim(),
                    SKILLS_COMMENT[k].trim()
                )),
                "{details:?}"
            );
        }
        assert_eq!(read(root, "canon.yaml"), yaml, "a preview writes nothing");
        migrate(root);
        let written = read(root, "canon.yaml");
        assert_eq!(
            written.lines().skip(at).take(2).collect::<Vec<_>>(),
            SKILLS_COMMENT
        );
        for name in [
            "canon skills-install",
            "canon skills-check",
            "canon skills-doctor",
        ] {
            assert!(written.contains(name), "{name}");
        }
        for line in old_lines() {
            assert!(!written.lines().any(|l| l == line), "{line:?} is left");
        }
        assert_eq!(
            config_effects(&preview(root)),
            Vec::<Value>::new(),
            "a second run has nothing to do"
        );
    }

    // The rewrite of the `skills:` section appends the same comment to a canon.yaml that has none.
    let dir = repo(&[("canon.yaml", STORAGE)]);
    ok(
        dir.path(),
        &["skills-install", "--harness", "claude", "--json"],
    );
    let written = read(dir.path(), "canon.yaml");
    assert_eq!(
        written
            .lines()
            .skip(skills_comment_at(&written))
            .take(2)
            .collect::<Vec<_>>(),
        SKILLS_COMMENT,
        "{written}"
    );

    // `canon init` leaves no old line.
    let dir = tempfile::tempdir().unwrap();
    ok(
        dir.path(),
        &[
            "init",
            "--repo",
            ".",
            "--no-harness",
            "--no-agents-md",
            "--no-policy",
            "--json",
        ],
    );
    let written = read(dir.path(), "canon.yaml");
    assert_eq!(
        written
            .lines()
            .skip(skills_comment_at(&written))
            .take(2)
            .collect::<Vec<_>>(),
        SKILLS_COMMENT
    );
    for line in old_lines() {
        assert!(
            !written.lines().any(|l| l == line),
            "{line:?} is written by init"
        );
    }

    // Failure paths: a line with words added and a line with its indent changed are the user's; `\r\n` stays.
    let at = skills_comment_at(V0_50);
    let old: Vec<&str> = V0_50.lines().skip(at).take(2).collect();
    let edited = V0_50
        .replace(old[0], &format!("{} (mine)", old[0]))
        .replace(old[1], &format!("  {}", old[1]));
    let dir = repo(&[("canon.yaml", &edited)]);
    let details = line_details(&preview(dir.path()));
    assert!(
        !details
            .iter()
            .any(|d| d.starts_with(&format!("line {}:", at + 1))
                || d.starts_with(&format!("line {}:", at + 2))),
        "{details:?}"
    );
    migrate(dir.path());
    let written = read(dir.path(), "canon.yaml");
    assert!(
        written.contains(&format!("{} (mine)", old[0]))
            && written.contains(&format!("  {}", old[1])),
        "{written}"
    );

    let crlf = V0_50.replace('\n', "\r\n");
    let dir = repo(&[("canon.yaml", &crlf)]);
    migrate(dir.path());
    let written = read(dir.path(), "canon.yaml");
    assert_eq!(
        written.lines().skip(at).take(2).collect::<Vec<_>>(),
        SKILLS_COMMENT
    );
    assert_eq!(
        written.matches("\r\n").count(),
        crlf.matches("\r\n").count(),
        "every ending stays \\r\\n"
    );
    assert!(written.contains(&format!(
        "{}\r\n{}\r\n",
        SKILLS_COMMENT[0], SKILLS_COMMENT[1]
    )));
}
