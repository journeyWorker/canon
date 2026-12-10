//! Concrete `PlanAdapter` implementations — mirrors
//! `crate::artifact_adapters`'s per-adapter module layout. `superpowers`
//! (s30 `plan-dialect-superpowers`) is the one external dialect,
//! shipped against the superpowers `writing-plans` skill's grammar.
//! `donor-json` (design.md's architecture diagram) stays deferred — its
//! own deferral condition (a concrete donor plan corpus) has not
//! resolved — and lands as its own sibling file, registered in
//! `crate::plan_registry`, when it does. `canon` is canon's own plan
//! source, `.canon/changes/` (0.17 D2), kept out of the registry
//! ([`crate::plan_registry::native`]); `change_dir` is the
//! change-directory engine it runs on, which `superpowers` shares in
//! part.

pub mod canon;
pub mod change_dir;
pub mod superpowers;
