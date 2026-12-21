//! The Rust port of `packages/core/src/deployment/` (`compose-update.ts`, `env-flag.ts`,
//! `self-update.ts`).
//!
//! Patterns run on `regress`, a JavaScript-compatible regex engine, so `\s`, `\w`, `$` and the
//! `i` and `m` flags read text as V8 does. Structured arguments arrive as `serde_json::Value` and
//! are read the way JS reads them: a missing property is `undefined`, reading one off `null` or
//! `undefined` throws a `TypeError`, and `??`, `||` and `if (x)` follow JS truthiness.

#![forbid(unsafe_code)]

use std::sync::LazyLock;

use regress::Regex;
use serde_json::{Map, Value, json};

use crate::js;

const OFFICIAL_REPO_URL: &str = "https://github.com/elie222/rakazo";
const OFFICIAL_REPO_URLS: [&str; 2] = [OFFICIAL_REPO_URL, "https://github.com/rakazobot/rakazo"];
const DEFAULT_UPDATE_REMOTE: &str = "origin";
const LOCAL_IMAGE_TAG: &str = "local";
const DEFAULT_COMPOSE_PROJECT_NAME: &str = "rakazo-prod";
const COMPOSE_PROJECT_NAME_ENV: &str = "COMPOSE_PROJECT_NAME";
const COMPOSE_PROJECT_NAME_OVERRIDE_ENV: &str = "RAKAZO_COMPOSE_PROJECT_NAME";
const RECREATED_SERVICES: [&str; 3] = ["api", "worker", "web"];
const RESTART_SUPERVISOR_ENV: &str = "RAKAZO_UPDATE_RESTART_SUPERVISOR";

struct Patterns {
    image_tag: Regex,
    image_name_segment: Regex,
    image_host: Regex,
    commit: Regex,
    env_key: Regex,
    env_value: Regex,
    release_tag: Regex,
    compose_project_name: Regex,
    env_assignment: Regex,
    scp_like: Regex,
    safe_path_segment: Regex,
    branch_reject: Regex,
    git_commit: Regex,
}

fn compile(pattern: &str, flags: &str) -> Result<Regex, String> {
    Regex::with_flags(pattern, flags)
        .map_err(|error| format!("SyntaxError: Invalid regular expression: {error}"))
}

fn build_patterns() -> Result<Patterns, String> {
    Ok(Patterns {
        image_tag: compile(r"^[A-Za-z0-9_][A-Za-z0-9._-]{0,127}$", "")?,
        image_name_segment: compile(r"^[a-z0-9]+(?:[._-][a-z0-9]+)*$", "")?,
        image_host: compile(r"^[a-z0-9]+(?:[.-][a-z0-9]+)*(?::[0-9]{1,5})?$", "")?,
        commit: compile(r"^[0-9a-f]{40,64}$", "")?,
        env_key: compile(r"^[A-Z][A-Z0-9_]*$", "")?,
        env_value: compile(r"^[A-Za-z0-9._:/@+-]{0,256}$", "")?,
        release_tag: compile(r"^v(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$", "")?,
        compose_project_name: compile(r"^[a-zA-Z0-9][a-zA-Z0-9_-]{0,63}$", "")?,
        env_assignment: compile(
            r#"^(\uFEFF?)[^\S\r\n]*(?:export[^\S\r\n]+)?([\w.-]+)[^\S\r\n]*(?:=[^\S\r\n]*|:[^\S\r\n]+)(?:'(?:\\[\s\S]|[^'\\])*'|"(?:\\[\s\S]|[^"\\])*"|`(?:\\[\s\S]|[^`\\])*`|[^\r\n]*)[^\r\n]*"#,
            "m",
        )?,
        scp_like: compile(
            r"^(?<user>[A-Za-z0-9._-]+)@(?<host>[A-Za-z0-9._-]+):(?<path>[^:]+)$",
            "",
        )?,
        safe_path_segment: compile(r"^[A-Za-z0-9._-]+$", "")?,
        branch_reject: compile(r"[\s~^:?*[\\]", "")?,
        git_commit: compile(r"^[0-9a-f]{40}(?:[0-9a-f]{24})?$", "i")?,
    })
}

static PATTERNS: LazyLock<Result<Patterns, String>> = LazyLock::new(build_patterns);

fn patterns() -> Result<&'static Patterns, String> {
    PATTERNS.as_ref().map_err(Clone::clone)
}

// ---- JS semantics ----------------------------------------------------------------------------

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// `RegExp.prototype.test` on a string, read as UTF-16 code units as V8 reads it.
fn test(re: &Regex, text: &str) -> bool {
    re.find_from_ucs2(&units(text), 0).next().is_some()
}

fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The characters `String.prototype.trim` and `\s` treat as white space.
fn is_js_space(unit: u16) -> bool {
    matches!(
        unit,
        0x09..=0x0D
            | 0x20
            | 0xA0
            | 0x1680
            | 0x2000..=0x200A
            | 0x2028
            | 0x2029
            | 0x202F
            | 0x205F
            | 0x3000
            | 0xFEFF
    )
}

fn trim_units(text: &[u16]) -> &[u16] {
    let start = text
        .iter()
        .position(|&u| !is_js_space(u))
        .unwrap_or(text.len());
    let end = text
        .iter()
        .rposition(|&u| !is_js_space(u))
        .map_or(start, |i| i + 1);
    &text[start..end.max(start)]
}

fn trim_end_units(text: &[u16]) -> &[u16] {
    let end = text
        .iter()
        .rposition(|&u| !is_js_space(u))
        .map_or(0, |i| i + 1);
    &text[..end]
}

fn trim(text: &str) -> String {
    String::from_utf16_lossy(trim_units(&units(text)))
}

fn type_error(message: String) -> String {
    format!("TypeError: {message}")
}

fn describe(value: &Value) -> &'static str {
    if js::is_undefined(value) {
        "undefined"
    } else {
        "null"
    }
}

fn is_nullish(value: &Value) -> bool {
    value.is_null() || js::is_undefined(value)
}

/// `value.key`: `undefined` when absent, a `TypeError` on `null` or `undefined`.
fn prop(value: &Value, key: &str) -> Result<Value, String> {
    match value {
        Value::Object(map) if !js::is_undefined(value) => {
            Ok(map.get(key).cloned().unwrap_or_else(js::undefined))
        }
        Value::Null | Value::Object(_) => Err(type_error(format!(
            "Cannot read properties of {} (reading '{key}')",
            describe(value)
        ))),
        Value::Array(items) if key == "length" => Ok(Value::from(items.len())),
        Value::String(text) if key == "length" => Ok(Value::from(js_length(text))),
        _ => Ok(js::undefined()),
    }
}

/// `a ?? b`.
fn or_default(value: Value, default: impl FnOnce() -> Value) -> Value {
    if is_nullish(&value) { default() } else { value }
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Number(_) => js::as_number(value).is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::Object(_) if js::is_undefined(value) => false,
        Value::Object(_) => js::as_number(value).is_none_or(|n| n != 0.0 && !n.is_nan()),
        Value::Array(_) => true,
    }
}

/// `String(value)`, as a template literal converts it.
fn to_js_string(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::String(s) => s.clone(),
        Value::Number(_) => js::number_to_string(js::as_number(value).unwrap_or(f64::NAN)),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if is_nullish(item) {
                    String::new()
                } else {
                    to_js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) if js::is_undefined(value) => "undefined".into(),
        Value::Object(_) => match js::as_number(value) {
            Some(n) => js::number_to_string(n),
            None => match js::string_units(value) {
                Some(u) => String::from_utf16_lossy(&u),
                None => "[object Object]".into(),
            },
        },
    }
}

/// `value === other` for the values the deployment code compares.
fn strict_equals(value: &Value, other: &Value) -> bool {
    match (js::as_number(value), js::as_number(other)) {
        (Some(a), Some(b)) => a == b,
        (None, None) => value == other,
        _ => false,
    }
}

/// `[...value]`: the items of an array, a `TypeError` for anything else not iterable.
fn spread(value: &Value) -> Result<Vec<Value>, String> {
    match value {
        Value::Array(items) => Ok(items.clone()),
        Value::String(text) => Ok(text.chars().map(|c| Value::String(c.to_string())).collect()),
        _ if is_nullish(value) => Err(type_error(format!("{} is not iterable", describe(value)))),
        _ => Err(type_error("object is not iterable".into())),
    }
}

/// `value?.trim()` for a value that should be a string.
fn optional_trim(value: &Value, name: &str) -> Result<Option<String>, String> {
    match value {
        Value::String(text) => Ok(Some(trim(text))),
        _ if is_nullish(value) => Ok(None),
        _ => Err(type_error(format!("{name}.trim is not a function"))),
    }
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|s| (*s).to_string()).collect()
}

// ---- compose-update.ts ------------------------------------------------------------------------

/// Port of `isValidImageTag` (`packages/core/src/deployment/compose-update.ts:56`).
pub fn is_valid_image_tag(tag: String) -> Result<bool, String> {
    Ok(test(&patterns()?.image_tag, &tag))
}

/// Port of `isValidImageName` (`packages/core/src/deployment/compose-update.ts:60`).
pub fn is_valid_image_name(name: String) -> Result<bool, String> {
    let p = patterns()?;
    let length = js_length(&name);
    if length == 0 || length > 200 {
        return Ok(false);
    }
    let segments: Vec<&str> = name.split('/').collect();
    let first = segments[0];
    let has_host = segments.len() > 1 && (first.contains('.') || first.contains(':'));
    if has_host && !test(&p.image_host, first) {
        return Ok(false);
    }
    let skip = usize::from(has_host);
    Ok(segments[skip..]
        .iter()
        .all(|segment| test(&p.image_name_segment, segment)))
}

/// Port of `isValidComposeProjectName` (`packages/core/src/deployment/compose-update.ts:69`).
pub fn is_valid_compose_project_name(name: String) -> Result<bool, String> {
    Ok(test(&patterns()?.compose_project_name, &name))
}

/// Port of `resolveComposeProjectName` (`packages/core/src/deployment/compose-update.ts:79`).
pub fn resolve_compose_project_name(env: serde_json::Value) -> Result<String, String> {
    let injected = optional_trim(
        &prop(&env, COMPOSE_PROJECT_NAME_ENV)?,
        "env[COMPOSE_PROJECT_NAME_ENV]",
    )?
    .unwrap_or_default();
    let override_name = optional_trim(
        &prop(&env, COMPOSE_PROJECT_NAME_OVERRIDE_ENV)?,
        "env[COMPOSE_PROJECT_NAME_OVERRIDE_ENV]",
    )?
    .unwrap_or_default();
    let candidate = if injected.is_empty() {
        override_name
    } else {
        injected
    };
    if candidate.is_empty() {
        return Ok(DEFAULT_COMPOSE_PROJECT_NAME.to_string());
    }
    if !is_valid_compose_project_name(candidate.clone())? {
        return Err(format!(
            "Error: Refusing an unusable Compose project name: {candidate}"
        ));
    }
    Ok(candidate)
}

/// Port of `imageRef` (`packages/core/src/deployment/compose-update.ts:92`).
pub fn image_ref(name: String, tag: String) -> Result<String, String> {
    if !is_valid_image_name(name.clone())? {
        return Err(format!("Error: Refusing an unusable image name: {name}"));
    }
    if !is_valid_image_tag(tag.clone())? {
        return Err(format!("Error: Refusing an unusable image tag: {tag}"));
    }
    Ok(format!("{name}:{tag}"))
}

/// Port of `forkImageTag` (`packages/core/src/deployment/compose-update.ts:103`).
pub fn fork_image_tag(commit: String) -> Result<String, String> {
    if !test(&patterns()?.commit, &commit) {
        return Err("Error: A fork build needs a resolved commit to tag.".into());
    }
    Ok(format!("local-{commit}"))
}

/// Port of `isLocalImageTag` (`packages/core/src/deployment/compose-update.ts:113`).
pub fn is_local_image_tag(tag: String) -> Result<bool, String> {
    Ok(tag == LOCAL_IMAGE_TAG || tag.starts_with(&format!("{LOCAL_IMAGE_TAG}-")))
}

/// Port of `commitImageTag` (`packages/core/src/deployment/compose-update.ts:123`).
pub fn commit_image_tag(commit: String) -> Result<String, String> {
    if !test(&patterns()?.commit, &commit) {
        return Err("Error: A commit tag needs a resolved commit.".into());
    }
    Ok(format!("sha-{commit}"))
}

struct ReleaseTag {
    tag: String,
    major: f64,
    minor: f64,
    patch: f64,
    prerelease: Option<String>,
}

fn parse_release(tag: &str) -> Result<Option<ReleaseTag>, String> {
    let text = units(tag);
    let Some(found) = patterns()?.release_tag.find_from_ucs2(&text, 0).next() else {
        return Ok(None);
    };
    let group = |index: usize| {
        found
            .group(index)
            .map(|range| String::from_utf16_lossy(&text[range]))
    };
    let number = |index: usize| {
        group(index)
            .and_then(|digits| digits.parse::<f64>().ok())
            .unwrap_or(f64::NAN)
    };
    Ok(Some(ReleaseTag {
        tag: tag.to_string(),
        major: number(1),
        minor: number(2),
        patch: number(3),
        prerelease: group(4),
    }))
}

fn release_value(release: &ReleaseTag) -> Value {
    json!({
        "tag": release.tag,
        "major": js::number(release.major),
        "minor": js::number(release.minor),
        "patch": js::number(release.patch),
        "prerelease": release.prerelease,
    })
}

/// Port of `parseReleaseTag` (`packages/core/src/deployment/compose-update.ts:136`).
pub fn parse_release_tag(tag: String) -> Result<Option<serde_json::Value>, String> {
    Ok(parse_release(&tag)?.as_ref().map(release_value))
}

/// `a < b` for the values a prerelease holds.
fn less_than(a: &Value, b: &Value) -> bool {
    match (js::string_units(a), js::string_units(b)) {
        (Some(x), Some(y)) => x < y,
        _ => {
            let number = |v: &Value| {
                if v.is_null() {
                    0.0
                } else if let Value::Bool(b) = v {
                    f64::from(u8::from(*b))
                } else {
                    js::as_number(v).unwrap_or(f64::NAN)
                }
            };
            number(a) < number(b)
        }
    }
}

fn compare_values(a: &Value, b: &Value) -> Result<f64, String> {
    for key in ["major", "minor", "patch"] {
        let (x, y) = (prop(a, key)?, prop(b, key)?);
        if !strict_equals(&x, &y) {
            let n = |v: &Value| js::as_number(v).unwrap_or(f64::NAN);
            return Ok(n(&x) - n(&y));
        }
    }
    let (x, y) = (prop(a, "prerelease")?, prop(b, "prerelease")?);
    if strict_equals(&x, &y) {
        return Ok(0.0);
    }
    if x.is_null() {
        return Ok(1.0);
    }
    if y.is_null() {
        return Ok(-1.0);
    }
    Ok(if less_than(&x, &y) { -1.0 } else { 1.0 })
}

fn compare_releases(a: &ReleaseTag, b: &ReleaseTag) -> f64 {
    if a.major != b.major {
        return a.major - b.major;
    }
    if a.minor != b.minor {
        return a.minor - b.minor;
    }
    if a.patch != b.patch {
        return a.patch - b.patch;
    }
    match (&a.prerelease, &b.prerelease) {
        (x, y) if x == y => 0.0,
        (None, _) => 1.0,
        (_, None) => -1.0,
        (Some(x), Some(y)) => {
            if units(x) < units(y) {
                -1.0
            } else {
                1.0
            }
        }
    }
}

/// Port of `compareReleaseTags` (`packages/core/src/deployment/compose-update.ts:148`).
pub fn compare_release_tags(a: serde_json::Value, b: serde_json::Value) -> Result<f64, String> {
    compare_values(&a, &b)
}

fn strip_peeled(tag: &str) -> &str {
    tag.strip_suffix("^{}").unwrap_or(tag)
}

/// Port of `parseLsRemoteTags` (`packages/core/src/deployment/compose-update.ts:158`).
pub fn parse_ls_remote_tags(stdout: String) -> Result<Vec<String>, String> {
    let mut tags: Vec<String> = Vec::new();
    for line in stdout.split('\n') {
        let Some(field) = line.split('\t').nth(1) else {
            continue;
        };
        let reference = trim(field);
        let Some(rest) = reference.strip_prefix("refs/tags/") else {
            continue;
        };
        let tag = strip_peeled(rest).to_string();
        if !tag.is_empty() && is_valid_image_tag(tag.clone())? && !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    Ok(tags)
}

/// `text.split(/\s+/, 2)` on text that has been trimmed.
fn split_whitespace_two(text: &[u16]) -> (Vec<u16>, Vec<u16>) {
    let mut parts: Vec<Vec<u16>> = vec![Vec::new()];
    let mut in_space = false;
    for &unit in text {
        if is_js_space(unit) {
            if !in_space {
                parts.push(Vec::new());
                in_space = true;
            }
        } else {
            in_space = false;
            if let Some(last) = parts.last_mut() {
                last.push(unit);
            }
        }
    }
    let mut iter = parts.into_iter();
    (
        iter.next().unwrap_or_default(),
        iter.next().unwrap_or_default(),
    )
}

/// Port of `parseLsRemoteReleases` (`packages/core/src/deployment/compose-update.ts:179`).
pub fn parse_ls_remote_releases(stdout: String) -> Result<Vec<serde_json::Value>, String> {
    let p = patterns()?;
    let mut releases: Vec<(String, Option<String>, Option<String>)> = Vec::new();
    for line in stdout.split('\n') {
        let (commit, raw_ref) = split_whitespace_two(trim_units(&units(line)));
        let commit = String::from_utf16_lossy(&commit);
        let raw_ref = String::from_utf16_lossy(&raw_ref);
        if !test(&p.commit, &commit) || !raw_ref.starts_with("refs/tags/") {
            continue;
        }
        let peeled = raw_ref.ends_with("^{}");
        let tag = strip_peeled(&raw_ref["refs/tags/".len()..]).to_string();
        if tag.is_empty() || !test(&p.image_tag, &tag) {
            continue;
        }
        let index = match releases.iter().position(|(t, _, _)| *t == tag) {
            Some(index) => index,
            None => {
                releases.push((tag, None, None));
                releases.len() - 1
            }
        };
        if peeled {
            releases[index].2 = Some(commit);
        } else {
            releases[index].1 = Some(commit);
        }
    }
    Ok(releases
        .into_iter()
        .filter_map(|(tag, direct, peeled)| {
            peeled
                .or(direct)
                .map(|commit| json!({ "tag": tag, "commit": commit }))
        })
        .collect())
}

/// Port of `selectLatestReleaseTag` (`packages/core/src/deployment/compose-update.ts:202`).
pub fn select_latest_release_tag(tags: Vec<String>) -> Result<Option<String>, String> {
    let mut best: Option<ReleaseTag> = None;
    for tag in &tags {
        let Some(parsed) = parse_release(tag)? else {
            continue;
        };
        if parsed.prerelease.is_some() {
            continue;
        }
        if best
            .as_ref()
            .is_none_or(|b| compare_releases(&parsed, b) > 0.0)
        {
            best = Some(parsed);
        }
    }
    Ok(best.map(|b| b.tag))
}

/// Port of `selectLatestRelease` (`packages/core/src/deployment/compose-update.ts:212`).
pub fn select_latest_release(releases: serde_json::Value) -> Result<Value, String> {
    let mut best: Option<(ReleaseTag, Value)> = None;
    for candidate in &spread(&releases)? {
        let tag = to_js_string(&prop(candidate, "tag")?);
        let Some(parsed) = parse_release(&tag)? else {
            continue;
        };
        if parsed.prerelease.is_some() {
            continue;
        }
        if best
            .as_ref()
            .is_none_or(|(b, _)| compare_releases(&parsed, b) > 0.0)
        {
            best = Some((parsed, prop(candidate, "commit")?));
        }
    }
    Ok(best.map_or(
        Value::Null,
        |(release, commit)| json!({ "tag": release.tag, "commit": commit }),
    ))
}

/// Port of `chooseUpdateStrategy` (`packages/core/src/deployment/compose-update.ts:235`).
pub fn choose_update_strategy(input: serde_json::Value) -> Result<serde_json::Value, String> {
    if truthy(&prop(&input, "official")?) {
        return Ok(json!({
            "strategy": "pull",
            "reason": "Official releases are published as images, so the update is a download and restart.",
        }));
    }
    Ok(json!({
        "strategy": "build",
        "reason": "A fork has no published images, so the server builds this update itself. Expect minutes, not seconds.",
    }))
}

/// Port of `resolveExecutionMode` (`packages/core/src/deployment/compose-update.ts:261`).
pub fn resolve_execution_mode(input: serde_json::Value) -> Result<serde_json::Value, String> {
    let is_true = |key: &str| prop(&input, key).map(|v| v == Value::Bool(true));
    if is_true("disabled")? {
        return Ok(
            json!({ "mode": "unavailable", "reason": "Self-update is switched off for this deployment." }),
        );
    }
    if is_true("hasUpdater")? {
        return Ok(json!({ "mode": "sidecar", "reason": null }));
    }
    if is_true("hasCheckout")? {
        return Ok(json!({ "mode": "checkout", "reason": null }));
    }
    Ok(json!({
        "mode": "unavailable",
        "reason": "This deployment has neither an updater sidecar nor a git checkout, so it cannot update itself. Add the `updater` service from infra/compose/docker-compose.prod.yml.",
    }))
}

fn compose_base(target: &Value) -> Result<Vec<Value>, String> {
    let project_name = or_default(prop(target, "projectName")?, || {
        Value::from(DEFAULT_COMPOSE_PROJECT_NAME)
    });
    let name = to_js_string(&project_name);
    if !test(&patterns()?.compose_project_name, &name) {
        return Err(format!(
            "Error: Refusing an unusable Compose project name: {name}"
        ));
    }
    let compose_files = prop(target, "composeFiles")?;
    let length = prop(&compose_files, "length")?;
    if strict_equals(&length, &Value::from(0)) {
        return Err("Error: Refusing a Compose target with no Compose file.".into());
    }
    let mut args = vec![Value::from("compose"), Value::from("-p"), project_name];
    for env_file in spread(&or_default(prop(target, "envFiles")?, || json!([])))? {
        args.push(Value::from("--env-file"));
        args.push(env_file);
    }
    for compose_file in spread(&compose_files)? {
        args.push(Value::from("--file"));
        args.push(compose_file);
    }
    Ok(args)
}

fn target_services(target: &Value) -> Result<Value, String> {
    let services = or_default(prop(target, "services")?, || json!([]));
    let length = js::as_number(&prop(&services, "length")?).unwrap_or(f64::NAN);
    Ok(if length > 0.0 {
        services
    } else {
        json!(RECREATED_SERVICES)
    })
}

fn invocation(args: Vec<Value>) -> Value {
    json!({ "command": "docker", "args": args })
}

/// Port of `composePullArgv` (`packages/core/src/deployment/compose-update.ts:320`).
pub fn compose_pull_argv(
    target: serde_json::Value,
    services: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let services = if js::is_undefined(&services) {
        target_services(&target)?
    } else {
        services
    };
    let mut args = compose_base(&target)?;
    args.push(Value::from("pull"));
    args.extend(spread(&services)?);
    Ok(invocation(args))
}

fn compose_up(target: &Value, options: &Value) -> Result<Value, String> {
    let mut args = compose_base(target)?;
    args.extend(
        [
            "up",
            "--detach",
            "--wait",
            "--wait-timeout",
            "300",
            "--pull",
            "never",
        ]
        .map(Value::from),
    );
    let build = prop(options, "build")? == Value::Bool(true);
    args.push(Value::from(if build { "--build" } else { "--no-build" }));
    let services = prop(options, "services")?;
    let services = if is_nullish(&services) {
        target_services(target)?
    } else {
        services
    };
    args.extend(spread(&services)?);
    Ok(invocation(args))
}

/// Port of `composeUpArgv` (`packages/core/src/deployment/compose-update.ts:327`).
pub fn compose_up_argv(
    target: serde_json::Value,
    options: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let options = if js::is_undefined(&options) {
        json!({})
    } else {
        options
    };
    compose_up(&target, &options)
}

/// Port of `composePsArgv` (`packages/core/src/deployment/compose-update.ts:346`).
pub fn compose_ps_argv(target: serde_json::Value) -> Result<serde_json::Value, String> {
    let mut args = compose_base(&target)?;
    args.extend(["ps", "--format", "json"].map(Value::from));
    Ok(invocation(args))
}

/// Port of `gitStatusArgv` (`packages/core/src/deployment/compose-update.ts:355`).
pub fn git_status_argv() -> Result<Vec<String>, String> {
    Ok(strings(&[
        "--no-optional-locks",
        "-c",
        "core.autocrlf=true",
        "status",
        "--porcelain",
        "--untracked-files=no",
    ]))
}

/// Port of `gitWorktreeContentDiffArgv` (`packages/core/src/deployment/compose-update.ts:367`).
pub fn git_worktree_content_diff_argv() -> Result<Vec<String>, String> {
    Ok(strings(&[
        "--no-optional-locks",
        "-c",
        "core.autocrlf=true",
        "diff",
        "--name-only",
        "--ignore-cr-at-eol",
    ]))
}

/// Port of `gitIndexContentDiffArgv` (`packages/core/src/deployment/compose-update.ts:379`).
pub fn git_index_content_diff_argv() -> Result<Vec<String>, String> {
    Ok(strings(&[
        "--no-optional-locks",
        "-c",
        "core.autocrlf=true",
        "diff",
        "--cached",
        "--name-only",
        "--ignore-cr-at-eol",
    ]))
}

/// Port of `gitUntrackedFilesArgv` (`packages/core/src/deployment/compose-update.ts:392`).
pub fn git_untracked_files_argv() -> Result<Vec<String>, String> {
    Ok(strings(&[
        "--no-optional-locks",
        "ls-files",
        "--others",
        "--exclude-standard",
    ]))
}

/// Port of `parseGitNameOnly` (`packages/core/src/deployment/compose-update.ts:396`).
pub fn parse_git_name_only(stdout: String) -> Result<Vec<String>, String> {
    Ok(stdout
        .split('\n')
        .map(trim)
        .filter(|path| !path.is_empty())
        .collect())
}

fn unique_paths(paths: Vec<Value>) -> Vec<Value> {
    let mut unique: Vec<Value> = Vec::new();
    for path in paths {
        if path == "" || unique.iter().any(|seen| strict_equals(seen, &path)) {
            continue;
        }
        unique.push(path);
    }
    unique
}

/// Port of `resolveTrackedDirtyPaths` (`packages/core/src/deployment/compose-update.ts:417`).
pub fn resolve_tracked_dirty_paths(input: serde_json::Value) -> Result<serde_json::Value, String> {
    let untracked = or_default(prop(&input, "untrackedPaths")?, || json!([]));
    let first = if truthy(&prop(&input, "contentDiffOk")?) {
        "contentChanged"
    } else {
        "porcelainChanged"
    };
    let mut paths = spread(&prop(&input, first)?)?;
    paths.extend(spread(&untracked)?);
    let dirty_paths = unique_paths(paths);
    Ok(json!({ "dirty": !dirty_paths.is_empty(), "dirtyPaths": dirty_paths }))
}

fn step(id: &str, label: &str, command: &Value, args: &Value) -> Value {
    json!({ "id": id, "label": label, "command": command, "args": args })
}

/// Port of `composeUpdatePlan` (`packages/core/src/deployment/compose-update.ts:469`).
pub fn compose_update_plan(input: serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    let mut steps = Vec::new();
    let target = prop(&input, "target")?;
    if prop(&input, "strategy")? == "build" {
        let remote = or_default(prop(&input, "remote")?, || {
            Value::from(DEFAULT_UPDATE_REMOTE)
        });
        let branch = or_default(prop(&input, "branch")?, || Value::from("main"));
        let repo_url = prop(&input, "repoUrl")?;
        if prop(&input, "repointRemote")? == Value::Bool(true) && truthy(&repo_url) {
            steps.push(json!({
                "id": "remote",
                "label": "Point the checkout at the chosen repository",
                "command": "git",
                "args": [Value::from("remote"), Value::from("set-url"), remote.clone(), repo_url],
            }));
        }
        let git = Value::from("git");
        steps.push(step(
            "fetch",
            "Fetch the latest commits",
            &git,
            &json!(["fetch", remote, branch]),
        ));
        steps.push(step(
            "checkout",
            &format!("Check out {}", to_js_string(&branch)),
            &git,
            &json!(["checkout", branch]),
        ));
        steps.push(step(
            "merge",
            "Fast-forward to the fetched commit",
            &git,
            &json!([
                "merge",
                "--ff-only",
                format!("{}/{}", to_js_string(&remote), to_js_string(&branch))
            ]),
        ));
        let up = compose_up(&target, &json!({ "build": true }))?;
        steps.push(step(
            "recreate",
            "Build the new images and recreate the services",
            &up["command"],
            &up["args"],
        ));
        return Ok(steps);
    }
    let pull = compose_pull_argv(target.clone(), js::undefined())?;
    let up = compose_up(&target, &json!({}))?;
    steps.push(step(
        "pull",
        "Download the new images",
        &pull["command"],
        &pull["args"],
    ));
    steps.push(step(
        "recreate",
        "Recreate the services",
        &up["command"],
        &up["args"],
    ));
    Ok(steps)
}

/// Port of `rollbackTarget` (`packages/core/src/deployment/compose-update.ts:528`).
pub fn rollback_target(input: serde_json::Value) -> Result<serde_json::Value, String> {
    let previous = prop(&input, "previousTag")?;
    let current = prop(&input, "currentTag")?;
    if !truthy(&previous) {
        return Ok(
            json!({ "error": "No previous image tag was recorded, so there is nothing to roll back to." }),
        );
    }
    if !test(&patterns()?.image_tag, &to_js_string(&previous)) {
        return Ok(json!({ "error": "The recorded previous image tag is not a usable tag." }));
    }
    if strict_equals(&previous, &current) {
        return Ok(json!({ "error": "The previous image tag is the one already running." }));
    }
    Ok(json!({ "tag": previous }))
}

/// Object keys in the order `Object.entries` gives them: integer-like keys first, ascending.
fn entries(object: &Map<String, Value>) -> Vec<(String, Value)> {
    let index = |key: &str| {
        key.parse::<u32>()
            .ok()
            .filter(|n| *n != u32::MAX && n.to_string() == key)
    };
    let mut numeric: Vec<(u32, String, Value)> = Vec::new();
    let mut named: Vec<(String, Value)> = Vec::new();
    for (key, value) in object {
        match index(key) {
            Some(n) => numeric.push((n, key.clone(), value.clone())),
            None => named.push((key.clone(), value.clone())),
        }
    }
    numeric.sort_by_key(|(n, _, _)| *n);
    numeric
        .into_iter()
        .map(|(_, k, v)| (k, v))
        .chain(named)
        .collect()
}

/// Port of `upsertEnvAssignments` (`packages/core/src/deployment/compose-update.ts:551`).
pub fn upsert_env_assignments(
    contents: String,
    assignments: serde_json::Value,
) -> Result<String, String> {
    let p = patterns()?;
    let pairs = match &assignments {
        Value::Object(map) if !js::is_undefined(&assignments) => entries(map),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        Value::Null | Value::Object(_) => {
            return Err(type_error(
                "Cannot convert undefined or null to object".into(),
            ));
        }
        Value::String(text) => units(text)
            .iter()
            .enumerate()
            .map(|(i, unit)| (i.to_string(), js::utf16_string(&[*unit])))
            .collect(),
        _ => Vec::new(),
    };
    for (key, value) in &pairs {
        if !test(&p.env_key, key) {
            return Err(format!("Error: Refusing to write the env key {key}."));
        }
        if !test(&p.env_value, &to_js_string(value)) {
            return Err(format!("Error: Refusing to write the value of {key}."));
        }
    }
    let newline = if contents.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut pending: Vec<(String, Value)> = pairs.clone();
    let text = units(&contents);
    let mut replaced: Vec<u16> = Vec::with_capacity(text.len());
    let mut copied = 0;
    let mut last_index = 0;
    while last_index <= text.len() {
        let Some(found) = p.env_assignment.find_from_ucs2(&text, last_index).next() else {
            break;
        };
        let range = found.range();
        replaced.extend_from_slice(&text[copied..range.start]);
        let bom = found.group(1).map_or(&[][..], |r| &text[r]);
        let key = found.group(2).map_or(&[][..], |r| &text[r]);
        let key_text = String::from_utf16_lossy(key);
        match pairs.iter().find(|(k, _)| units(k) == key) {
            Some((_, value)) => {
                pending.retain(|(k, _)| *k != key_text);
                replaced.extend_from_slice(bom);
                replaced.extend(units(&format!("{key_text}={}", to_js_string(value))));
            }
            None => replaced.extend_from_slice(&text[range.clone()]),
        }
        copied = range.end;
        last_index = if range.is_empty() {
            range.end + 1
        } else {
            range.end
        };
    }
    replaced.extend_from_slice(&text[copied.min(text.len())..]);
    let replaced = String::from_utf16_lossy(&replaced);
    let mut next: Vec<String> = replaced
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_string())
        .collect();
    if !pending.is_empty() {
        while next.last().is_some_and(String::is_empty) {
            next.pop();
        }
        if !next.is_empty() {
            next.push(String::new());
        }
        for (key, value) in &pending {
            next.push(format!("{key}={}", to_js_string(value)));
        }
    }
    let rendered = next.join(newline);
    Ok(if rendered.ends_with(newline) {
        rendered
    } else {
        format!("{rendered}{newline}")
    })
}

/// Port of `validateUpdateRequest` (`packages/core/src/deployment/compose-update.ts:594`).
pub fn validate_update_request(input: serde_json::Value) -> Result<serde_json::Value, String> {
    let Value::String(repo_url) = prop(&input, "repoUrl")? else {
        return Ok(json!({ "error": "A repository URL is required." }));
    };
    let Value::String(branch) = prop(&input, "branch")? else {
        return Ok(json!({ "error": "A branch is required." }));
    };
    let url = match normalize_repo(&repo_url)? {
        Ok(url) => url,
        Err(error) => return Ok(json!({ "error": error })),
    };
    let branch = match normalize_branch(&branch)? {
        Ok(branch) => branch,
        Err(error) => return Ok(json!({ "error": error })),
    };
    let official = is_official_repo_url(url.clone())?;
    Ok(json!({ "request": { "repoUrl": url, "branch": branch, "official": official } }))
}

// ---- env-flag.ts ------------------------------------------------------------------------------

/// Port of `parseEnvFlag` (`packages/core/src/deployment/env-flag.ts:6`).
pub fn parse_env_flag(
    name: String,
    value: Option<String>,
    default_value: bool,
) -> Result<bool, String> {
    let normalized = value.map(|v| trim(&v).to_lowercase()).unwrap_or_default();
    match normalized.as_str() {
        "" => Ok(default_value),
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(format!("Error: {name} must be true or false")),
    }
}

// ---- self-update.ts ---------------------------------------------------------------------------

fn has_unsafe_character(value: &str) -> bool {
    value
        .chars()
        .any(|c| u32::from(c) <= 0x20 || u32::from(c) == 0x7f)
}

fn normalize_repo_path(raw: &str) -> Result<Option<String>, String> {
    let p = patterns()?;
    let segments: Vec<&str> = raw.split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() < 2 {
        return Ok(None);
    }
    if segments
        .iter()
        .any(|s| !test(&p.safe_path_segment, s) || *s == "." || *s == "..")
    {
        return Ok(None);
    }
    Ok(Some(segments.join("/")))
}

struct ScpLike {
    user: String,
    host: String,
    path: String,
}

fn scp_like(text: &str) -> Result<Option<ScpLike>, String> {
    let u = units(text);
    let Some(found) = patterns()?.scp_like.find_from_ucs2(&u, 0).next() else {
        return Ok(None);
    };
    let group = |name: &str| {
        found
            .named_group(name)
            .map_or(String::new(), |r| String::from_utf16_lossy(&u[r]))
    };
    Ok(Some(ScpLike {
        user: group("user"),
        host: group("host"),
        path: group("path"),
    }))
}

/// `normalizeRepoUrl`, with its `{ error }` result as `Err` of the inner result.
fn normalize_repo(input: &str) -> Result<Result<String, &'static str>, String> {
    let trimmed = trim(input);
    if trimmed.is_empty() {
        return Ok(Err("A repository URL is required."));
    }
    if js_length(&trimmed) > 400 {
        return Ok(Err("That repository URL is too long."));
    }
    if has_unsafe_character(&trimmed) {
        return Ok(Err(
            "A repository URL cannot contain spaces or control characters.",
        ));
    }
    if trimmed.starts_with('-') {
        return Ok(Err("A repository URL cannot start with a dash."));
    }
    if let Some(scp) = scp_like(&trimmed)? {
        return Ok(match normalize_repo_path(&scp.path)? {
            None => Err("That does not look like a git repository path."),
            Some(path) => Ok(format!("{}@{}:{path}", scp.user, scp.host)),
        });
    }
    let Ok(url) = url::Url::parse(&trimmed) else {
        return Ok(Err("Enter an https:// or ssh:// git URL."));
    };
    let scheme = url.scheme();
    if scheme != "https" && scheme != "ssh" {
        return Ok(Err("Only https:// and ssh:// git remotes are allowed."));
    }
    let hostname = url.host_str().unwrap_or("");
    if hostname.is_empty() {
        return Ok(Err("That URL has no host."));
    }
    let password = url.password().unwrap_or("");
    let username = url.username();
    if !password.is_empty() || (scheme == "https" && !username.is_empty()) {
        return Ok(Err("Do not put credentials in the repository URL."));
    }
    if scheme == "ssh" && !username.is_empty() && !test(&patterns()?.safe_path_segment, username) {
        return Ok(Err("That SSH username has unsupported characters."));
    }
    if url.query().is_some_and(|q| !q.is_empty()) || url.fragment().is_some_and(|f| !f.is_empty()) {
        return Ok(Err(
            "A repository URL cannot carry a query string or fragment.",
        ));
    }
    let Some(path) = normalize_repo_path(url.path())? else {
        return Ok(Err("That does not look like a git repository path."));
    };
    let credentials = if username.is_empty() {
        String::new()
    } else {
        format!("{username}@")
    };
    let port = url.port().map_or(String::new(), |port| format!(":{port}"));
    Ok(Ok(format!(
        "{scheme}://{credentials}{hostname}{port}/{path}"
    )))
}

/// Port of `normalizeRepoUrl` (`packages/core/src/deployment/self-update.ts:32`).
pub fn normalize_repo_url(input: String) -> Result<serde_json::Value, String> {
    Ok(match normalize_repo(&input)? {
        Ok(url) => json!({ "url": url }),
        Err(error) => json!({ "error": error }),
    })
}

/// Port of `repoIdentity` (`packages/core/src/deployment/self-update.ts:88`).
pub fn repo_identity(url: String) -> Result<Option<String>, String> {
    let Ok(normalized) = normalize_repo(&url)? else {
        return Ok(None);
    };
    let scp = scp_like(&normalized)?;
    let parsed = url::Url::parse(&normalized).ok();
    let host = match &scp {
        Some(scp) => Some(scp.host.clone()),
        None => parsed
            .as_ref()
            .map(|u| u.host_str().unwrap_or("").to_string()),
    };
    let path = match &scp {
        Some(scp) => Some(scp.path.clone()),
        None => parsed
            .as_ref()
            .map(|u| u.path().trim_start_matches('/').to_string()),
    };
    let (Some(host), Some(path)) = (host, path) else {
        return Ok(None);
    };
    let path = path.strip_suffix(".git").unwrap_or(&path);
    Ok(Some(format!("{host}/{path}").to_lowercase()))
}

/// Port of `isOfficialRepoUrl` (`packages/core/src/deployment/self-update.ts:115`).
pub fn is_official_repo_url(url: String) -> Result<bool, String> {
    let Some(identity) = repo_identity(url)? else {
        return Ok(false);
    };
    for official in OFFICIAL_REPO_URLS {
        if repo_identity(official.to_string())?.as_deref() == Some(identity.as_str()) {
            return Ok(true);
        }
    }
    Ok(false)
}

const BRANCH_REJECTED: &str = "That branch name has characters git rejects.";

fn normalize_branch(input: &str) -> Result<Result<String, &'static str>, String> {
    let branch = trim(input);
    if branch.is_empty() {
        return Ok(Err("A branch name is required."));
    }
    if js_length(&branch) > 200 {
        return Ok(Err("That branch name is too long."));
    }
    if has_unsafe_character(&branch) || test(&patterns()?.branch_reject, &branch) {
        return Ok(Err(BRANCH_REJECTED));
    }
    if branch.starts_with('-') {
        return Ok(Err("A branch name cannot start with a dash."));
    }
    if branch.contains("..") || branch.contains("@{") {
        return Ok(Err(BRANCH_REJECTED));
    }
    if branch == "@"
        || branch.ends_with('.')
        || branch.starts_with('/')
        || branch.ends_with('/')
        || branch.contains("//")
        || branch.split('/').any(|c| c.starts_with('.'))
        || branch.split('/').any(|c| c.ends_with(".lock"))
    {
        return Ok(Err(BRANCH_REJECTED));
    }
    Ok(Ok(branch))
}

/// Port of `normalizeUpdateBranch` (`packages/core/src/deployment/self-update.ts:122`).
pub fn normalize_update_branch(input: String) -> Result<serde_json::Value, String> {
    Ok(match normalize_branch(&input)? {
        Ok(branch) => json!({ "branch": branch }),
        Err(error) => json!({ "error": error }),
    })
}

/// Port of `isGitCommit` (`packages/core/src/deployment/self-update.ts:147`).
pub fn is_git_commit(value: String) -> Result<bool, String> {
    Ok(test(&patterns()?.git_commit, &trim(&value)))
}

/// Port of `parseGitStatusPorcelain` (`packages/core/src/deployment/self-update.ts:157`).
pub fn parse_git_status_porcelain(stdout: String) -> Result<serde_json::Value, String> {
    let text = units(&stdout);
    let changed: Vec<Value> = text
        .split(|&u| u == u16::from(b'\n'))
        .map(trim_end_units)
        .filter(|line| !trim_units(line).is_empty())
        .map(|line| trim_units(line.get(3..).unwrap_or(&[])).to_vec())
        .filter(|path| !path.is_empty())
        .map(|path| js::utf16_string(&path))
        .collect();
    Ok(json!({ "clean": changed.is_empty(), "changed": changed }))
}

/// Port of `detectRestartSupervisor` (`packages/core/src/deployment/self-update.ts:178`).
pub fn detect_restart_supervisor(env: serde_json::Value) -> Result<serde_json::Value, String> {
    let read = |key: &str| -> Result<Option<String>, String> {
        Ok(optional_trim(&prop(&env, key)?, key)?.filter(|v| !v.is_empty()))
    };
    if let Some(declared) = read(RESTART_SUPERVISOR_ENV)? {
        return Ok(json!({ "kind": "declared", "label": declared }));
    }
    if read("INVOCATION_ID")?.is_some() {
        return Ok(json!({ "kind": "systemd", "label": "systemd" }));
    }
    if read("pm_id")?.is_some() || read("PM2_HOME")?.is_some() {
        return Ok(json!({ "kind": "pm2", "label": "pm2" }));
    }
    Ok(json!({ "kind": "none", "label": null }))
}

/// Port of `restartSupervisorAdvice` (`packages/core/src/deployment/self-update.ts:188`).
pub fn restart_supervisor_advice(supervisor: serde_json::Value) -> Result<String, String> {
    if prop(&supervisor, "kind")? != "none" {
        let label = to_js_string(&prop(&supervisor, "label")?);
        return Ok(format!(
            "ALLORA will exit after updating and {label} will start it on the new code."
        ));
    }
    Ok(format!(
        "No process supervisor was detected, so ALLORA will not exit on its own. Restart the API, worker, and web processes yourself, or set {RESTART_SUPERVISOR_ENV} to the supervisor that restarts them (for example \"docker\" with restart: unless-stopped, or run under systemd with Restart=always)."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_release_tags_and_repo_urls() {
        assert_eq!(
            select_latest_release_tag(strings(&["v1.2.3", "v1.10.0", "v2.0.0-rc.1"])),
            Ok(Some("v1.10.0".into()))
        );
        assert_eq!(
            normalize_repo_url("git@github.com:elie222/rakazo.git".into()),
            Ok(json!({ "url": "git@github.com:elie222/rakazo.git" }))
        );
        assert_eq!(
            is_official_repo_url("https://github.com/Elie222/rakazo.git".into()),
            Ok(true)
        );
        assert!(fork_image_tag("abc".into()).is_err());
    }

    #[test]
    fn upserts_env_assignments() {
        assert_eq!(
            upsert_env_assignments("A=1\nB=2\n".into(), json!({ "B": "3", "C": "4" })),
            Ok("A=1\nB=3\n\nC=4\n".into())
        );
    }
}
