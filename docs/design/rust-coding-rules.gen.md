<!-- 생성됨: rust-coding-rules.json에서 `pack-docs render`가 만든다. 손으로 고치지 않는다. -->

# Rust coding rules tables

## 0. Decisions

| Topic | Decision | Same as lute? |
| --- | --- | --- |
| <a id="decision-lints"></a>Lints | Declared once in `[workspace.lints]`; every crate sets `lints.workspace = true`. `clippy.toml` holds the configuration. The `cargo`, `complexity`, `correctness`, `pedantic`, `perf`, `style` and `suspicious` groups are `warn`, and the lints in §1 are set one by one on top. A lint the code cannot meet is `allow` repo-wide with its row in "Not enabled, and why", the decisions note of `pack-rust`; one site that cannot meet a lint is `#[expect]` with a reason. A `clippy` CI job runs with `-D warnings` on the toolchain pinned in `rust-toolchain.toml`. | yes, plus the CI job canon lacks |
| <a id="decision-module-files"></a>Module files | `foo/mod.rs` for every module with submodules. Already true: 10 `mod.rs`, 0 self-named. The lint keeps it that way. | yes |
| <a id="decision-visibility"></a>Visibility | Private, `pub(crate)`, `pub`. No `pub(super)` or `pub(in …)`. | yes |
| <a id="decision-error-types"></a>Error types | User mistakes are `CliError`s with stable codes. Rust error types are per failure domain, implement `std::error::Error`, and are written with `thiserror`. A `pub fn` does not return `Result<_, String>`. No `anyhow`. | differs: canon keeps `thiserror` |
| <a id="decision-panics"></a>Panics | A panic means a bug. No `unwrap()` outside tests. `expect`/`unreachable!` say why the failure cannot happen. Poisoned locks propagate. No new `catch_unwind`. | yes |
| <a id="decision-unsafe"></a>`unsafe` | `unsafe_code = "deny"`; each existing block gets `#[expect(unsafe_code, reason = "…")]` and a `SAFETY:` comment. | differs: canon has blocks today |
| <a id="decision-newtypes"></a>Newtypes | Required for confusable values, units, invariants. Wire bytes do not change. | yes |
| <a id="decision-shared-derived-data"></a>Shared derived data | Data derived from the whole corpus is computed once per command and borrowed; a per-item query never refolds a kind (§7). | canon-specific (lute #173 analogue) |

## 1. Lints: Measured cost

| Lint | Source | src | tests |
| --- | --- | --- | --- |
| <a id="cost-missing-debug-implementations"></a>`missing_debug_implementations` | MS M-PUBLIC-DEBUG | 263 | 0 |
| <a id="cost-cast-possible-truncation"></a>`cast_possible_truncation` | §5 panic policy | 151 | 1 |
| <a id="cost-cast-sign-loss"></a>`cast_sign_loss` | §5 panic policy | 131 | 1 |
| <a id="cost-redundant-closure-for-method-calls"></a>`redundant_closure_for_method_calls` | pedantic | 102 | 34 |
| <a id="cost-assertions-on-result-states"></a>`assertions_on_result_states` | MS | 100 | 3 |
| <a id="cost-map-unwrap-or"></a>`map_unwrap_or` | pedantic | 60 | 6 |
| <a id="cost-redundant-imports"></a>`redundant_imports` | MS | 47 | 0 |
| <a id="cost-implicit-clone"></a>`implicit_clone` | pedantic | 45 | 0 |
| <a id="cost-clone-on-ref-ptr"></a>`clone_on_ref_ptr` | MS M-AVOID-WRAPPERS | 23 | 19 |
| <a id="cost-allow-attributes-without-reason"></a>`allow_attributes_without_reason` | MS M-LINT-OVERRIDE-EXPECT | 30 | 4 |
| <a id="cost-wildcard-imports"></a>`wildcard_imports` | Google, MS M-NO-GLOB-REEXPORTS | 31 | 0 |
| <a id="cost-allow-attributes"></a>`allow_attributes` | MS M-LINT-OVERRIDE-EXPECT | 30 | 0 |
| <a id="cost-redundant-type-annotations"></a>`redundant_type_annotations` | MS | 1 | 24 |
| <a id="cost-map-err-ignore"></a>`map_err_ignore` | MS M-FROM-ERROR | 20 | 0 |
| <a id="cost-manual-let-else"></a>`manual_let_else` | pedantic | 15 | 0 |
| <a id="cost-unwrap-used-production-job"></a>`unwrap_used` (production job) | Google, MS M-PANIC-ON-BUG | 14 | — |
| <a id="cost-unsafe-code"></a>`unsafe_code` | MS M-UNSAFE | 10 | 0 |
| <a id="cost-unneeded-field-pattern"></a>`unneeded_field_pattern` | MS | 9 | 0 |
| <a id="cost-disallowed-methods-for-each"></a>`disallowed_methods` (`for_each`) | Google, Ed Page F-COMBINATOR | 7 | 0 |
| <a id="cost-undocumented-unsafe-blocks"></a>`undocumented_unsafe_blocks` | MS M-UNSAFE | 5 | 0 |
| <a id="cost-unnested-or-patterns"></a>`unnested_or_patterns` | pedantic | 5 | 0 |
| <a id="cost-uninlined-format-args"></a>`uninlined_format_args` | pedantic | 4 | 1 |
| <a id="cost-explicit-iter-loop"></a>`explicit_iter_loop` | pedantic | 4 | 1 |
| <a id="cost-cast-possible-wrap"></a>`cast_possible_wrap` | §5 panic policy | 3 | 2 |
| <a id="cost-semicolon-outside-block"></a>`semicolon_outside_block` | MS | 4 | 0 |
| <a id="cost-semicolon-if-nothing-returned"></a>`semicolon_if_nothing_returned` | pedantic | 3 | 0 |
| <a id="cost-as-pointer-underscore"></a>`as_pointer_underscore` | MS | 3 | 0 |
| <a id="cost-if-then-some-else-none"></a>`if_then_some_else_none` | MS | 2 | 0 |
| <a id="cost-enum-glob-use"></a>`enum_glob_use` | Google | 2 | 0 |
| <a id="cost-deref-by-slicing-needless-for-each-unnecessary-s"></a>`deref_by_slicing`, `needless_for_each`, `unnecessary_safety_comment` |  | 1 each | 0 |
| <a id="cost-the-remaining-lints-in-the-block"></a>the remaining lints in the block |  | 0 | 0 |

## 1. Lints: Not enabled, and why

| Lint or group | src sites | Reason |
| --- | --- | --- |
| <a id="not-enabled-indexing-slicing"></a>`indexing_slicing` | 1,141 | Indexes whose bounds the code itself establishes; `get(..).expect(..)` adds noise without finding bugs. |
| <a id="not-enabled-too-long-first-doc-paragraph"></a>`too_long_first_doc_paragraph` | 859 | Rustdoc is not published; the long module docs are deliberate design records. |
| <a id="not-enabled-must-use-candidate"></a>`must_use_candidate` | 999 | Crates have no external consumers (§4). |
| <a id="not-enabled-return-self-not-must-use"></a>`return_self_not_must_use` | 48 | Crates have no external consumers (§4). |
| <a id="not-enabled-expect-used-panic-unreachable"></a>`expect_used`, `panic`, `unreachable` | 611 / 85 / 8 | The sanctioned panic forms (§5). |
| <a id="not-enabled-missing-errors-doc"></a>`missing_errors_doc` | 450 | Internal crates; conditions are documented where not obvious. |
| <a id="not-enabled-missing-panics-doc"></a>`missing_panics_doc` | 80 | Internal crates; conditions are documented where not obvious. |
| <a id="not-enabled-doc-markdown"></a>`doc_markdown` | 234 | Prose-heavy docs quote spec terms and ids that are not code. |
| <a id="not-enabled-assert-is-empty"></a>`assert_is_empty` | 185 | Test-only style. |
| <a id="not-enabled-format-push-string"></a>`format_push_string` | 141 | `write!` into a `String` returns a `Result` §5 would then need an `expect` for. Hot spots are found by profiling. |
| <a id="not-enabled-format-collect"></a>`format_collect` | 34 | The same trade as `format_push_string`: the `fold` with `write!` it suggests needs an `expect` for the `Result`. |
| <a id="not-enabled-result-large-err"></a>`result_large_err` | 43 | Not in the block, but on by default. 0.30 fixed it at the root rather than allowing it: `CliError` keeps its hot fields inline and boxes the optional detail, and the few other large `Err`s are boxed. |
| <a id="not-enabled-cast-precision-loss"></a>`cast_precision_loss` | 17 | Integer-to-float feeds metrics and report ratios; the narrowing directions are covered. |
| <a id="not-enabled-multiple-crate-versions"></a>`multiple_crate_versions` | — | The duplicates are transitive versions of dependencies canon does not choose; `cargo deny` (`bans.multiple-versions`) reports them. |
| <a id="not-enabled-match-same-arms"></a>`match_same_arms` | 62 | Arms that share a body stay apart where each names a variant with its own meaning, so a new variant is added to one arm and not folded into another. |
| <a id="not-enabled-similar-names"></a>`similar_names` | 15 | Paired domain names (a record and its id, a left and a right side) read better than invented ones. |
| <a id="not-enabled-items-after-statements"></a>`items_after_statements` | 10 | A helper stays beside the one statement that uses it. |
| <a id="not-enabled-too-many-lines"></a>`too_many_lines` | 36 | Command handlers and table-driven code read top to bottom; splitting by line count scatters them. |
| <a id="not-enabled-needless-pass-by-value"></a>`needless_pass_by_value` | 26 | The flagged parameters are argument structs and plan values (`CommitArgs`, `InitOptions`, `RelayArgs`, `ProjectId`) that a handler receives for the one call; the lint's reference would push a clone to the caller or the next owner. |
| <a id="not-enabled-struct-excessive-bools"></a>`struct_excessive_bools` | 7 | The structs mirror the CLI switches (`InitArgs`, `SchemaArgs`) and the flags of a status record; two-variant enums would change the argument names and the JSON the commands print. |
| <a id="not-enabled-unnecessary-wraps"></a>`unnecessary_wraps` | 8 | Mostly test helpers whose return type is the one their callers or a clap `value_parser` need, and a reader that returns the `Result` its callers match on. |
| <a id="not-enabled-case-sensitive-file-extension-comparisons"></a>`case_sensitive_file_extension_comparisons` | 16 | The extensions compared (`.json`, `.jsonl`, `.md`) are lowercase in every file canon and its tests write; a case-insensitive match would accept names canon never writes. |
| <a id="not-enabled-mod-module-files"></a>`mod_module_files` | — | The opposite of §2. |

## 5. Panics, expect and unwrap

| Situation | Response |
| --- | --- |
| <a id="panic-user-input-flags-canon-yaml-spec-files-briefs-po"></a>User input: flags, `canon.yaml`, spec files, briefs, policy | A `CliError` or a diagnostic. Never a panic. |
| <a id="panic-input-from-outside-ledger-records-session-logs-t"></a>Input from outside: ledger records, session logs, tier backends, git, file system | An `Err` of a typed error (§4). |
| <a id="panic-a-broken-internal-invariant-a-bug"></a>A broken internal invariant (a bug) | A panic whose message states the invariant. |
| <a id="panic-tests"></a>Tests | `unwrap()` is fine. |
