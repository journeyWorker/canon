//! This repo's OWN root `canon.yaml` (canon dogfoods itself) reads as a storage
//! setting, AND S1's `handoff_templates:` key in the SAME file still parses
//! independently (two specs' sections coexist in one file without either's
//! parser choking on the other's keys).

use canon_model::handoff::{DomainId, GihoekTemplate, TemplateRegistry};
use canon_store::storage::{Attachments, StorageConfig};

fn root_canon_yaml() -> String {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../canon.yaml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

#[test]
fn the_shipped_canon_yaml_reads_as_local_mode_with_git_attachments() {
    let config = StorageConfig::from_yaml(&root_canon_yaml())
        .expect("this repo's canon.yaml must be a valid storage setting");
    assert_eq!(config.attachments, Attachments::Git);
}

#[test]
fn s1_handoff_templates_and_the_storage_key_coexist_in_one_canon_yaml() {
    let yaml = root_canon_yaml();
    StorageConfig::from_yaml(&yaml).expect("the storage parse must succeed against the real file");
    let registry = TemplateRegistry::from_manifest(&yaml, vec![Box::new(GihoekTemplate)])
        .expect("S1's HandoffTemplatesManifest parse must succeed against the real file");
    assert!(registry.is_registered(&DomainId::parse("기획").unwrap()));
}
