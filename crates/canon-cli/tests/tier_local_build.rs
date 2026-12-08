//! `tier.local.13` and `.14` (0.47 `storage-local-mode`): the workspace holds no object-store or Postgres client, and CI holds no network
//! tier job. Read from `Cargo.lock`, the manifests and the workflow files as text.

use std::path::{Path, PathBuf};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the workspace root")
        .to_path_buf()
}

fn locked_packages() -> Vec<String> {
    let lock = std::fs::read_to_string(workspace().join("Cargo.lock")).expect("Cargo.lock");
    lock.lines()
        .filter_map(|line| {
            line.strip_prefix("name = \"")?
                .strip_suffix('"')
                .map(str::to_string)
        })
        .collect()
}

/// tier.local.13: no package of the lock file is an object-store or S3 client, `canon-store` links no Arrow or Parquet, and its `sqlx` asks for
/// sqlite only (`sqlx-postgres` stays in the lock as the unactivated optional dependency every `sqlx` 0.9 lists, and is not built).
#[test]
fn tier_local_13_the_lock_file_holds_no_object_store_or_postgres_client() {
    let packages = locked_packages();
    assert!(
        packages.iter().any(|name| name == "sqlx"),
        "the lock file lists sqlx for sqlite"
    );
    for gone in [
        "object_store",
        "tokio-postgres",
        "postgres",
        "postgres-protocol",
        "aws-sdk-s3",
        "aws-config",
        "rust-s3",
    ] {
        assert!(
            !packages.iter().any(|name| name == gone),
            "Cargo.lock still holds {gone}"
        );
    }
    let store = std::fs::read_to_string(workspace().join("crates/canon-store/Cargo.toml"))
        .expect("canon-store manifest");
    for gone in ["arrow", "parquet", "object_store", "postgres", "aws"] {
        assert!(
            !store
                .lines()
                .any(|line| line.trim_start().starts_with(gone)),
            "canon-store still depends on {gone}"
        );
    }
    let sqlx = store
        .lines()
        .find(|line| line.trim_start().starts_with("sqlx"))
        .expect("the sqlx dependency");
    assert!(
        sqlx.contains("\"sqlite\"") && !sqlx.contains("postgres") && !sqlx.contains("tls"),
        "{sqlx}"
    );
}

/// tier.local.14: no workflow file runs a live-tier or network smoke job, and nothing names a Postgres or S3 service container.
#[test]
fn tier_local_14_ci_has_no_live_tier_or_network_job() {
    let dir = workspace().join(".github/workflows");
    let mut seen = 0;
    for entry in std::fs::read_dir(&dir).expect("workflows").flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        assert!(
            !name.contains("live-tier") && !name.contains("smoke-network"),
            "{name}"
        );
        let body = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for gone in [
            "live-tier",
            "smoke-network",
            "CANON_PG_DSN",
            "CANON_R2_",
            "CANON_S3_",
            "postgres:",
        ] {
            assert!(!body.contains(gone), "{name} still mentions {gone}");
        }
        seen += 1;
    }
    assert!(seen > 0, "the workflow directory is empty");
    assert!(!workspace().join("docker-compose.yml").exists());
}
