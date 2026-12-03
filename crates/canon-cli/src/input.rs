//! `--input <JSON|FILE|->` (0.28 D7): a leaf's arguments as a JSON document.
//!
//! A leaf run with `--input` follows the order of spec 11.7. The document is turned into an ordinary
//! command line before clap sees it, so every rule of the flags (required, exactly-one-of sets, value sets, error
//! codes) applies unchanged; [`expand`] is that step and `main` runs it first.
//!
//! - **Step 1, read and frame.** Inline JSON when the value starts with `{` or `[` after whitespace, `-` for stdin (a
//!   terminal is refused), else a file path. The whole source is one JSON value first; only if that fails and
//!   the source is a file or stdin are its non-empty lines parsed as NDJSON (a `#` line is not a comment: it is
//!   not JSON). An object is one invocation and prints the ordinary report; an array or NDJSON is a batch and
//!   prints a [`BatchReport`], even with one element.
//! - **Step 2, fragment validation.** Keys are the leaf's long option names in camelCase, `operands` an array.
//!   Repeatable options are arrays, flags are booleans (`false` emits `--no-x` when it exists). The document is
//!   checked against what the fragment schema says ([`Leaf`]: known keys, types, value sets, integers in the
//!   grammar of spec 11.5, `null`) and every problem is reported, in the order the document wrote its keys.
//! - **Step 3, conflict check.** The command line alone is read first: what clap refuses while parsing it (an
//!   unknown option, a value of the wrong type or outside its set) answers as it does without `--input`. Then a
//!   flag on the command line and the same key with another normalised value is `INPUT_CONFLICT` (`+1` on argv
//!   and `1` in the document are one integer).
//! - **Steps 4 to 6, merge, environment and defaults, invocation validation.** Every value becomes one
//!   `--kebab=value` element, never shell-parsed, and clap parses the result: it applies `env` and defaults to
//!   the options the merged line lacks, and checks requirements, domains and constraints.
//! - **A batch** puts every element through steps 1 to 6 before the first write, and those steps read no state
//!   (spec 11.11): a failure there is the element's own code, exit 2, `field` `/<index>/…`, no `data`, and nothing
//!   has run. Then the elements run in order, each as one `canon … --json` child process (step 7); the first
//!   failure, a failed state-dependent precondition included, stops the run: `BATCH_INCOMPLETE`, exit 1, `field`
//!   `/<index>`, the element `failed` with its own `error` and no `data`, the rest `skipped`.
//!
//! The same [`Leaf`] description (keys, types, value sets) is what the example document of the spec
//! is read with ([`example_document`]); the JSON Schemas the spec publishes for a document
//! come from the command's document ([`atip::project::fragment_schema`]).

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{IsTerminal, Read};
use std::process::{ExitCode, Stdio};
use std::sync::OnceLock;

use clap::builder::ValueParser;
use clap::{value_parser, Arg, ArgAction, Command};
use schemars::JsonSchema;
use serde::{de, Serialize};
use serde_json::value::RawValue;
use serde_json::{json, Map, Value};

use crate::cli_error::{CliErrorExt as _, CliError};
use crate::reports::Report;

/// The most bytes one document may hold; larger is refused before it is read further.
pub const MAX_BYTES: u64 = 8 * 1024 * 1024;
/// The most elements one batch may hold.
pub const MAX_ELEMENTS: usize = 10_000;

/// The options canon defines beside the contract's flag-only ones: the tool-wide `--repo` and `--as`.
pub const OWN_FLAGS_ONLY: [&str; 2] = ["repo", "as"];

/// The transport flags of the CLI binding a document cannot carry (ATIP-0034 3.1).
const TRANSPORT_FLAGS: [&str; 2] = ["json", "input"];

/// Options a document can never carry: the transport flags (`--json`, `--input`), the six control arguments of the contract
/// ([`atip::step::CONTROL_ARGUMENTS`]: `--commit`, `--plan-digest`, `--limit`, `--cursor`, `--all`, `--fields`) and canon's own
/// ([`OWN_FLAGS_ONLY`]). A document is a command invocation, not a way past a preview, a page or a projection; `--fields` is
/// read against the output the invocation selects, and a batch output declares none (spec 6.10). The spec marks each `flagOnly`.
pub fn flags_only() -> &'static [&'static str] {
    static SET: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
        TRANSPORT_FLAGS.into_iter().map(str::to_string).chain(atip::step::CONTROL_ARGUMENTS.iter().map(|name| atip::id::flag_name(name))).chain(OWN_FLAGS_ONLY.into_iter().map(str::to_string)).collect()
    });
    static NAMES: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| SET.iter().map(String::as_str).collect());
    &NAMES
}

// ---------------------------------------------------------------- batch report

/// What happened to one element of a batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ItemStatus {
    /// The element ran and wrote.
    Written,
    /// The element ran and found its record already present with identical content.
    Unchanged,
    /// The element ran and failed; `error` says why.
    Failed,
    /// An earlier element failed, so this one never ran.
    Skipped,
}

/// One element of a batch, in input order.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BatchItem<R> {
    /// 0-based position in the input.
    pub index: usize,
    pub status: ItemStatus,
    /// The element's ordinary report: a `written` or `unchanged` element has one, a `failed` or `skipped` one has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<R>,
    /// The element's ordinary error, its `field` a pointer into the batch (`/2/scenario`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
}

/// `Batch<Name>Report`: the `data` of a leaf run with a JSON array or NDJSON as `--input`.
/// `R` is the leaf's ordinary report; the binary itself carries each element's report as JSON.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BatchReport<R> {
    pub items: Vec<BatchItem<R>>,
}

impl<R: Serialize + JsonSchema> Report for BatchReport<R> {}

/// Whether a leaf takes a batch: every writing leaf with an enveloped report.
/// The destructive leaves bind one plan (O16) and `dashboard` serves until it is stopped.
pub fn batch_supported(path: &str) -> bool {
    crate::schema::meta_for(path).is_some_and(|m| m.effect == crate::schema::Effect::Write) && path != "dashboard"
}

// ---------------------------------------------------------------- the leaf

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Flag,
    Count,
    Value,
}

/// What one value of an option or operand may be, read from its clap value parser.
#[derive(Debug, Clone, Default)]
struct Spec {
    /// An integer: the document's value is a JSON integer or a string of digits (spec 11.5).
    integer: bool,
    /// The closed set of values, when the argument takes one.
    values: Option<Vec<String>>,
}

/// One option of a leaf a document can set.
#[derive(Debug, Clone)]
struct Key {
    /// The camelCase document key.
    key: String,
    /// The long option name, without `--`.
    long: String,
    kind: Kind,
    repeatable: bool,
    spec: Spec,
    /// `--no-<long>` exists.
    negatable: bool,
}

/// What a leaf's document can say, read from its clap definition.
#[derive(Debug, Clone)]
pub struct Leaf {
    path: Vec<String>,
    keys: Vec<Key>,
    /// `(min, max)` of the operands, when the leaf has any.
    operands: Option<(usize, Option<usize>)>,
    operand_names: Vec<String>,
    /// The value description of each operand, in declaration order.
    operand_specs: Vec<Spec>,
    /// Option groups of which exactly one is required, as document keys.
    one_of: Vec<Vec<String>>,
}

fn camel(long: &str) -> String {
    let mut out = String::with_capacity(long.len());
    let mut upper = false;
    for c in long.chars() {
        match c {
            '-' => upper = true,
            c if upper => {
                out.extend(c.to_uppercase());
                upper = false;
            }
            c => out.push(c),
        }
    }
    out
}

pub fn is_integer(arg: &Arg) -> bool {
    let id = arg.get_value_parser().type_id();
    [ValueParser::from(value_parser!(u8)), ValueParser::from(value_parser!(u16)), ValueParser::from(value_parser!(u32)), ValueParser::from(value_parser!(u64)), ValueParser::from(value_parser!(usize)), ValueParser::from(value_parser!(i32)), ValueParser::from(value_parser!(i64))]
        .iter()
        .any(|parser| parser.type_id() == id)
}

fn spec_of(arg: &Arg) -> Spec {
    let values: Vec<String> = arg.get_possible_values().iter().filter(|value| !value.is_hide_set()).map(|value| value.get_name().to_string()).collect();
    Spec { integer: is_integer(arg), values: (!values.is_empty()).then_some(values) }
}

fn takes_value(arg: &Arg) -> bool {
    !matches!(arg.get_action(), ArgAction::SetTrue | ArgAction::SetFalse | ArgAction::Count | ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version)
}

impl Leaf {
    /// The document description of the leaf `path` whose (built) clap node is `cmd`.
    pub fn of(cmd: &Command, path: &[String]) -> Leaf {
        let args: Vec<&Arg> = cmd.get_arguments().filter(|a| !matches!(a.get_action(), ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version)).collect();
        let keys: Vec<Key> = args
            .iter()
            .filter(|a| !a.is_positional())
            .filter_map(|a| {
                let long = a.get_long()?;
                if flags_only().contains(&long) {
                    return None;
                }
                let kind = match a.get_action() {
                    ArgAction::SetTrue | ArgAction::SetFalse => Kind::Flag,
                    ArgAction::Count => Kind::Count,
                    _ => Kind::Value,
                };
                Some(Key {
                    key: camel(long),
                    long: long.to_string(),
                    kind,
                    repeatable: matches!(a.get_action(), ArgAction::Append),
                    spec: if kind == Kind::Value { spec_of(a) } else { Spec::default() },
                    negatable: args.iter().any(|o| o.get_long().is_some_and(|l| l.strip_prefix("no-") == Some(long))),
                })
            })
            .collect();
        let positionals: Vec<&&Arg> = args.iter().filter(|a| a.is_positional()).collect();
        let operands = (!positionals.is_empty()).then(|| {
            let mut min = 0;
            let mut max = Some(0usize);
            for a in &positionals {
                let range = a.get_num_args();
                let (lo, hi) = range.map_or((1, 1), |r| (r.min_values(), r.max_values()));
                min += if a.is_required_set() { lo.max(1) } else { 0 };
                max = match (max, hi < usize::MAX / 2) {
                    (Some(total), true) => Some(total + hi),
                    _ => None,
                };
            }
            (min, max)
        });
        let by_name = |name: &str| -> Option<String> {
            match args.iter().find(|a| atip03::constraint::name_of(a) == name) {
                Some(a) if a.is_positional() => Some("operands".to_string()),
                Some(a) => a.get_long().map(camel),
                None => None,
            }
        };
        // The groups of which exactly one is required are the `exactlyOne` rules the command's tables state (`arg_rules::rules_of`).
        let one_of = crate::arg_rules::rules_of(cmd, &path.join(" "))
            .iter()
            .filter(|rule| rule.kind == atip03::doc::RuleKind::ExactlyOne)
            .map(|rule| rule.names.iter().filter_map(|name| by_name(name)).collect::<Vec<String>>())
            .collect();
        Leaf {
            path: path.to_vec(),
            keys,
            operands,
            operand_specs: positionals.iter().map(|a| spec_of(a)).collect(),
            operand_names: positionals.iter().flat_map(|a| [a.get_id().to_string(), a.get_value_names().and_then(|v| v.first()).map_or_default(std::string::ToString::to_string)]).collect(),
            one_of,
        }
    }

    /// The sets of document keys (`operands` or a camelCase option name) of which exactly one is required.
    pub fn required_one_of(&self) -> Vec<Vec<String>> {
        self.one_of.clone()
    }

    fn command(&self) -> String {
        format!("canon {}", self.path.join(" "))
    }

    fn key(&self, name: &str) -> Option<&Key> {
        self.keys.iter().find(|k| k.key == name)
    }

    /// The document keys a caller may use, `operands` first.
    fn valid_keys(&self) -> Vec<String> {
        self.operands.iter().map(|_| "operands".to_string()).chain(self.keys.iter().map(|k| k.key.clone())).collect()
    }

    /// The description of the `n`th operand: the last one repeats for a variadic operand.
    fn operand_spec(&self, n: usize) -> Spec {
        self.operand_specs.get(n).or(self.operand_specs.last()).cloned().unwrap_or_default()
    }
}

// ---------------------------------------------------------------- field pointers

/// How the options of the leaf map to document keys, kept for the error
/// renderer: an error about `--scenario` that came from a document is
/// about `/scenario`.
#[derive(Debug)]
struct DocMap {
    /// `(long option, key)` for every key the command line did not supply.
    fields: Vec<(String, String)>,
    operand_names: Vec<String>,
    /// The command line supplied the operands.
    operands_on_cmdline: bool,
}

impl DocMap {
    fn new(leaf: &Leaf, lexed: &Lexed) -> DocMap {
        let on_cmdline = |long: &str| lexed.opts.iter().any(|o| o.long.as_deref() == Some(long));
        DocMap { fields: leaf.keys.iter().filter(|k| !on_cmdline(&k.long)).map(|k| (k.long.clone(), k.key.clone())).collect(), operand_names: leaf.operand_names.clone(), operands_on_cmdline: !lexed.positionals.is_empty() }
    }

    /// The pointer for an argv name or operand name `field`, under `prefix`.
    fn pointer(&self, prefix: &str, field: &str) -> Option<String> {
        if let Some(long) = field.strip_prefix("--") {
            return self.fields.iter().find(|(l, _)| l == long).map(|(_, key)| format!("{prefix}/{}", escape(key)));
        }
        let name = field.trim_matches(|c| c == '<' || c == '>' || c == '.');
        (!self.operands_on_cmdline && !name.is_empty() && self.operand_names.iter().any(|n| n == name)).then(|| format!("{prefix}/operands"))
    }
}

/// The document being run as one invocation, for [`field_for_body`].
static ACTIVE: OnceLock<DocMap> = OnceLock::new();

/// The `error.field` to print for `field`, always a JSON Pointer into the input document (ATIP-0002 1.1, ATIP-0034 3.2):
/// an argv name becomes the pointer of its document key (`--plan-digest` → `/planDigest`, an operand → `/operands`, in a
/// batch under the element's index), `--input` itself the document as a whole (`""`), and a pointer stays as it is.
pub fn field_for_body(field: &str) -> std::borrow::Cow<'_, str> {
    if let Some(pointer) = ACTIVE.get().and_then(|map| map.pointer("", field)) {
        return pointer.into();
    }
    if field.is_empty() || field.starts_with('/') {
        return field.into();
    }
    if field == "--input" {
        return "".into();
    }
    if let Some(long) = field.strip_prefix("--") {
        let long = long.split('=').next().unwrap_or(long);
        return format!("/{}", escape(&camel(long))).into();
    }
    let name = field.trim_matches(|c| c == '<' || c == '>' || c == '.');
    if !name.is_empty() && name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
        return "/operands".into();
    }
    format!("/{}", escape(&camel(name))).into()
}

/// RFC 6901 escaping of one reference token.
fn escape(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

// ---------------------------------------------------------------- the command line

#[derive(Debug)]
struct Opt {
    /// The option's long name when canon's clap node knows it.
    long: Option<String>,
    value: Option<String>,
    /// The tokens this option occupies.
    span: std::ops::Range<usize>,
}

#[derive(Debug, Default)]
struct Lexed {
    opts: Vec<Opt>,
    positionals: Vec<String>,
    /// Index of a bare `--`.
    dashdash: Option<usize>,
}

fn find_long<'a>(cmd: &'a Command, name: &str) -> Option<&'a Arg> {
    cmd.get_arguments().find(|a| a.get_long() == Some(name) || a.get_all_aliases().is_some_and(|aliases| aliases.contains(&name)))
}

fn find_short(cmd: &Command, short: char) -> Option<&Arg> {
    cmd.get_arguments().find(|a| a.get_short() == Some(short) || a.get_all_short_aliases().is_some_and(|aliases| aliases.contains(&short)))
}

/// Reads `tokens` (the command line without the program name) against the leaf `cmd` at `path`.
fn lex(cmd: &Command, path: &[String], tokens: &[String]) -> Lexed {
    let mut out = Lexed::default();
    let mut next_path = 0;
    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];
        if token == "--" {
            out.dashdash = Some(i);
            out.positionals.extend(tokens[i + 1..].iter().cloned());
            break;
        }
        let start = i;
        if let Some(rest) = token.strip_prefix("--") {
            let (name, inline) = match rest.split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (rest, None),
            };
            let arg = find_long(cmd, name);
            let mut value = inline;
            // clap does not read a following long option as the value (`--round --input …` is a missing value), unless the option takes hyphen values
            let next_is_option = tokens.get(i + 1).is_some_and(|next| next.len() > 2 && next.starts_with("--")) && !arg.is_some_and(Arg::is_allow_hyphen_values_set);
            if arg.is_some_and(takes_value) && value.is_none() && i + 1 < tokens.len() && !next_is_option {
                value = Some(tokens[i + 1].clone());
                i += 1;
            }
            out.opts.push(Opt { long: arg.and_then(|a| a.get_long()).map(str::to_string), value, span: start..i + 1 });
        } else if token.len() > 1 && token.starts_with('-') {
            let short = token[1..].chars().next().unwrap_or('-');
            let arg = find_short(cmd, short);
            let mut value = (token.len() > 2 && arg.is_some_and(takes_value)).then(|| token[1 + short.len_utf8()..].to_string());
            if arg.is_some_and(takes_value) && value.is_none() && i + 1 < tokens.len() {
                value = Some(tokens[i + 1].clone());
                i += 1;
            }
            out.opts.push(Opt { long: arg.and_then(|a| a.get_long()).map(str::to_string), value, span: start..i + 1 });
        } else if next_path < path.len() && *token == path[next_path] {
            next_path += 1;
        } else {
            out.positionals.push(token.clone());
        }
        i += 1;
    }
    out
}

/// The leaf the command line names and its path, found by walking the
/// subcommand words; options of the node reached so far skip their value.
fn find_leaf<'a>(root: &'a Command, tokens: &[String]) -> Option<(Vec<String>, &'a Command)> {
    let mut node = root;
    let mut path: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];
        if token == "--" {
            break;
        }
        if let Some(rest) = token.strip_prefix("--") {
            if !rest.contains('=') && find_long(node, rest).is_some_and(takes_value) {
                i += 1;
            }
        } else if token.len() > 1 && token.starts_with('-') {
            let short = token[1..].chars().next().unwrap_or('-');
            if token.len() == 2 && find_short(node, short).is_some_and(takes_value) {
                i += 1;
            }
        } else if let Some(sub) = node.find_subcommand(token) {
            path.push(sub.get_name().to_string());
            node = sub;
        }
        i += 1;
    }
    (node.get_subcommands().next().is_none() && !path.is_empty()).then_some((path, node))
}

// ---------------------------------------------------------------- errors

fn refused(code: &'static str, message: impl Into<String>, hint: impl Into<String>) -> CliError {
    crate::cli_error::refused(code, message).hint(atip::Hint::text(hint))
}

/// An `INPUT_INVALID` for a fault in the value of `--input` itself (spec of the contract 11.7 steps 1-2):
/// `field` is `--input`, and `reason` is the contract's reserved name (7.2.3) of the framing fault
/// (`UNREADABLE`, `STDIN_TTY`, `EMPTY`, `NOT_JSON`, `NOT_OBJECT`, `BATCH_UNSUPPORTED`), because the contract's
/// one code cannot tell a caller to re-read a file from fixing JSON. A fault in the document against its
/// fragment schema has a pointer `field` and the reason of [`invalid`].
fn framing(reason: &'static str, message: impl Into<String>, hint: impl Into<String>) -> CliError {
    refused("INPUT_INVALID", message, hint).reason(reason).field("--input")
}

/// An `INPUT_INVALID` for a value of the document of the wrong type, or `null` (reason `INVALID_VALUE`).
fn invalid(message: impl Into<String>, hint: impl Into<String>) -> CliError {
    refused("INPUT_INVALID", message, hint).reason("INVALID_VALUE")
}

const SCHEMA_HINT: &str = "`canon schema <command> --json` shows the document keys under `inputs` with an example";

// ---------------------------------------------------------------- the document

/// The source of a document.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Inline,
    File,
    Stdin,
}

/// One member of a document object, in the order the document wrote it. The value stays JSON text, because the
/// spelling of a number decides whether it is an integer (`-0` is, `1.0` is not), which a parsed `Value` forgets.
struct Member {
    key: String,
    raw: Box<RawValue>,
}

/// The members of a document object in document order: step 2 of spec 11.7 reports its problems in that order.
struct Members(Vec<Member>);

impl<'de> de::Deserialize<'de> for Members {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visit;
        impl<'de> de::Visitor<'de> for Visit {
            type Value = Members;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a JSON object")
            }

            fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Members, A::Error> {
                let mut members: Vec<Member> = Vec::new();
                let mut at: HashMap<String, usize> = HashMap::new();
                while let Some((key, raw)) = map.next_entry::<String, Box<RawValue>>()? {
                    match at.get(&key) {
                        // the later of two equal keys wins, as in a parsed `Map`, and keeps the earlier place
                        Some(&place) => members[place].raw = raw,
                        None => {
                            at.insert(key.clone(), members.len());
                            members.push(Member { key, raw });
                        }
                    }
                }
                Ok(Members(members))
            }
        }
        deserializer.deserialize_map(Visit)
    }
}

/// One element of a batch: an object with its members in order, or whatever else the source held.
enum Item {
    Object(Vec<Member>),
    Other(Value),
}

/// A parsed `--input`: one invocation or a batch.
enum Document {
    One(Vec<Member>),
    Batch(Vec<Item>),
}

/// `INPUT_TOO_LARGE`: `reason` is `TOO_MANY_BYTES` (the source) or `TOO_MANY_ITEMS` (a batch); `field` is `--input` in both, as for every
/// failure of reading and framing the value (spec 11.7 step 1).
fn too_large(reason: &'static str, what: &str) -> CliError {
    refused("INPUT_TOO_LARGE", format!("{what} exceeds the limit of {MAX_BYTES} bytes or {MAX_ELEMENTS} elements"), "split the batch into several runs, each under the limit").reason(reason).field("--input")
}

/// Reads at most [`MAX_BYTES`] from `reader`; one byte more is `INPUT_TOO_LARGE`.
#[expect(clippy::map_err_ignore, reason = "`refused` takes a message and a hint, no source; the message already says the input is not UTF-8")]
fn read_capped(reader: impl Read, what: &str) -> Result<String, CliError> {
    let mut bytes = Vec::new();
    reader.take(MAX_BYTES + 1).read_to_end(&mut bytes).map_err(|e| framing("UNREADABLE", format!("{what} could not be read: {e}"), "check that the file is readable, or pass the document inline"))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(too_large("TOO_MANY_BYTES", what));
    }
    String::from_utf8(bytes).map_err(|_| framing("UNREADABLE", format!("{what} is not UTF-8 text"), "write the document as UTF-8 JSON"))
}

fn load(value: &str) -> Result<(String, Source), CliError> {
    if value.trim_start().starts_with(['{', '[']) {
        if value.len() as u64 > MAX_BYTES {
            return Err(too_large("TOO_MANY_BYTES", "the inline document"));
        }
        return Ok((value.to_string(), Source::Inline));
    }
    if value == "-" {
        if std::io::stdin().is_terminal() {
            return Err(framing("STDIN_TTY", "`--input -` reads stdin, and stdin is a terminal", "pipe the document in (`… | canon <command> --input -`), or pass it inline or as a file"));
        }
        return Ok((read_capped(std::io::stdin().lock(), "stdin")?, Source::Stdin));
    }
    if value.is_empty() {
        return Err(framing("EMPTY", "`--input` is empty", "pass inline JSON, a file path, or `-` for stdin"));
    }
    let file = std::fs::File::open(value).map_err(|e| framing("UNREADABLE", format!("`--input {value}` could not be opened: {e}"), "give a readable file path, inline JSON starting with `{` or `[`, or `-` for stdin"))?;
    if file.metadata().is_ok_and(|m| m.len() > MAX_BYTES) {
        return Err(too_large("TOO_MANY_BYTES", &format!("`{value}`")));
    }
    Ok((read_capped(file, &format!("`{value}`"))?, Source::File))
}

fn not_json(error: &serde_json::Error) -> CliError {
    framing("NOT_JSON", format!("the input is not valid JSON: {error}"), "fix the JSON, or put one object per line in a file and pass its path (NDJSON)")
}

/// A batch element from its JSON text.
fn item_of(raw: &RawValue) -> Result<Item, serde_json::Error> {
    if raw.get().starts_with('{') {
        serde_json::from_str::<Members>(raw.get()).map(|members| Item::Object(members.0))
    } else {
        serde_json::from_str(raw.get()).map(Item::Other)
    }
}

/// Frames `text`: one JSON value first, then (file or stdin only) NDJSON, every non-empty line one document.
fn frame(text: &str, source: Source) -> Result<Document, CliError> {
    match serde_json::from_str::<Box<RawValue>>(text) {
        Ok(raw) => match raw.get().as_bytes().first() {
            Some(b'{') => serde_json::from_str::<Members>(raw.get()).map(|members| Document::One(members.0)).map_err(|error| not_json(&error)),
            Some(b'[') => {
                let items: Vec<Box<RawValue>> = serde_json::from_str(raw.get()).map_err(|error| not_json(&error))?;
                if items.len() > MAX_ELEMENTS {
                    return Err(too_large("TOO_MANY_ITEMS", &format!("the array ({} elements)", items.len())));
                }
                items.iter().map(|item| item_of(item)).collect::<Result<Vec<_>, _>>().map(Document::Batch).map_err(|error| not_json(&error))
            }
            _ => Err(framing("NOT_OBJECT", "the document is JSON but not an object or an array of objects", SCHEMA_HINT)),
        },
        Err(error) if source == Source::Inline => Err(framing("NOT_JSON", format!("the inline document is not valid JSON: {error}"), "fix the JSON, or put one object per line in a file and pass its path (NDJSON)")),
        Err(_) => {
            let mut items = Vec::new();
            for (n, line) in text.lines().enumerate() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if items.len() == MAX_ELEMENTS {
                    return Err(too_large("TOO_MANY_ITEMS", &format!("the NDJSON input (more than {MAX_ELEMENTS} lines)")));
                }
                let not_json_line = |error: &serde_json::Error| framing("NOT_JSON", format!("the input is neither one JSON value nor NDJSON: line {} is not JSON ({error})", n + 1), "fix the line (a `#` line is not a comment), or pass a single JSON object or array");
                let raw = serde_json::from_str::<Box<RawValue>>(line).map_err(|error| not_json_line(&error))?;
                items.push(item_of(&raw).map_err(|error| not_json_line(&error))?);
            }
            if items.is_empty() {
                return Err(framing("EMPTY", "the input holds no JSON value and no NDJSON line", SCHEMA_HINT));
            }
            Ok(Document::Batch(items))
        }
    }
}

// ---------------------------------------------------------------- document -> argv

/// One key of a document as the command line sees it.
struct Setting {
    key: String,
    /// The long option; `None` for `operands`.
    long: Option<String>,
    /// What the option's tokens carry (the flag tokens for a flag).
    values: Vec<String>,
    /// For a flag: the boolean asked for.
    flag: Option<bool>,
    negatable: bool,
    /// A count: `values` holds the total.
    count: bool,
}

/// The most an integer of a document may be, in either sign (spec 11.5: ±(2^53-1)).
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// `text` as an integer of a document (spec 11.5): `-?(0|[1-9][0-9]*)` within ±(2^53-1), `-0` being `0`. The
/// result is the canonical decimal form; any other spelling (`+1`, `0x1`, `1e3`, ` 1`, `1.0`) is `INVALID_VALUE`.
fn integer(text: &str, pointer: &str) -> Result<String, CliError> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let grammar = digits == "0" || (digits.starts_with(|c: char| c.is_ascii_digit() && c != '0') && digits.bytes().all(|b| b.is_ascii_digit()));
    if !grammar {
        return Err(invalid(format!("`{pointer}` must be an integer: a JSON integer or a string of digits written -?(0|[1-9][0-9]*), not `{text}`"), "write the integer as 12, -3 or \"12\" (no `+`, no exponent, no spaces, no `.0`)").field(pointer).received(text));
    }
    match digits.parse::<u64>() {
        Ok(0) => Ok("0".to_string()),
        Ok(n) if n <= MAX_SAFE_INTEGER => Ok(text.to_string()),
        _ => Err(invalid(format!("`{pointer}` is `{text}`, outside the integers a document can carry (±{MAX_SAFE_INTEGER})"), "use an integer within ±9007199254740991").field(pointer).received(text)),
    }
}

/// One value of a document: an integer (as [`integer`] reads it), a member of a closed set, or a string.
/// A number is not a string (spec 11.5: no other coercion happens).
fn element(spec: &Spec, raw: &RawValue, pointer: &str) -> Result<String, CliError> {
    let value: Value = serde_json::from_str(raw.get()).expect("the member of a parsed document is JSON");
    match (&value, spec.integer) {
        (Value::Null, _) => Err(null_refusal(pointer)),
        (Value::Number(_), true) => integer(raw.get(), pointer),
        (Value::String(text), true) => integer(text, pointer),
        (Value::String(text), false) => match &spec.values {
            Some(values) if !values.contains(text) => Err(invalid(format!("`{pointer}` must be one of {}, not `{text}`", values.join(", ")), "pick one of the listed values").field(pointer).expected(values.clone()).received(text.clone())),
            _ => Ok(text.clone()),
        },
        (other, integer) => Err(invalid(format!("`{pointer}` must be {}, not {}", if integer { "an integer" } else { "a string" }, type_name(other)), SCHEMA_HINT).field(pointer).received(other.to_string())),
    }
}

/// The elements of a JSON array given as text.
fn elements(raw: &RawValue) -> Vec<Box<RawValue>> {
    serde_json::from_str(raw.get()).expect("an array of a parsed document is JSON")
}

fn null_refusal(pointer: &str) -> CliError {
    invalid(format!("`{pointer}` is null: canon has no clear-to-default, so omit the key"), "drop the key to get the option's default").field(pointer)
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

/// The valid keys nearest to a refused one: the key without the `Id` or `Ids` suffix a 0.30 document spelled
/// (`scenarioId` for `scenario`), then the singular of a plural (`scenarios` for `scenario`), then by edit distance.
fn key_suggestions(name: &str, valid: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for bare in [name.strip_suffix("Ids"), name.strip_suffix("Id")].into_iter().flatten() {
        if let Some(key) = valid.iter().find(|k| k.as_str() == bare) {
            out.push(key.clone());
        }
    }
    for singular in [name.strip_suffix("es"), name.strip_suffix('s')].into_iter().flatten() {
        if let Some(key) = valid.iter().find(|k| k.eq_ignore_ascii_case(singular)) {
            out.push(key.clone());
        }
    }
    for near in crate::suggest::nearest(name, valid.iter().map(String::as_str)) {
        if !out.contains(&near) {
            out.push(near);
        }
    }
    out.truncate(3);
    out
}

/// The refusal of a key the leaf does not take: a flag-only key (`CONTROL_IN_DOCUMENT`) or an unknown one (`UNKNOWN_ARGUMENT`).
fn unknown_key(leaf: &Leaf, name: &str, pointer: &str) -> CliError {
    let forbidden = flags_only().iter().any(|f| camel(f) == name);
    let valid = leaf.valid_keys();
    let message = if forbidden { format!("`{name}` is a command-line flag and cannot be set in a document") } else { format!("`{name}` is not an option of `{}`", leaf.command()) };
    let suggestions = key_suggestions(name, &valid);
    let hint = match (forbidden, suggestions.first()) {
        (true, _) => "pass it as a flag on the command line".to_string(),
        (false, Some(best)) => {
            let shape = if leaf.key(best).is_some_and(|k| k.repeatable) { "[...]" } else { "..." };
            format!("use \"{best}\": {shape} (document keys are the option names in camelCase, singular even when the option repeats); {SCHEMA_HINT}")
        }
        (false, None) => SCHEMA_HINT.to_string(),
    };
    crate::cli_error::refused("INPUT_INVALID", message).reason(if forbidden { "CONTROL_IN_DOCUMENT" } else { "UNKNOWN_ARGUMENT" }).hint(atip::Hint::text(hint)).field(pointer).expected(valid).received(name).suggestions(suggestions)
}

/// The problems of a document as one error (spec 11.7 step 2): the first is the error, and with several they are
/// all in `details`, in the order the document wrote its keys.
fn several(mut problems: Vec<CliError>) -> CliError {
    if problems.len() < 2 {
        return problems.pop().expect("at least one problem");
    }
    let more = problems.len() - 1;
    let message = format!("{} (and {more} more {} in the document: `error.details` lists them all)", problems[0].message(), if more == 1 { "problem" } else { "problems" });
    crate::cli_error::with_message(&problems[0], message).details(problems)
}

/// What one key of a document says, or every problem with it.
fn setting(leaf: &Leaf, member: &Member, prefix: &str) -> Result<Setting, Vec<CliError>> {
    let name = &member.key;
    let pointer = format!("{prefix}/{}", escape(name));
    let value: Value = serde_json::from_str(member.raw.get()).expect("the member of a parsed document is JSON");
    if name == "operands" && leaf.operands.is_some() {
        match &value {
            Value::Array(_) => {}
            Value::Null => return Err(vec![null_refusal(&pointer)]),
            other => return Err(vec![invalid(format!("`{pointer}` must be an array of operands, not {}", type_name(other)), SCHEMA_HINT).field(pointer).received(other.to_string())]),
        }
        let items = elements(&member.raw);
        let mut problems = Vec::new();
        if items.is_empty() {
            problems.push(invalid(format!("`{pointer}` is an empty array: omit the key to give no operands"), "drop the key, or list the operands").field(pointer.clone()));
        }
        if let Some(most) = leaf.operands.and_then(|(_, most)| most).filter(|most| items.len() > *most) {
            problems.push(invalid(format!("`{pointer}` has {} operands and `{}` takes at most {most}", items.len(), leaf.command()), SCHEMA_HINT).field(pointer.clone()));
        }
        let mut values = Vec::with_capacity(items.len());
        for (n, item) in items.iter().enumerate() {
            match element(&leaf.operand_spec(n), item, &format!("{pointer}/{n}")) {
                Ok(value) => values.push(value),
                Err(problem) => problems.push(problem),
            }
        }
        return if problems.is_empty() { Ok(Setting { key: name.clone(), long: None, values, flag: None, negatable: false, count: false }) } else { Err(problems) };
    }
    let Some(key) = leaf.key(name) else { return Err(vec![unknown_key(leaf, name, &pointer)]) };
    let one = |values: Vec<String>, flag: Option<bool>, count: bool| Setting { key: name.clone(), long: Some(key.long.clone()), values, flag, negatable: key.negatable && flag.is_some(), count };
    match (key.kind, &value) {
        (_, Value::Null) => Err(vec![null_refusal(&pointer)]),
        (Kind::Flag, Value::Bool(on)) => Ok(one(Vec::new(), Some(*on), false)),
        (Kind::Flag, other) => Err(vec![invalid(format!("`{pointer}` is a flag and must be true or false, not {}", type_name(other)), SCHEMA_HINT).field(pointer).received(other.to_string())]),
        (Kind::Count, Value::Number(_)) => match integer(member.raw.get(), &pointer) {
            Ok(total) if !total.starts_with('-') => Ok(one(vec![total], None, true)),
            Ok(total) => Err(vec![invalid(format!("`{pointer}` must be a count, not {total}"), SCHEMA_HINT).field(pointer).received(total)]),
            Err(problem) => Err(vec![problem]),
        },
        (Kind::Count, other) => Err(vec![invalid(format!("`{pointer}` must be a count, not {}", type_name(other)), SCHEMA_HINT).field(pointer).received(other.to_string())]),
        (Kind::Value, Value::Array(_)) if key.repeatable => {
            let items = elements(&member.raw);
            // None is written by omitting the key (spec 10.5): an empty array hides what the caller meant, so it is refused as the operands' is.
            if items.is_empty() {
                return Err(vec![invalid(format!("`{pointer}` is an empty array: omit the key to give none"), "write none by omitting the key").field(pointer)]);
            }
            let mut problems = Vec::new();
            let mut values = Vec::new();
            for (n, item) in items.iter().enumerate() {
                match element(&key.spec, item, &format!("{pointer}/{n}")) {
                    Ok(value) => values.push(value),
                    Err(problem) => problems.push(problem),
                }
            }
            if problems.is_empty() { Ok(one(values, None, false)) } else { Err(problems) }
        }
        (Kind::Value, other) if key.repeatable => Err(vec![invalid(format!("`{pointer}` is repeatable and must be an array, not {}", type_name(other)), SCHEMA_HINT).field(pointer).received(other.to_string())]),
        (Kind::Value, _) => element(&key.spec, &member.raw, &pointer).map(|value| one(vec![value], None, false)).map_err(|problem| vec![problem]),
    }
}

/// Step 2 of spec 11.7 for one document: every problem of its keys, or what the keys say.
fn settings(leaf: &Leaf, members: &[Member], prefix: &str) -> Result<Vec<Setting>, CliError> {
    let mut out = Vec::with_capacity(members.len());
    let mut problems = Vec::new();
    for member in members {
        match setting(leaf, member, prefix) {
            Ok(found) => out.push(found),
            Err(mut found) => problems.append(&mut found),
        }
    }
    if problems.is_empty() { Ok(out) } else { Err(several(problems)) }
}

/// The command line a leaf run is built from: the flags given, minus `--input`.
struct Base<'a> {
    kept: Vec<String>,
    /// Where a bare `--` sits in `kept`.
    dashdash: Option<usize>,
    lexed: &'a Lexed,
}

fn conflict(pointer: String, flag: &str, given: &str, document: &str) -> CliError {
    refused("INPUT_CONFLICT", format!("`{flag}` was given as {given} and the document says {document}"), "give the value once: drop the flag or the key, or make them equal").field(pointer)
}

fn cmdline_values<'a>(lexed: &'a Lexed, long: &str) -> Vec<&'a str> {
    lexed.opts.iter().filter(|o| o.long.as_deref() == Some(long)).filter_map(|o| o.value.as_deref()).collect()
}

fn has_flag(lexed: &Lexed, long: &str) -> bool {
    lexed.opts.iter().any(|o| o.long.as_deref() == Some(long))
}

/// A value of the command line the way a document's value of the same argument is normalised (spec 11.7 step 3):
/// an integer by the number it denotes (`+1`, `-0` and `1` are 1, 0 and 1), anything else as written. The command
/// line's own spelling is the leaf's: what clap accepts there is unchanged.
fn normalised(spec: &Spec, value: &str) -> String {
    match value.parse::<i128>() {
        Ok(number) if spec.integer => number.to_string(),
        _ => value.to_string(),
    }
}

/// The full argument list (after the program name) for one document object.
fn assemble(leaf: &Leaf, base: &Base<'_>, settings: &[Setting], prefix: &str) -> Result<Vec<String>, CliError> {
    let mut options: Vec<String> = Vec::new();
    let mut operands: Vec<String> = Vec::new();
    for s in settings {
        let pointer = format!("{prefix}/{}", escape(&s.key));
        let Some(long) = &s.long else {
            if !base.lexed.positionals.is_empty() {
                let given: Vec<String> = base.lexed.positionals.iter().enumerate().map(|(n, value)| normalised(&leaf.operand_spec(n), value)).collect();
                if given != s.values {
                    return Err(conflict(pointer, "operands", &base.lexed.positionals.join(" "), &s.values.join(" ")));
                }
            } else {
                operands.extend(s.values.iter().cloned());
            }
            continue;
        };
        match s.flag {
            Some(on) => {
                let negation = format!("no-{long}");
                let (given_on, given_off) = (has_flag(base.lexed, long), has_flag(base.lexed, &negation));
                if on && given_off || !on && given_on {
                    return Err(conflict(pointer, &format!("--{}", if on { negation } else { long.clone() }), "set", if on { "true" } else { "false" }));
                }
                if on && !given_on {
                    options.push(format!("--{long}"));
                } else if !on && s.negatable && !given_off {
                    options.push(format!("--{negation}"));
                }
            }
            None if s.count => {
                // The command line repeats the flag; the document gives the total.
                let given = base.lexed.opts.iter().filter(|o| o.long.as_deref() == Some(long.as_str())).count();
                let total: usize = s.values[0].parse().unwrap_or(0);
                if given == 0 {
                    options.extend(std::iter::repeat_n(format!("--{long}"), total));
                } else if given != total {
                    return Err(conflict(pointer, &format!("--{long}"), &given.to_string(), &s.values[0]));
                }
            }
            None => {
                let given = cmdline_values(base.lexed, long);
                if !given.is_empty() {
                    let spec = leaf.keys.iter().find(|key| key.long == *long).map_or_default(|key| key.spec.clone());
                    if given.iter().map(|value| normalised(&spec, value)).collect::<Vec<_>>() != s.values {
                        return Err(conflict(pointer, &format!("--{long}"), &given.join(","), &s.values.join(",")));
                    }
                } else {
                    options.extend(s.values.iter().map(|v| format!("--{long}={v}")));
                }
            }
        }
    }
    let mut argv = base.kept.clone();
    let at = base.dashdash.unwrap_or(argv.len());
    argv.splice(at..at, options);
    if !operands.is_empty() {
        if base.dashdash.is_none() {
            argv.push("--".to_string());
        }
        argv.extend(operands);
    }
    Ok(argv)
}

/// `cmd` and its subcommands with no `env` on any argument: the command line read without the environment.
fn without_env(cmd: Command) -> Command {
    cmd.mut_args(|arg| arg.env(None::<&str>)).mut_subcommands(without_env)
}

/// Whether the command line alone, without `--input`, fails to parse: an unknown option, a value of the wrong type
/// or outside its set, a missing option value (spec 11.7 step 3). A missing required argument, a conflict or a
/// missing command word is not one, because the document may supply what is missing; a value outside a declared
/// domain is not one either, because the domain is judged at step 6 ([`crate::arg_rules::relaxed`] reads it as text);
/// and the environment is left out, because an `env` value applies only to an argument the merged line lacks (step 5).
fn argv_fails(root: &Command, kept: &[String]) -> bool {
    use clap::error::ErrorKind;
    let mut argv = vec![root.get_name().to_string()];
    argv.extend_from_slice(kept);
    match without_env(crate::arg_rules::relaxed::tree(root.clone())).try_get_matches_from(argv) {
        Ok(_) => false,
        Err(error) => !matches!(error.kind(), ErrorKind::MissingRequiredArgument | ErrorKind::ArgumentConflict | ErrorKind::MissingSubcommand | ErrorKind::DisplayHelp | ErrorKind::DisplayVersion | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand),
    }
}

/// The parse of one element's merged command line in the order of spec 11.7 step 6, as `validators::parse` does it for a call with
/// no document, with the refusal returned instead of printed: the first parse on the relaxed tree (the failure that comes first on
/// the line answers), the declared domains and constraints, then the real tree, for the typed arguments the handlers read.
fn parse_element(root: &Command, argv: &[String]) -> Result<clap::ArgMatches, CliError> {
    let mut args = vec![OsString::from(root.get_name())];
    args.extend(argv.iter().map(OsString::from));
    let relaxed = crate::arg_rules::relaxed::tree(root.clone());
    let first = match relaxed.clone().try_get_matches_from(&args) {
        Ok(first) => first,
        Err(error) => {
            let error = crate::arg_rules::relaxed::earlier_failure(&relaxed, &args, &error).unwrap_or(error);
            return Err(crate::run::entry::usage_parts(&error, root).1);
        }
    };
    if let Some((_, error)) = crate::arg_rules::enforce::check(root, &first) {
        return Err(error);
    }
    root.clone().try_get_matches_from(&args).map_err(|error| crate::run::entry::usage_parts(&error, root).1)
}

/// The command line without `--input`, for `main` to parse: its parse failure answers as it does for a run with no document.
fn argv_alone(program: OsString, base: &Base<'_>) -> Expanded {
    Expanded::Argv(std::iter::once(program).chain(base.kept.iter().map(OsString::from)).collect())
}

// ---------------------------------------------------------------- expand

/// What `main` does with the command line after [`expand`].
#[derive(Debug)]
pub enum Expanded {
    /// Parse and run this command line.
    Argv(Vec<OsString>),
    /// The run is over (a refusal or a finished batch).
    Exit(ExitCode),
}

/// Turns `--input` into ordinary arguments, or runs the batch it describes.
/// A command line without `--input`, or naming no leaf that takes it, is
/// returned as it is.
pub fn expand(root: &Command, args: Vec<OsString>) -> Expanded {
    let json = atip::argv_wants_json();
    let Some(tokens) = args.iter().skip(1).map(|a| a.to_str().map(str::to_string)).collect::<Option<Vec<String>>>() else {
        return Expanded::Argv(args);
    };
    let Some((path, cmd)) = find_leaf(root, &tokens) else { return Expanded::Argv(args) };
    if find_long(cmd, "input").is_none() {
        return Expanded::Argv(args);
    }
    let lexed = lex(cmd, &path, &tokens);
    let inputs: Vec<&Opt> = lexed.opts.iter().filter(|o| o.long.as_deref() == Some("input")).collect();
    if inputs.is_empty() {
        return Expanded::Argv(args);
    }
    let leaf = Leaf::of(cmd, &path);
    let command_name = leaf.command();
    let fail = |error: CliError| Expanded::Exit(ExitCode::from(error.emit(&command_name, json)));
    let [input] = inputs.as_slice() else {
        return fail(refused("INPUT_INVALID", "`--input` was given more than once", "give one `--input`; a batch is one array or NDJSON file").reason("SYNTAX").field("--input"));
    };
    // `--json` is relocated to the end of the line, so an `--input` with no value is followed by it: that is no value.
    let Some(value) = input.value.as_deref().filter(|value| *value != "--json") else {
        return fail(refused("INPUT_INVALID", "`--input` needs a value", "pass inline JSON, a file path, or `-` for stdin").reason("SYNTAX").field("--input"));
    };
    if value == "-" {
        if let Some(other) = lexed.opts.iter().find(|o| o.long.as_deref() != Some("input") && o.value.as_deref().is_some_and(|v| v == "-" || v.ends_with(":-"))) {
            let other_option = other.long.as_deref().map_or_default(|l| format!("--{l}"));
            // One stdin, two readers: the violation names the one given later on the command line (spec 5.5).
            let field = if other.span.start > input.span.start { other_option.clone() } else { "--input".to_string() };
            return fail(refused("INPUT_INVALID", format!("`--input -` and `{other_option}` both read stdin"), "read one of them from a file").reason("SYNTAX").field(field));
        }
    }
    let (text, source) = match load(value) {
        Ok(loaded) => loaded,
        Err(error) => return fail(error),
    };
    let document = match frame(&text, source) {
        Ok(document) => document,
        Err(error) => return fail(error),
    };
    drop(text);
    if matches!(document, Document::Batch(_)) && !batch_supported(&command_name["canon ".len()..]) {
        return fail(framing("BATCH_UNSUPPORTED", format!("`{command_name}` takes one object as `--input`, not an array or NDJSON"), "pass one JSON object; run the command once per plan"));
    }

    // The command line without `--input`.
    let mut kept: Vec<String> = Vec::with_capacity(tokens.len());
    let mut dashdash = None;
    for (i, token) in tokens.iter().enumerate() {
        if input.span.contains(&i) {
            continue;
        }
        if lexed.dashdash == Some(i) {
            dashdash = Some(kept.len());
        }
        kept.push(token.clone());
    }
    let base = Base { kept, dashdash, lexed: &lexed };
    let map = DocMap::new(&leaf, &lexed);
    let program = args[0].clone();
    match document {
        Document::One(members) => {
            let found = match settings(&leaf, &members, "") {
                Ok(found) => found,
                Err(error) => return fail(error),
            };
            if argv_fails(root, &base.kept) {
                return argv_alone(program, &base);
            }
            let argv = match assemble(&leaf, &base, &found, "") {
                Ok(argv) => argv,
                Err(error) => return fail(error),
            };
            let _ = ACTIVE.set(map);
            Expanded::Argv(std::iter::once(program).chain(argv.into_iter().map(OsString::from)).collect())
        }
        Document::Batch(items) => {
            crate::json_out::set_batch_input(true);
            run_batch(root, &leaf, &base, &map, &lexed, program, items, json)
        }
    }
}

// ---------------------------------------------------------------- batch

/// A failure of the validation pass: the error with its field already a pointer into the batch.
fn pointed(error: CliError, map: &DocMap, prefix: &str) -> CliError {
    let field = match error.field_pointer() {
        Some(field) => map.pointer(prefix, field).unwrap_or_else(|| field.to_string()),
        // a refusal about the element as a whole still says which element
        None => prefix.to_string(),
    };
    error.field(field)
}

/// The error of a child's failure envelope, `field` pointed into the batch. The element's `reason` is its own: an item that
/// stopped midway is its subject's `<SUBJECT>_INCOMPLETE` (`INIT_INCOMPLETE`, `EVIDENCE_INCOMPLETE`, …) with the refusal's code as its reason (spec 8.3.2, 11.11), and the batch is `BATCH_INCOMPLETE`.
fn error_of(envelope: &Value, map: &DocMap, prefix: &str) -> CliError {
    let body = &envelope["error"];
    let row = body["code"].as_str().and_then(crate::cli_error::code_info);
    let code = row.map_or("INTERNAL", |info| info.code);
    let mut error = crate::cli_error::failed(code, body["message"].as_str().unwrap_or("the element failed without a message")).hint(atip::Hint::text(body["hint"].as_str().unwrap_or("run the element on its own to see its output")));
    if let Some(reason) = row.zip(body["reason"].as_str()).and_then(|(info, reason)| info.find_reason(reason)) {
        error = error.reason(reason.reason);
    }
    if let Some(field) = body["field"].as_str() {
        error = error.field(field);
    }
    if let Some(received) = body["received"].as_str() {
        error = error.received(received);
    }
    if let Some(values) = body["expected"].as_array() {
        error = error.expected(values.iter().filter_map(Value::as_str));
    }
    if let Some(values) = body["suggestions"].as_array() {
        error = error.suggestions(values.iter().filter_map(Value::as_str));
    }
    pointed(error, map, prefix)
}

struct Child {
    exit: i32,
    envelope: Option<Value>,
    stderr: String,
}

/// One `canon … --json` child run with no stdin.
fn spawn(exe: &std::path::Path, argv: &[String], extra: &[&str]) -> Child {
    // The extra flags go before a bare `--`, which starts the operands.
    let at = argv.iter().position(|t| t == "--").unwrap_or(argv.len());
    let output = std::process::Command::new(exe).args(&argv[..at]).args(extra).args(&argv[at..]).stdin(Stdio::null()).output();
    match output {
        Ok(out) => Child { exit: out.status.code().unwrap_or(-1), envelope: serde_json::from_slice(&out.stdout).ok(), stderr: String::from_utf8_lossy(&out.stderr).trim().to_string() },
        Err(e) => Child { exit: -1, envelope: None, stderr: format!("could not start canon: {e}") },
    }
}

/// The error of a child that produced no failure document: a bug in canon, whatever the element was.
fn crashed(child: &Child) -> CliError {
    let message = if child.stderr.is_empty() { format!("the element's run ended with exit {} and no error document", child.exit) } else { format!("the element's run ended with exit {}: {}", child.exit, child.stderr) };
    crate::cli_error::failed("INTERNAL", message).hint(atip::Hint::text("run the element on its own to see its output, and report what it prints at https://github.com/journeyWorker/canon/issues"))
}

/// The error of a batch that stopped at element `index` (spec 11.11): `BATCH_INCOMPLETE`, `field` exactly `/<index>`, which
/// says where and why, while `data.items[index].error` keeps the element's own error (its code, `field` a pointer
/// deeper into the document).
fn incomplete(element: &CliError, index: usize) -> CliError {
    crate::cli_error::failed("BATCH_INCOMPLETE", format!("the batch stopped at element {index}: {}: {}; the elements before it were applied and the ones after it were skipped", element.code(), element.message())).hint(atip::Hint::text("`data.items` says what each element did: fix the failed one, then run the batch again (the written ones report `unchanged`)"))
        .field(format!("/{index}"))
}

#[expect(clippy::too_many_arguments, reason = "the pieces of one batch run, each already computed by `expand`")]
fn run_batch(root: &Command, leaf: &Leaf, base: &Base<'_>, map: &DocMap, lexed: &Lexed, program: OsString, items: Vec<Item>, json: bool) -> Expanded {
    let command_name = leaf.command();
    let exit_refused = |error: CliError| Expanded::Exit(ExitCode::from(error.emit(&command_name, json)));
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => return exit_refused(crate::cli_error::failed("INTERNAL", format!("canon cannot find its own executable to run the batch: {e}")).hint(atip::Hint::text("run the elements one by one instead"))),
    };
    let wants_json = has_flag(lexed, "json");
    // `--fields` is read against the output the invocation selects, and the output of a batch declares no `fields` (spec 6.10):
    // refused before any element is planned, so no element is run and nothing is written.
    if has_flag(lexed, "fields") {
        return exit_refused(refused("INPUT_INVALID", format!("`{command_name}` takes no `--fields` with a batch: the output of a batch declares no fields"), "drop `--fields`, or run one element at a time with it").reason("VALIDATOR").field("--fields"));
    }

    // Preflight: steps 1 to 6 of every element before the first write. It reads no state, so an element may name an
    // object an earlier element creates; what the state refuses is the failure of that element when it runs.
    let mut argvs: Vec<Vec<String>> = Vec::with_capacity(items.len());
    let mut argv_checked = false;
    for (i, item) in items.iter().enumerate() {
        let prefix = format!("/{i}");
        let members = match item {
            Item::Object(members) => members,
            Item::Other(value) => return exit_refused(refused("INPUT_INVALID", format!("`{prefix}` must be an object, not {}", type_name(value)), SCHEMA_HINT).reason("NOT_OBJECT").field(prefix).received(value.to_string())),
        };
        let found = match settings(leaf, members, &prefix) {
            Ok(found) => found,
            Err(error) => return exit_refused(error),
        };
        // The command line is the same for every element: its parse failure answers at the first element that gets past step 2.
        if !std::mem::replace(&mut argv_checked, true) && argv_fails(root, &base.kept) {
            return argv_alone(program, base);
        }
        let argv = match assemble(leaf, base, &found, &prefix) {
            Ok(argv) => argv,
            Err(error) => return exit_refused(error),
        };
        let mut matches = match parse_element(root, &argv) {
            Ok(matches) => matches,
            Err(error) => return exit_refused(pointed(error, map, &prefix)),
        };
        // Preflight is the whole stateless stage (spec 11.11, 10.8.3): required, domains, constraints, validators, on every element,
        // so a stateless fault anywhere refuses the batch with exit 2 before the first element writes.
        let parsed = matches.clone();
        if let Ok(cli) = <crate::cli::Cli as clap::FromArgMatches>::from_arg_matches_mut(&mut matches) {
            if let Some((_, error)) = crate::validators::refusal(&cli, root, &parsed) {
                return exit_refused(pointed(error, map, &prefix));
            }
        }
        argvs.push(argv);
    }

    // Run in order; the first failure stops the run.
    let mut report: Vec<BatchItem<Value>> = Vec::with_capacity(argvs.len());
    let mut failure: Option<CliError> = None;
    for (i, argv) in argvs.iter().enumerate() {
        if failure.is_some() {
            report.push(BatchItem { index: i, status: ItemStatus::Skipped, data: None, error: None });
            continue;
        }
        let child = spawn(&exe, argv, if wants_json { &[] } else { &["--json"] });
        let prefix = format!("/{i}");
        match &child.envelope {
            Some(envelope) if envelope["ok"] == true && child.exit == 0 => {
                // `unchanged` is a member of the report, or of `meta.x-canon` for a report that cannot take one.
                let unchanged = envelope["data"]["unchanged"] == true || envelope["meta"]["x-canon"]["unchanged"] == true;
                let status = if unchanged { ItemStatus::Unchanged } else { ItemStatus::Written };
                report.push(BatchItem { index: i, status, data: Some(envelope["data"].clone()), error: None });
            }
            envelope => {
                let error = match envelope {
                    Some(envelope) if envelope["ok"] == false => error_of(envelope, map, &prefix),
                    _ => crashed(&child),
                };
                report.push(BatchItem { index: i, status: ItemStatus::Failed, data: None, error: Some(serde_json::to_value(error.body()).expect("an error body serializes")) });
                failure = Some(incomplete(&error, i));
            }
        }
    }
    if json {
        let data = BatchReport { items: report };
        return Expanded::Exit(ExitCode::from(match &failure {
            Some(error) => error.emit_with_data(&command_name, true, &data),
            // The contract's batch report is closed (`items` and nothing else): a batch whose elements are all `unchanged` says so by their statuses, not by a member of `data`.
            None => {
                crate::json_out::data(&command_name, &data);
                0
            }
        }));
    }
    for item in &report {
        let status = serde_json::to_value(item.status).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
        println!("{command_name}: [{}] {status}", item.index);
    }
    match failure {
        Some(error) => {
            eprintln!("{}", error.human_text());
            Expanded::Exit(ExitCode::from(error.exit()))
        }
        None => Expanded::Exit(ExitCode::SUCCESS),
    }
}

// ---------------------------------------------------------------- spec

/// `<Name>Input` for the leaf `path` (`evidence add` → `EvidenceAddInput`).
pub fn schema_name(path: &str) -> String {
    let mut name = String::new();
    for word in path.split([' ', '-']) {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            name.extend(first.to_uppercase());
            name.push_str(chars.as_str());
        }
    }
    name + "Input"
}

/// Splits an example line like a shell would for the examples canon ships:
/// whitespace separates, double quotes group.
fn words(line: &str) -> Vec<String> {
    let (mut out, mut current, mut quoted, mut any) = (Vec::new(), String::new(), false, false);
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut current));
                    any = false;
                }
            }
            c => {
                current.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(current);
    }
    out
}

/// The document equivalent to the leaf's example command line: its options by
/// document key, its operands as `operands`; the globals are left out.
pub fn example_document(cmd: &Command, leaf: &Leaf) -> Option<Value> {
    let line = crate::schema::example_for(&leaf.path.join(" "))?;
    let tokens: Vec<String> = words(line).into_iter().skip(1).collect();
    let lexed = lex(cmd, &leaf.path, &tokens);
    let mut object = Map::new();
    if !lexed.positionals.is_empty() {
        object.insert("operands".to_string(), json!(lexed.positionals));
    }
    for opt in &lexed.opts {
        let Some(key) = opt.long.as_deref().and_then(|long| leaf.keys.iter().find(|k| k.long == long)) else { continue };
        let value = match (key.kind, &opt.value) {
            (Kind::Flag, _) => json!(true),
            (Kind::Count, _) => json!(lexed.opts.iter().filter(|o| o.long.as_deref() == Some(key.long.as_str())).count()),
            (Kind::Value, Some(v)) => match v.parse::<i64>() {
                Ok(n) if key.spec.integer => json!(n),
                _ => json!(v),
            },
            (Kind::Value, None) => continue,
        };
        match (key.repeatable, object.get_mut(&key.key)) {
            (true, Some(Value::Array(values))) => values.push(value),
            (true, _) => {
                object.insert(key.key.clone(), json!([value]));
            }
            (false, _) => {
                object.insert(key.key.clone(), value);
            }
        }
    }
    Some(Value::Object(object))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> DocMap {
        DocMap { fields: Vec::new(), operand_names: Vec::new(), operands_on_cmdline: false }
    }

    /// atip.midway.08: a batch element that stops midway is `failed` with its `<SUBJECT>_INCOMPLETE` and its reason as its own error, the
    /// batch is `BATCH_INCOMPLETE` (spec 8.3.2, 11.11); a reason the registry does not hold under the code is not carried.
    #[test]
    fn atip_midway_08_an_element_that_stopped_midway_keeps_its_code_and_reason_in_its_item_error() {
        let child = json!({"ok": false, "error": {"code": "INIT_INCOMPLETE", "reason": "SKILLS_SOURCE_NOT_FOUND", "message": "wrote canon.yaml, then the install was refused", "retryable": false}});
        let element = error_of(&child, &map(), "/items/0");
        assert_eq!((element.code(), element.reason_name(), element.exit(), element.retryable()), ("INIT_INCOMPLETE", Some("SKILLS_SOURCE_NOT_FOUND"), 1, false));
        let item = serde_json::to_value(element.body()).expect("an error body serializes");
        assert_eq!((item["code"].clone(), item["reason"].clone()), (json!("INIT_INCOMPLETE"), json!("SKILLS_SOURCE_NOT_FOUND")), "{item}");
        let batch = incomplete(&element, 0);
        assert_eq!((batch.code(), batch.exit()), ("BATCH_INCOMPLETE", 1));
        assert!(batch.message().contains("INIT_INCOMPLETE"), "{}", batch.message());
        let made_up = json!({"ok": false, "error": {"code": "INIT_INCOMPLETE", "reason": "MADE_UP", "message": "m", "retryable": false}});
        assert_eq!(error_of(&made_up, &map(), "/items/0").reason_name(), None, "an unregistered reason is dropped, so the item error stays one the registry holds");
        let plain = json!({"ok": false, "error": {"code": "WRITE_FAILED", "message": "m", "retryable": false}});
        assert_eq!(error_of(&plain, &map(), "/items/0").reason_name(), None);
    }
}
