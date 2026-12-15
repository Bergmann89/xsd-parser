//! The regular expression functions `matches`, `replace` and `tokenize`.

use std::fmt::{Error as FmtError, Write};
use std::iter::Peekable;
use std::mem::take;
use std::str::Chars;

use ::regex::{escape as escape_literal, Regex};

use crate::node::{QName, FN_NAMESPACE};
use crate::value::EvalError;

use super::ir::Ir;
use super::CompileError;

/// A regex function; the implementations live next to the evaluator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RegexFunction {
    /// `fn:matches`
    Matches,
    /// `fn:replace`
    Replace,
    /// `fn:tokenize`
    Tokenize,
}

impl RegexFunction {
    /// The regex function `name` with `arity` arguments, if there is one.
    pub(crate) fn lookup(name: &QName, arity: usize) -> Option<Self> {
        if name.namespace.as_deref() != Some(FN_NAMESPACE) {
            return None;
        }

        let (function, min, max) = match name.local.as_str() {
            "matches" => (Self::Matches, 2, 3),
            "replace" => (Self::Replace, 3, 4),
            "tokenize" => (Self::Tokenize, 2, 3),
            _ => return None,
        };

        (min..=max).contains(&arity).then_some(function)
    }

    /// The index of the flags argument.
    pub(crate) fn flags_index(self) -> usize {
        if self == Self::Replace {
            3
        } else {
            2
        }
    }

    /// The regular expression of `pattern` and `flags` for this function.
    pub(crate) fn compile(self, pattern: &str, flags: &str) -> Result<CompiledRegex, EvalError> {
        let compiled = CompiledRegex::new(pattern, flags)?;
        if self != Self::Matches && compiled.regex.is_match("") {
            return Err(EvalError::new(
                "FORX0003",
                "the pattern matches the empty string",
            ));
        }

        Ok(compiled)
    }
}

/// A call of a regex function, with the regular expression if it is known at compile time.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RegexCall {
    /// The called function.
    pub(crate) function: RegexFunction,
    /// The regular expression of a literal pattern and flags.
    pub(crate) compiled: Option<CompiledRegex>,
}

impl RegexCall {
    /// The call of `function` with the compiled `args`; a literal pattern with literal flags is
    /// compiled here, so a broken one fails at compile time.
    pub(crate) fn new(function: RegexFunction, args: &[Ir]) -> Result<Self, CompileError> {
        let flags = match args.get(function.flags_index()) {
            None => Some(""),
            ir => ir.and_then(Ir::string_literal),
        };

        let compiled = match (args.get(1).and_then(Ir::string_literal), flags) {
            (Some(pattern), Some(flags)) => {
                Some(function.compile(pattern, flags).map_err(|error| {
                    CompileError::InvalidRegex {
                        code: error.code,
                        message: error.message,
                    }
                })?)
            }
            _ => None,
        };

        Ok(Self { function, compiled })
    }
}

/// A regular expression together with the `XPath` text it was built from.
#[derive(Debug, Clone)]
pub(crate) struct CompiledRegex {
    /// The `XPath` pattern.
    pub(crate) pattern: String,
    /// The `XPath` flags.
    pub(crate) flags: String,
    /// The translated regular expression.
    pub(crate) regex: Regex,
}

impl CompiledRegex {
    /// Translates and compiles `pattern` with `flags`; the error is the W3C code and a message.
    pub(crate) fn new(pattern: &str, flags: &str) -> Result<Self, EvalError> {
        let mut inline = String::new();
        let mut quoted = false;
        for flag in flags.chars() {
            match flag {
                'q' => quoted = true,
                's' | 'm' | 'i' | 'x' if !inline.contains(flag) => inline.push(flag),
                's' | 'm' | 'i' | 'x' => {}
                _ => return Err(EvalError::new("FORX0001", format!("unknown flag `{flag}`"))),
            }
        }

        let body = if quoted {
            inline.retain(|flag| flag == 'i');

            escape_literal(pattern)
        } else {
            translate(pattern, &inline).map_err(|error| EvalError::new("FORX0002", error.0))?
        };

        let source = if inline.is_empty() {
            body
        } else {
            format!("(?{inline}){body}")
        };

        let regex =
            Regex::new(&source).map_err(|error| EvalError::new("FORX0002", error.to_string()))?;

        Ok(Self {
            pattern: pattern.into(),
            flags: flags.into(),
            regex,
        })
    }
}

impl PartialEq for CompiledRegex {
    fn eq(&self, other: &Self) -> bool {
        self.pattern == other.pattern && self.flags == other.flags
    }
}

/// Why a pattern cannot be translated to the syntax of the regex crate.
struct PatternError(String);

impl From<&str> for PatternError {
    fn from(message: &str) -> Self {
        Self(message.to_owned())
    }
}

impl From<String> for PatternError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<FmtError> for PatternError {
    fn from(error: FmtError) -> Self {
        Self(error.to_string())
    }
}

/// Rewrites an `XPath` pattern to the syntax of the regex crate. The `XPath` meaning of `.`, `\s`
/// and `\w`, of `#` and whitespace under `x` and of the class operators is kept, constructs the
/// crate cannot express the `XPath` way are rejected. `flags` are the inline flags in force.
fn translate(pattern: &str, flags: &str) -> Result<String, PatternError> {
    let extended = flags.contains('x');
    let dot_all = flags.contains('s');
    let mut out = String::with_capacity(pattern.len());
    let mut chars = pattern.chars().peekable();
    // One entry per open class, `true` if it is negated.
    let mut negated = Vec::new();
    let mut class_start = false;
    let mut after_hyphen = false;
    let mut after_subtraction = false;
    while let Some(c) = chars.next() {
        let in_class = !negated.is_empty();
        let at_start = take(&mut class_start);
        let hyphen_before = take(&mut after_hyphen);
        if take(&mut after_subtraction) && c != ']' {
            return Err("a character class subtraction must end its class".into());
        }

        match c {
            '\\' => escape(&mut chars, &mut out, in_class)?,
            '[' if in_class && hyphen_before => {
                // `[^A-[B]]` means (not A) minus B, which is not (A or B): the crate's `--`
                // binds tighter than `^`, so a negated class unites instead.
                if negated.last() == Some(&true) {
                    out.pop();
                    out.push('[');
                } else {
                    out.push_str("-[");
                }

                class_start = true;
                let negate = chars.next_if_eq(&'^').is_some();
                if negate {
                    out.push('^');
                }

                negated.push(negate);
            }
            '[' if in_class => return Err("unescaped `[` in a character class".into()),
            '[' => {
                class_start = true;
                out.push('[');
                let negate = chars.next_if_eq(&'^').is_some();
                if negate {
                    out.push('^');
                }

                negated.push(negate);
            }
            ']' if in_class && at_start => return Err("empty character class".into()),
            ']' if in_class => {
                negated.pop();
                after_subtraction = !negated.is_empty();
                out.push(']');
            }
            '-' if in_class && chars.peek() == Some(&'-') => {
                return Err("`--` in a character class".into());
            }
            '-' if in_class => {
                after_hyphen = !at_start;
                out.push('-');
            }
            '&' | '~' if in_class => {
                out.push('\\');
                out.push(c);
            }
            '(' if !in_class => {
                out.push('(');
                if chars.next_if_eq(&'?').is_some() {
                    if chars.next_if_eq(&':').is_none() {
                        return Err("only the group `(?:` is supported".into());
                    }

                    out.push_str("?:");
                }
            }
            '.' if !in_class && !dot_all => out.push_str("[^\\n\\r]"),
            '#' if extended => out.push_str("\\#"),
            c if extended
                && c.is_whitespace()
                && (in_class || !matches!(c, ' ' | '\t' | '\n' | '\r')) =>
            {
                write!(out, "\\x{{{:x}}}", u32::from(c))?;
            }
            c => out.push(c),
        }
    }

    Ok(out)
}

/// Translates the escape after a backslash.
fn escape(
    chars: &mut Peekable<Chars<'_>>,
    out: &mut String,
    in_class: bool,
) -> Result<(), PatternError> {
    let c = chars
        .next()
        .ok_or("a pattern must not end in a backslash")?;
    match c {
        's' => out.push_str("[\\x20\\t\\n\\r]"),
        'S' => out.push_str("[^\\x20\\t\\n\\r]"),
        'w' => out.push_str("[^\\p{P}\\p{Z}\\p{C}]"),
        'W' => out.push_str("[\\p{P}\\p{Z}\\p{C}]"),
        '1'..='9' => return Err("back-references are not supported".into()),
        'i' | 'c' if in_class => out.push_str(if c == 'i' { NAME_START } else { NAME_CHAR }),
        'i' | 'c' => write!(out, "[{}]", if c == 'i' { NAME_START } else { NAME_CHAR })?,
        'I' | 'C' => write!(out, "[^{}]", if c == 'I' { NAME_START } else { NAME_CHAR })?,
        'p' | 'P' => {
            let mut name = String::new();
            if chars.next() != Some('{') {
                return Err(format!("`\\{c}` needs a property in braces").into());
            }

            let mut closed = false;
            for next in chars.by_ref() {
                if next == '}' {
                    closed = true;
                    break;
                }

                name.push(next);
            }

            if !closed {
                return Err(format!("`\\{c}{{` is not closed").into());
            }

            if name.starts_with("Is") {
                return Err(format!("the block escape `\\{c}{{{name}}}` is not supported").into());
            }

            if !CATEGORIES.contains(&name.as_str()) {
                return Err(format!("`{name}` is not a general category").into());
            }

            write!(out, "\\{c}{{{name}}}")?;
        }

        'n' | 'r' | 't' | 'd' | 'D' | '\\' | '|' | '.' | '-' | '^' | '?' | '*' | '+' | '{'
        | '}' | '(' | ')' | '[' | ']' | '$' => {
            out.push('\\');
            out.push(c);
        }
        c => return Err(format!("`\\{c}` is not an escape of the pattern syntax").into()),
    }

    Ok(())
}

/// The members of `\i` as a string literal, so [`NAME_START`] and [`NAME_CHAR`] share it.
macro_rules! name_start {
    () => {
        concat!(
            ":A-Z_a-z\\x{C0}-\\x{D6}\\x{D8}-\\x{F6}\\x{F8}-\\x{2FF}",
            "\\x{370}-\\x{37D}\\x{37F}-\\x{1FFF}",
            "\\x{200C}-\\x{200D}\\x{2070}-\\x{218F}\\x{2C00}-\\x{2FEF}\\x{3001}-\\x{D7FF}",
            "\\x{F900}-\\x{FDCF}\\x{FDF0}-\\x{FFFD}\\x{10000}-\\x{EFFFF}"
        )
    };
}

/// The members of `\i`: the `NameStartChar` production of XML 1.0, fifth edition.
const NAME_START: &str = name_start!();

/// The members of `\c`: the `NameChar` production of XML 1.0, fifth edition.
const NAME_CHAR: &str = concat!(
    name_start!(),
    "\\-.0-9\\x{B7}\\x{300}-\\x{36F}\\x{203F}-\\x{2040}"
);

/// The general categories `\p{..}` and `\P{..}` accept.
const CATEGORIES: [&str; 36] = [
    "L", "Lu", "Ll", "Lt", "Lm", "Lo", "M", "Mn", "Mc", "Me", "N", "Nd", "Nl", "No", "P", "Pc",
    "Pd", "Ps", "Pe", "Pi", "Pf", "Po", "Z", "Zs", "Zl", "Zp", "S", "Sm", "Sc", "Sk", "So", "C",
    "Cc", "Cf", "Co", "Cn",
];
