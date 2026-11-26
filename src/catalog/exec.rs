// SPDX-License-Identifier: GPL-3.0-only
//! Desktop-entry Exec parsing and field-code expansion.
//!
//! Implements the quoting rules of the Desktop Entry Specification and expands
//! the field codes. No shell is ever involved.

#[derive(Debug, Default, Clone)]
pub struct ExecContext<'a> {
    pub name: Option<&'a str>,
    pub icon: Option<&'a str>,
    pub desktop_file: Option<&'a str>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ExecError {
    UnterminatedQuote(char),
}

impl std::fmt::Display for ExecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnterminatedQuote(quote) => write!(f, "unterminated {quote} quote in Exec"),
        }
    }
}

impl std::error::Error for ExecError {}

/// Split an Exec value into arguments, honoring single/double quotes and
/// backslash escapes as specified for desktop entries.
pub fn split_exec(raw: &str) -> Result<Vec<String>, ExecError> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut has_token = false;
    let mut chars = raw.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            ' ' | '\t' | '\n' => {
                if has_token {
                    args.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            '\'' => {
                has_token = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(c) => current.push(c),
                        None => return Err(ExecError::UnterminatedQuote('\'')),
                    }
                }
            }
            '"' => {
                has_token = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some(escaped @ ('"' | '`' | '$' | '\\')) => current.push(escaped),
                            Some(other) => {
                                current.push('\\');
                                current.push(other);
                            }
                            None => return Err(ExecError::UnterminatedQuote('"')),
                        },
                        Some(c) => current.push(c),
                        None => return Err(ExecError::UnterminatedQuote('"')),
                    }
                }
            }
            '\\' => {
                has_token = true;
                match chars.next() {
                    Some(c) => current.push(c),
                    None => current.push('\\'),
                }
            }
            _ => {
                has_token = true;
                current.push(ch);
            }
        }
    }

    if has_token {
        args.push(current);
    }
    Ok(args)
}

/// Expand desktop field codes in already-split arguments.
///
/// With no file arguments (foto does not open files from the launcher), the
/// %f/%F/%u/%U codes remove their argument, matching the specification.
pub fn expand(argv: &[String], ctx: &ExecContext<'_>) -> Vec<String> {
    let mut out = Vec::new();
    for arg in argv {
        if !arg.contains('%') {
            out.push(arg.clone());
            continue;
        }

        let mut value = String::new();
        let mut dropped = false;
        let mut extra: Vec<String> = Vec::new();
        let mut chars = arg.chars();
        while let Some(ch) = chars.next() {
            if ch != '%' {
                value.push(ch);
                continue;
            }
            match chars.next() {
                Some('%') => value.push('%'),
                Some('f' | 'F' | 'u' | 'U') => dropped = true,
                Some('i') => {
                    if let Some(icon) = ctx.icon.filter(|icon| !icon.is_empty()) {
                        extra.push("--icon".to_string());
                        extra.push(icon.to_string());
                    }
                }
                Some('c') => {
                    if let Some(name) = ctx.name {
                        value.push_str(name);
                    }
                }
                Some('k') => {
                    if let Some(path) = ctx.desktop_file {
                        value.push_str(path);
                    }
                }
                Some('d' | 'D' | 'n' | 'N' | 'v' | 'm') => {}
                Some(other) => {
                    value.push('%');
                    value.push(other);
                }
                None => value.push('%'),
            }
        }

        if dropped {
            continue;
        }
        if !value.is_empty() || arg.is_empty() {
            out.push(value);
        }
        out.extend(extra);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_plain_and_quoted() {
        assert_eq!(split_exec("firefox %u").unwrap(), vec!["firefox", "%u"]);
        assert_eq!(
            split_exec(r#"/usr/bin/app --name "hello world" --flag"#).unwrap(),
            vec!["/usr/bin/app", "--name", "hello world", "--flag"]
        );
        assert_eq!(
            split_exec(r#"/usr/bin/app --literal 'a b' c"#).unwrap(),
            vec!["/usr/bin/app", "--literal", "a b", "c"]
        );
    }

    #[test]
    fn handles_escapes() {
        assert_eq!(
            split_exec(r#"/usr/bin/app "say \"hi\"" x"#).unwrap(),
            vec!["/usr/bin/app", "say \"hi\"", "x"]
        );
        assert_eq!(
            split_exec(r#"/usr/bin/app a\ b"#).unwrap(),
            vec!["/usr/bin/app", "a b"]
        );
    }

    #[test]
    fn rejects_unterminated_quotes() {
        assert_eq!(
            split_exec("app \"oops"),
            Err(ExecError::UnterminatedQuote('"'))
        );
        assert_eq!(
            split_exec("app 'oops"),
            Err(ExecError::UnterminatedQuote('\''))
        );
    }

    #[test]
    fn expands_codes() {
        let ctx = ExecContext {
            name: Some("Firefox"),
            icon: Some("firefox"),
            desktop_file: Some("/usr/share/applications/firefox.desktop"),
        };
        let argv = vec![
            "/usr/bin/firefox".into(),
            "%u".into(),
            "--name".into(),
            "%c".into(),
        ];
        assert_eq!(
            expand(&argv, &ctx),
            vec!["/usr/bin/firefox", "--name", "Firefox"]
        );

        let argv = vec![
            "app".into(),
            "--icon".into(),
            "%i".into(),
            "%k".into(),
            "%%".into(),
        ];
        assert_eq!(
            expand(&argv, &ctx),
            vec![
                "app",
                "--icon",
                "--icon",
                "firefox",
                "/usr/share/applications/firefox.desktop",
                "%"
            ]
        );
    }

    #[test]
    fn embedded_codes() {
        let ctx = ExecContext {
            name: Some("App"),
            icon: None,
            desktop_file: None,
        };
        let argv = vec!["app".into(), "--file=%f".into(), "--name=%c".into()];
        assert_eq!(expand(&argv, &ctx), vec!["app", "--name=App"]);
    }
}
