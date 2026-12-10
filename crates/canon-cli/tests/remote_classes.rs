//! F8 of `canon-0-51-remote-mode`: remote mode judges every operation that writes (`canon_cli::remote::CLASSES`): a new
//! writer fails this test until it is classified, and a row names an operation that exists.

#[cfg(not(feature = "remote-fake"))]
#[path = "support/hermetic.rs"]
mod hermetic;

#[test]
fn remote_release051_22_every_writer_is_classified_and_every_row_names_an_operation() {
    assert_eq!(
        canon_cli::remote::unclassified(),
        Vec::<&str>::new(),
        "operations that write and that remote mode does not judge"
    );
    let stray: Vec<&str> = canon_cli::remote::CLASSES
        .iter()
        .map(|(path, ..)| *path)
        .filter(|path| !canon_cli::schema::META.iter().any(|row| row.path == *path))
        .collect();
    assert_eq!(stray, Vec::<&str>::new(), "rows that name no operation");
}

/// F8: canon 0.50, which has no remote mode, refuses a repository that moved to it instead of reading or writing its
/// `.canon/` (the released binary, named by `CANON_050_BIN`; CI's remote step downloads it, pinned by its digest).
#[test]
#[ignore = "needs the released canon 0.50.0 binary in CANON_050_BIN; CI's remote step runs it with --ignored"]
fn remote_release051_23_canon_0_50_refuses_a_repository_in_remote_mode_with_config_invalid() {
    let old = std::env::var_os("CANON_050_BIN")
        .filter(|path| !path.is_empty())
        .expect("CANON_050_BIN names the canon 0.50.0 binary");
    let version = std::process::Command::new(&old)
        .arg("--version")
        .output()
        .expect("run canon 0.50.0");
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        "canon 0.50.0"
    );
    let dir = tempfile::tempdir().expect("a repository");
    let run = |program: &std::ffi::OsStr, args: &[&str]| {
        std::process::Command::new(program)
            .args(args)
            .current_dir(dir.path())
            .env("HOME", dir.path())
            .env("CANON_ACTOR", "compat")
            .output()
            .expect("run canon")
    };
    let git = std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(dir.path())
        .output()
        .expect("run git");
    assert!(git.status.success());
    let init = run(&old, &["init", "--no-agents-md", "--no-policy"]);
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
    // the canon.yaml `canon remote enable` leaves: storage.mode remote and the remote block
    let config = std::fs::read_to_string(dir.path().join("canon.yaml")).expect("canon.yaml");
    let config = config.replace("storage:\n  mode: local\n", "storage:\n  mode: remote\n");
    assert!(config.contains("mode: remote"), "{config}");
    std::fs::write(
        dir.path().join("canon.yaml"),
        format!("{config}remote:\n  url: https://canon.example.test\n"),
    )
    .expect("remote mode");
    // committed, as `canon remote enable` leaves it: a write is judged on a commit
    for args in [
        &["add", "-A"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.test",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "remote mode",
        ][..],
    ] {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir.path())
            .env("HOME", dir.path())
            .output()
            .expect("run git");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    for args in [
        &["status", "--json"][..],
        &[
            "evidence",
            "add",
            "--scenario",
            "x.y.01",
            "--project",
            "root",
            "--class",
            "test-run",
            "--ref",
            "r",
            "--role",
            "implementer",
            "--json",
        ][..],
        &["init-check", "--json"][..],
    ] {
        let out = run(&old, args);
        let document: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", String::from_utf8_lossy(&out.stdout)));
        assert_eq!(
            (
                out.status.code(),
                document["error"]["code"].as_str(),
                document["error"]["reason"].as_str()
            ),
            (Some(2), Some("CONFIG_INVALID"), Some("STORAGE")),
            "{args:?}: {document}"
        );
    }
}

/// A canon built without the `remote-fake` feature, as every release is, has no canon server in the process:
/// `CANON_REMOTE=fake` changes nothing, and a remote move reaches the URL canon.yaml or `--url` names (here a closed port).
#[cfg(not(feature = "remote-fake"))]
#[test]
fn a_build_without_the_remote_fake_feature_ignores_canon_remote_fake() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let (home, origin, product) = (
        dir.path().join("home"),
        dir.path().join("origin.git"),
        dir.path().join("product"),
    );
    let url = "http://127.0.0.1:9";
    std::fs::create_dir_all(home.join(".config/canon")).expect("the configuration directory");
    std::fs::write(
        home.join(".config/canon/remote-credentials.json"),
        format!("{{\"{url}\": {{\"kind\": \"token\", \"token\": \"canon-remote-fake-owner\"}}}}\n"),
    )
    .expect("the credential");
    std::fs::create_dir_all(&product).expect("the product");
    std::fs::write(
        product.join("canon.yaml"),
        "storage: { mode: local, attachments: git }\n",
    )
    .expect("canon.yaml");
    let git = |cwd: &std::path::Path, args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(cwd)
            .env("HOME", &home)
            .output()
            .expect("run git");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let origin_path = origin.to_str().expect("UTF-8");
    git(
        dir.path(),
        &["init", "-q", "--bare", "-b", "main", origin_path],
    );
    git(&product, &["init", "-q", "-b", "main"]);
    git(&product, &["add", "canon.yaml"]);
    git(
        &product,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.test",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "seed",
        ],
    );
    git(
        &product,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/acme/gizmo.git",
        ],
    );
    git(
        &product,
        &[
            "config",
            &format!("url.{origin_path}.insteadOf"),
            "https://github.com/acme/gizmo.git",
        ],
    );
    git(&product, &["push", "-q", "origin", "main"]);
    git(&product, &["fetch", "-q", "origin", "main"]);
    git(
        &product,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );
    let canon = |args: &[&str]| {
        let out = hermetic::canon()
            .args(args)
            .arg("--json")
            .current_dir(&product)
            .env("HOME", &home)
            .env_remove("XDG_CONFIG_HOME")
            .env("CANON_REMOTE", "fake")
            .output()
            .expect("run canon");
        serde_json::from_slice::<serde_json::Value>(&out.stdout)
            .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", String::from_utf8_lossy(&out.stdout)))
    };
    let preview = canon(&["remote", "archive", "--url", url]);
    let digest = preview["data"]["planDigest"]
        .as_str()
        .unwrap_or_else(|| panic!("a preview: {preview}"))
        .to_string();
    let commit = canon(&[
        "remote",
        "archive",
        "--url",
        url,
        "--commit",
        "--plan-digest",
        &digest,
    ]);
    assert_eq!(
        commit["error"]["code"], "REMOTE_UNAVAILABLE",
        "no server answered in the process: {commit}"
    );
    assert!(
        !home.join(".canon-remote-fake").exists(),
        "the in-process server keeps nothing in a release build"
    );
}
