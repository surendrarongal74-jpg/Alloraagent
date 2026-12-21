//! The Rust port of `packages/logging/src/redaction.ts`.
//!
//! The rules are JavaScript regular expressions with lookbehind, named groups and named
//! backreferences, compiled from the same pattern text the original builds. They run on
//! `regress`, a JavaScript-compatible engine, over UTF-16 code units in non-Unicode mode, as V8
//! runs a pattern without the `u` flag. `replace_js` reproduces `String.prototype.replace` with a
//! global pattern: matches are found left to right from `lastIndex`, an empty match moves it one
//! code unit on, and lookbehind still sees the text before the search start.

#![forbid(unsafe_code)]

use std::sync::LazyLock;

use regress::{Flags, Match, Regex};
use serde_json::{Map, Value};

const REDACTED: &str = "[Redacted]";
const USER: &str = "[user]";
const REDACT_KEYS: [&str; 21] = [
    "email",
    "prompt",
    "message",
    "messages",
    "body",
    "content",
    "text",
    "blocks",
    "parts",
    "input",
    "output",
    "stdout",
    "stderr",
    "arguments",
    "transcript",
    "completion",
    "html",
    "markdown",
    "query",
    "rawheaders",
    "headers",
];
const TOKEN_BUDGET_KEYS: [&str; 2] = ["requestedmaxtokens", "effectivemaxtokens"];
const SECRET_NAMES: &str = "passw(?:or)?d|secret|token|authorization|cookie|credential|api[_-]?key";

const REDACTED_MARK: &str = "\u{FDD0}";
const USER_MARK: &str = "\u{FDD1}";
const MARKS: &str = "\u{FDD0}\u{FDD1}";
const STRAY_MARK: &str = "\u{FFFD}";
const MAX_QUOTE_ESCAPES: &str = "16";
const ESCAPED_VALUE_MAX: &str = "1024";
const MAX_ROUNDS: usize = 8;
/// Largest integer a JS number holds exactly (`Number.MAX_SAFE_INTEGER`).
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// Fills `${NAME}` placeholders, as the original's template literals do.
fn fill(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (name, value) in vars {
        out = out.replace(&format!("${{{name}}}"), value);
    }
    out
}

fn compile(pattern: &str, flags: &str) -> Result<Regex, String> {
    let flags = Flags::new(flags.chars().map(u32::from));
    Regex::from_unicode(pattern.chars().map(u32::from), flags)
        .map_err(|error| format!("SyntaxError: Invalid regular expression: {error}"))
}

/// Every pattern the original builds, from the same pieces.
struct Patterns {
    secret_key: Regex,
    secret_word: Regex,
    written_marker: Regex,
    mark: Regex,
    invalid_header_value: Regex,
    keyed_secret: Regex,
    bearer: Regex,
    url_credentials: Regex,
    page_share_link: Regex,
    email: Regex,
    emails: Regex,
    bare_secret: Regex,
    bare_secret_candidate: Regex,
    windows_profile_path: Regex,
    posix_profile_path: Regex,
}

fn build_patterns() -> Result<Patterns, String> {
    let world = r"\u00C0-\u1FFF";
    let base: Vec<(&str, &str)> = vec![
        ("SECRET_NAMES", SECRET_NAMES),
        ("REDACTED_MARK", REDACTED_MARK),
        ("MARKS", MARKS),
        ("WORLD", world),
        ("MAX_QUOTE_ESCAPES", MAX_QUOTE_ESCAPES),
        ("ESCAPED_VALUE_MAX", ESCAPED_VALUE_MAX),
    ];
    let windows_name = r"(?![A-Z]:[\\/])[^\\/\r\n";
    let windows_profile = fill(
        r"[A-Z]:[\\/]Users[\\/][${MARKS}]*(?:${WINDOWS_NAME}${MARKS}])(?:${WINDOWS_NAME}])*",
        &[("MARKS", MARKS), ("WINDOWS_NAME", windows_name)],
    );
    let more_words = fill(r"(?: [\w.${WORLD}${MARKS}-]+){1,3}(?=\/)", &base);
    let posix_profile = fill(
        r"(?:\/Users\/|\/home\/)(?:[${MARKS}]*[^/\s${MARKS}][^/\s]*(?:${MORE_WORDS})?|[${MARKS}]+${MORE_WORDS})",
        &[("MARKS", MARKS), ("MORE_WORDS", &more_words)],
    );
    let quote = fill(r#"\\{0,${MAX_QUOTE_ESCAPES}}["']"#, &base);
    let separator = r"\s*(?::|=>?)\s*";
    let named = fill(
        r"(?=[\w.-]*?(?:${SECRET_NAMES}|email))(?<![\w.-])[\w.-]+(?:${QUOTE})?",
        &[("SECRET_NAMES", SECRET_NAMES), ("QUOTE", &quote)],
    );
    let after_key = fill(r"${NAMED}\s*(?::|=>?)", &[("NAMED", &named)]);
    let up_to_next_key = |chr: &str| format!("(?:(?<!{after_key}){chr})*");
    let rest = up_to_next_key(r"\S");
    let not_opening = fill(
        r"(?<!(?=[\w.-]*?(?:${SECRET_NAMES}|email))(?<![\w.-])(?:--[\w-]+[ \t]+|[\w.-]+(?:${QUOTE})?${SEPARATOR})${QUOTE})",
        &[
            ("SECRET_NAMES", SECRET_NAMES),
            ("QUOTE", &quote),
            ("SEPARATOR", separator),
        ],
    );
    let string = r#""(?:\\[^\n]|[^"\\\n])*"|'(?:\\[^\n]|[^'\\\n])*'"#;
    let quoted = |name: &str| {
        fill(
            r#"(?=(?<${name}>${QUOTE}))(?:["'](?:\\[\s\S]|(?!\k<${name}>)[^\\])*|\\{1,${MAX_QUOTE_ESCAPES}}["'][^\n]{0,${ESCAPED_VALUE_MAX}}?(?<!\\))\k<${name}>${NOT_OPENING}"#,
            &[
                ("name", name),
                ("QUOTE", &quote),
                ("MAX_QUOTE_ESCAPES", MAX_QUOTE_ESCAPES),
                ("ESCAPED_VALUE_MAX", ESCAPED_VALUE_MAX),
                ("NOT_OPENING", &not_opening),
            ],
        )
    };
    let item = fill(
        r#"(?:(?:${STRING})${NOT_OPENING}|(?!(?<![\w-])(?=[\w-]*?(?:${SECRET_NAMES})))[^\][{}"'])"#,
        &[
            ("STRING", string),
            ("NOT_OPENING", &not_opening),
            ("SECRET_NAMES", SECRET_NAMES),
        ],
    );
    let bracketed = fill(r"\[${ITEM}*\]|\{${ITEM}*\}", &[("ITEM", &item)]);
    let unclosed = fill(r"${QUOTE}[^\n]*|[[{][^\n]*", &[("QUOTE", &quote)]);
    let scheme = r"(?:basic|bearer|digest|token)\s+";
    let credential = fill(
        r"(?:${SCHEME})?\S${REST}",
        &[("SCHEME", scheme), ("REST", &rest)],
    );
    let parameter_value = fill(
        r#"(?:"[^"\n]*")?(?:(?<=authorization[\w-]*=>?)[a-z][\w-]*[ \t]+|(?<=${AFTER_KEY})${SCHEME})?(?:(?!(?<=${AFTER_KEY})(?:${QUOTE}|[[{]))\S${REST})?"#,
        &[
            ("AFTER_KEY", &after_key),
            ("SCHEME", scheme),
            ("QUOTE", &quote),
            ("REST", &rest),
        ],
    );
    let parameters = fill(
        r"(?:(?<=[,;])[ \t]+[\w.-]+=>?${PARAMETER_VALUE})*",
        &[("PARAMETER_VALUE", &parameter_value)],
    );
    let field_rest = up_to_next_key(r"[^\s,}\]]");
    let value = |name: &str| {
        let vars: [(&str, &str); 12] = [
            ("SEPARATOR", separator),
            ("QUOTED_FIELD", &quoted(&format!("{name}Field"))),
            ("QUOTED_FREE", &quoted(&format!("{name}Free"))),
            ("BRACKETED", &bracketed),
            ("QUOTE", &quote),
            ("FIELD_REST", &field_rest),
            ("UNCLOSED", &unclosed),
            ("WINDOWS_PROFILE", &windows_profile),
            ("POSIX_PROFILE", &posix_profile),
            ("REST", &rest),
            ("CREDENTIAL", &credential),
            ("PARAMETERS", &parameters),
        ];
        [
            r#"(?:(?<=["']${SEPARATOR})(?:${QUOTED_FIELD}"#,
            r"|(?:${BRACKETED}|(?!${QUOTE}|[[{])[^\s,}\]])${FIELD_REST}|${UNCLOSED})",
            r"|(?:${QUOTED_FREE}|${BRACKETED}|${WINDOWS_PROFILE}|${POSIX_PROFILE})${REST}|${UNCLOSED}",
            r"|(?:(?<=authorization[\w-]*${SEPARATOR})(?:[a-z][\w-]*[ \t]+)?\S${REST}",
            r"|(?<=cookie[\w-]*${SEPARATOR})${CREDENTIAL})${PARAMETERS}",
            r"|${CREDENTIAL})",
        ]
        .iter()
        .map(|part| fill(part, &vars))
        .collect::<String>()
    };
    let next_value = fill(
        r"(?:(?<=${AFTER_KEY})>?\s*|(?<=${NAMED})${SEPARATOR})(?=\S)",
        &[
            ("AFTER_KEY", &after_key),
            ("NAMED", &named),
            ("SEPARATOR", separator),
        ],
    );
    let values = |name: &str, tail: &str| {
        format!(
            "{}(?:{next_value}{}{tail})*",
            value(name),
            value(&format!("{name}Next"))
        )
    };
    let key_start = r"(?<![\w-])";
    let quoted_key = fill(
        r#"(?<=["'])(?=[\w.-]*?(?:${SECRET_NAMES}|email))[\w.-]+(?=${QUOTE})"#,
        &[("SECRET_NAMES", SECRET_NAMES), ("QUOTE", &quote)],
    );
    let not_a_message = r"(?![\w-]*(?:Error|Exception|Warning)\s*:)(?!(?<=\/)[\w-]+\s*:)";
    let bare_key = fill(
        r"${NOT_A_MESSAGE}(?=[\w-]*?(?:${SECRET_NAMES}))[\w-]+(?:(?:\.[\w-]+){1,4}(?=\s*=))?",
        &[
            ("NOT_A_MESSAGE", not_a_message),
            ("SECRET_NAMES", SECRET_NAMES),
        ],
    );
    let flag = fill(r"--(?=[\w-]*?(?:${SECRET_NAMES}))[\w-]+[ \t]+", &base);
    let keyed_vars: [(&str, &str); 7] = [
        ("KEY_START", key_start),
        ("SECRET_NAMES", SECRET_NAMES),
        ("QUOTED_KEY", &quoted_key),
        ("BARE_KEY", &bare_key),
        ("QUOTE", &quote),
        ("SEPARATOR", separator),
        ("FLAG", &flag),
    ];
    let keyed_secret = [
        fill(
            r#"${KEY_START}(?=[\w-]*?(?:${SECRET_NAMES})|(?<=["'])[\w.-]*?(?:${SECRET_NAMES}|email))(?:"#,
            &keyed_vars,
        ),
        fill(
            r"(?<key>${QUOTED_KEY}|${BARE_KEY})(?<keyQuote>${QUOTE})(?<separator>${SEPARATOR})",
            &keyed_vars,
        ),
        format!(r"(?=\S){}", values("quoted", &field_rest)),
        fill(r"|(?:(?<bareKey>${BARE_KEY})${SEPARATOR}|(?<flag>${FLAG})(?!-))", &keyed_vars),
        format!(r"(?=\S){})", values("bare", &format!("{rest}{parameters}"))),
    ]
    .concat();

    let url_end = r#"\s"'<>,;)\]}\\&/?#\x60"#;
    let url_stop = r#"\s"'<>\\\x60"#;
    let url_run = |stops: &str| format!(r"(?:(?!:\/\/)[^{stops}])");
    let url_vars: [(&str, &str); 3] = [
        ("URL_END", url_end),
        ("URL_STOP", url_stop),
        ("REDACTED_MARK", REDACTED_MARK),
    ];
    let url_credentials = format!(
        "{}{}(?:{}*@|{}{{0,128}}?@)",
        fill(
            r"(:\/\/(?![A-Za-z]:[\\/])[^:[${URL_END}]*:)(?!\d{1,5}[.:!]*(?:[/?#${URL_STOP}]|$|[,;)\]}&](?![^/?#${URL_STOP}]*@)))",
            &url_vars
        ),
        fill(r"(?!\/\/[^:[${URL_END}]*:${REDACTED_MARK}@)", &url_vars),
        url_run(url_stop),
        url_run(r"\s"),
    );

    let share_path =
        |slash: &str| format!("{slash}(?:api{slash}v1{slash}pages{slash}shared|p){slash}");
    let slash = r"\/";
    let encoded_slash = "%(?:25)*2F";
    let share_token = r#"(?:[^/?#&%\s"'<>()[\]{},;:\x60]|%(?!(?:25)*(?:2F|3F|23|26))[0-9A-F]{2})+"#;
    let share_link = |slash_here: &str, origin: &str| {
        format!(
            r"(?:^|[^\w.~%/-]|{origin}|(?:{}|{}){share_token})(?:{slash_here}[a-z]{{2}}(?:-[a-z]{{2,4}})?)?{}",
            share_path(slash),
            share_path(encoded_slash),
            share_path(slash_here),
        )
    };
    let origin = r":\/\/[^/\s?#]*";
    let encoded_origin = fill(
        r"%(?:25)*3A(?:${ENCODED_SLASH}){2}[^/\s?#%]*(?:%(?:25)*3A\d+)?",
        &[("ENCODED_SLASH", encoded_slash)],
    );
    let page_share_link = format!(
        "({}|{})(?<={}|{}){share_token}",
        share_path(slash),
        share_path(encoded_slash),
        share_link(slash, origin),
        share_link(encoded_slash, &encoded_origin),
    );

    let email_local = format!("[A-Z0-9._%+{world}-]");
    let email = format!(r"{email_local}+@[A-Z0-9.{world}-]+\.[A-Z{world}]{{2,}}");
    let emails = format!("(?<!{email_local})(?:{email})+");
    let bare_secret =
        r"(?:(?:(?<![A-Za-z0-9])sk-|\bsk_)[A-Za-z0-9_-]{8,}|\b[ac]k_[A-Za-z0-9_-]+)\b";
    let bare_secret_candidate = format!(
        r"{bare_secret}|(?<![A-Za-z0-9])eyJ[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+)?\b"
    );

    Ok(Patterns {
        secret_key: compile(SECRET_NAMES, "")?,
        secret_word: compile(&format!("{SECRET_NAMES}|email"), "i")?,
        written_marker: compile(&format!(r"\[Redacted\]|\[user\]|[{MARKS}]"), "")?,
        mark: compile(&format!("[{MARKS}]"), "")?,
        invalid_header_value: compile(
            &fill(
                r#"Headers\.append: (\\?")(?!${REDACTED_MARK}\1 is an invalid header (?:value\.|${REDACTED_MARK}))[\s\S]*?(?:\1 is an invalid header value\.|$)"#,
                &base,
            ),
            "",
        )?,
        keyed_secret: compile(&keyed_secret, "i")?,
        bearer: compile(r#"\bBearer\s+[^\s"',;&]+"#, "i")?,
        url_credentials: compile(&url_credentials, "")?,
        page_share_link: compile(&page_share_link, "i")?,
        email: compile(&email, "i")?,
        emails: compile(&emails, "i")?,
        bare_secret: compile(bare_secret, "")?,
        bare_secret_candidate: compile(&bare_secret_candidate, "")?,
        windows_profile_path: compile(&windows_profile, "i")?,
        posix_profile_path: compile(&posix_profile, "")?,
    })
}

static PATTERNS: LazyLock<Result<Patterns, String>> = LazyLock::new(build_patterns);

fn patterns() -> Result<&'static Patterns, String> {
    PATTERNS.as_ref().map_err(Clone::clone)
}

fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// The first match at or after `from`, the way `RegExp.prototype.exec` finds it from `lastIndex`.
fn find_at(re: &Regex, text: &[u16], from: usize) -> Option<Match> {
    if from > text.len() {
        return None;
    }
    re.find_from_ucs2(text, from).next()
}

/// `RegExp.prototype.test` with a non-global pattern.
fn test(re: &Regex, text: &[u16]) -> bool {
    find_at(re, text, 0).is_some()
}

/// `String.prototype.replace` with a global pattern and a replacement function.
fn replace_js(re: &Regex, text: &[u16], mut with: impl FnMut(&Match) -> Vec<u16>) -> Vec<u16> {
    let mut out = Vec::with_capacity(text.len());
    let mut copied = 0;
    let mut last_index = 0;
    while let Some(found) = find_at(re, text, last_index) {
        let range = found.range();
        out.extend_from_slice(&text[copied..range.start]);
        out.extend(with(&found));
        copied = range.end;
        last_index = if range.is_empty() {
            range.end + 1
        } else {
            range.end
        };
    }
    out.extend_from_slice(&text[copied.min(text.len())..]);
    out
}

/// How many matches `String.prototype.match` with a global pattern returns.
fn count_matches(re: &Regex, text: &[u16]) -> usize {
    let mut count = 0;
    let mut last_index = 0;
    while let Some(found) = find_at(re, text, last_index) {
        count += 1;
        let range = found.range();
        last_index = if range.is_empty() {
            range.end + 1
        } else {
            range.end
        };
    }
    count
}

fn group<'t>(text: &'t [u16], found: &Match, index: usize) -> &'t [u16] {
    found.group(index).map_or(&[], |range| &text[range])
}

fn named<'t>(text: &'t [u16], found: &Match, name: &str) -> &'t [u16] {
    found.named_group(name).map_or(&[], |range| &text[range])
}

fn starts_with(text: &[u16], prefix: &str) -> bool {
    let prefix = utf16(prefix);
    text.starts_with(&prefix)
}

/// Port of `redactBareKey`: candidates hold only ASCII letters, digits, `_` and `-`.
fn redact_bare_key(candidate: &[u16]) -> Vec<u16> {
    let mark = utf16(REDACTED_MARK);
    let tail = candidate.get(3..).unwrap_or(&[]);
    let ascii = |unit: u16, test: fn(&u8) -> bool| u8::try_from(unit).is_ok_and(|byte| test(&byte));
    let short_prefix = candidate.len() >= 3
        && (ascii(candidate[0], |b| matches!(b, b'a' | b'c' | b's')))
        && candidate[1] == u16::from(b'k')
        && candidate[2] == u16::from(b'_');
    let random = tail
        .iter()
        .any(|&u| ascii(u, |b| b.is_ascii_uppercase() || b.is_ascii_digit()));
    let separated = tail
        .iter()
        .any(|&u| u == u16::from(b'_') || u == u16::from(b'-'));
    if !short_prefix || random || !separated {
        return mark;
    }
    let short_key = |part: &[u16]| {
        part.len() > 3
            && ascii(part[0], |b| matches!(b, b'a' | b'c' | b's'))
            && part[1] == u16::from(b'k')
            && part[2] == u16::from(b'_')
            && part[3..]
                .iter()
                .all(|&u| ascii(u, u8::is_ascii_alphanumeric))
    };
    let mut out = Vec::new();
    for (index, part) in candidate.split(|&u| u == u16::from(b'-')).enumerate() {
        if index > 0 {
            out.push(u16::from(b'-'));
        }
        if short_key(part) {
            out.extend_from_slice(&mark);
        } else {
            out.extend_from_slice(part);
        }
    }
    out
}

fn apply_rule(p: &Patterns, rule: usize, text: &[u16]) -> Vec<u16> {
    let mark = utf16(REDACTED_MARK);
    match rule {
        0 => replace_js(&p.invalid_header_value, text, |found| {
            let quote = group(text, found, 1);
            [
                utf16("Headers.append: "),
                quote.to_vec(),
                mark.clone(),
                quote.to_vec(),
                utf16(" is an invalid header value."),
            ]
            .concat()
        }),
        1 if test(&p.secret_word, text) => replace_js(&p.keyed_secret, text, |found| {
            let flag = named(text, found, "flag");
            let bare_key = named(text, found, "bareKey");
            if !flag.is_empty() {
                [flag, &mark].concat()
            } else if !bare_key.is_empty() {
                [bare_key, &utf16("="), &mark].concat()
            } else {
                let field = named(text, found, "quotedField");
                [
                    named(text, found, "key"),
                    named(text, found, "keyQuote"),
                    named(text, found, "separator"),
                    field,
                    &mark,
                    field,
                ]
                .concat()
            }
        }),
        2 => replace_js(&p.bearer, text, |_| {
            [utf16("Bearer "), mark.clone()].concat()
        }),
        3 => replace_js(&p.url_credentials, text, |found| {
            [group(text, found, 1), &mark, &utf16("@")].concat()
        }),
        4 => replace_js(&p.page_share_link, text, |found| {
            [group(text, found, 1), &mark].concat()
        }),
        5 if text.contains(&u16::from(b'@')) => replace_js(&p.emails, text, |found| {
            let addresses = &text[found.range()];
            let count = count_matches(&p.email, addresses);
            mark.repeat(if count == 0 { 1 } else { count })
        }),
        6 => replace_js(&p.bare_secret_candidate, text, |found| {
            let candidate = &text[found.range()];
            if starts_with(candidate, "eyJ") {
                if candidate.contains(&u16::from(b'.')) {
                    mark.clone()
                } else {
                    replace_js(&p.bare_secret, candidate, |inner| {
                        redact_bare_key(&candidate[inner.range()])
                    })
                }
            } else {
                redact_bare_key(candidate)
            }
        }),
        7 => replace_js(&p.windows_profile_path, text, |_| utf16(USER_MARK)),
        8 => replace_js(&p.posix_profile_path, text, |_| {
            utf16(&format!("/{USER_MARK}"))
        }),
        _ => text.to_vec(),
    }
}

const RULE_COUNT: usize = 9;

/// Port of `redactSensitiveText` (`packages/logging/src/redaction.ts:335`).
pub fn redact_sensitive_text(text: String) -> Result<String, String> {
    let p = patterns()?;
    let input = utf16(&text);
    let mut redacted = replace_js(&p.written_marker, &input, |found| {
        let marker = &input[found.range()];
        if marker == utf16(REDACTED).as_slice() {
            utf16(REDACTED_MARK)
        } else if marker == utf16(USER).as_slice() {
            utf16(USER_MARK)
        } else {
            utf16(STRAY_MARK)
        }
    });
    let mut settled = 0;
    let mut step = 0;
    while settled < RULE_COUNT && step < RULE_COUNT * MAX_ROUNDS {
        let next = apply_rule(p, step % RULE_COUNT, &redacted);
        settled = if next == redacted { settled + 1 } else { 0 };
        redacted = next;
        step += 1;
    }
    let restored = replace_js(&p.mark, &redacted, |found| {
        if redacted[found.range()] == utf16(REDACTED_MARK)[..] {
            utf16(REDACTED)
        } else {
            utf16(USER)
        }
    });
    Ok(String::from_utf16_lossy(&restored))
}

fn is_budget_count(value: &Value) -> bool {
    let Value::Number(number) = value else {
        return false;
    };
    if number.as_u64().is_some_and(|n| n <= 9_007_199_254_740_991) {
        return true;
    }
    if number.as_i64().is_some() {
        return false;
    }
    number
        .as_f64()
        .is_some_and(|n| n.fract() == 0.0 && n.abs() <= MAX_SAFE_INTEGER && n >= 0.0)
}

fn should_redact_key(p: &Patterns, key: &str, value: &Value) -> bool {
    let normalized: String = key
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
        .collect();
    if TOKEN_BUDGET_KEYS.contains(&normalized.replace('_', "").as_str()) && is_budget_count(value) {
        return false;
    }
    REDACT_KEYS.contains(&normalized.as_str()) || test(&p.secret_key, &utf16(&normalized))
}

fn redact_value(p: &Patterns, value: Value) -> Result<Value, String> {
    Ok(match value {
        Value::String(text) => Value::String(redact_sensitive_text(text)?),
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|item| redact_value(p, item))
                .collect::<Result<_, _>>()?,
        ),
        Value::Object(entries) => {
            let mut output = Map::with_capacity(entries.len());
            for (key, nested) in entries {
                let redacted = if should_redact_key(p, &key, &nested) {
                    Value::String(REDACTED.to_string())
                } else {
                    redact_value(p, nested)?
                };
                output.insert(key, redacted);
            }
            Value::Object(output)
        }
        other => other,
    })
}

/// Port of `redactBindings` (`packages/logging/src/redaction.ts:73`).
pub fn redact_bindings(bindings: serde_json::Value) -> Result<serde_json::Value, String> {
    redact_value(patterns()?, bindings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_keyed_and_bearer_secrets() {
        assert_eq!(
            redact_sensitive_text("password=hunter2 ok".into()),
            Ok("password=[Redacted] ok".into())
        );
        assert_eq!(
            redact_sensitive_text("Authorization: Bearer abc.def".into()),
            Ok("Authorization=[Redacted]".into())
        );
    }

    #[test]
    fn redacts_emails_paths_and_url_passwords() {
        assert_eq!(
            redact_sensitive_text("mail a@b.co".into()),
            Ok("mail [Redacted]".into())
        );
        assert_eq!(
            redact_sensitive_text("at /home/alice/x".into()),
            Ok("at /[user]/x".into())
        );
        assert_eq!(
            redact_sensitive_text("postgres://u:pw@host/db".into()),
            Ok("postgres://u:[Redacted]@host/db".into())
        );
    }

    #[test]
    fn keeps_token_budget_counts() {
        let input = serde_json::json!({"requestedMaxTokens": 5, "apiKey": "x", "n": 1});
        assert_eq!(
            redact_bindings(input),
            Ok(serde_json::json!({"requestedMaxTokens": 5, "apiKey": "[Redacted]", "n": 1}))
        );
    }
}
