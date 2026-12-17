//! The regex functions: `matches`, `replace` and `tokenize`.

use std::mem::take;

use ::regex::{Captures, NoExpand};

use crate::node::XNode;
use crate::program::regex::{RegexCall, RegexFunction};
use crate::value::{AtomicValue, EvalError, Item, Sequence};

use super::functions::Functions;

impl RegexCall {
    /// Calls the regex function with the evaluated `args`.
    pub(super) fn call<'a, TNode>(
        &self,
        args: &[Sequence<TNode>],
    ) -> Result<Sequence<TNode>, EvalError>
    where
        TNode: XNode<'a>,
    {
        let input = args
            .first()
            .map(Functions::<TNode>::text)
            .transpose()?
            .unwrap_or_default();
        let owned;
        let compiled = match &self.compiled {
            Some(compiled) => compiled,
            None => {
                let pattern = required(args, 1)?.unwrap_or_default();
                let flags = required(args, self.function.flags_index())?.unwrap_or_default();
                owned = self.function.compile(&pattern, &flags)?;

                &owned
            }
        };

        let regex = &compiled.regex;

        Ok(match self.function {
            RegexFunction::Matches => Sequence::from(regex.is_match(&input)),
            RegexFunction::Replace => {
                let replacement = required(args, 2)?.unwrap_or_default();
                if compiled.flags.contains('q') {
                    return Ok(Sequence::from(
                        regex
                            .replace_all(&input, NoExpand(&replacement))
                            .into_owned(),
                    ));
                }

                let pieces = Piece::parse(&replacement, regex.captures_len())?;
                let replaced = regex.replace_all(&input, |captures: &Captures<'_>| {
                    let mut out = String::new();
                    for piece in &pieces {
                        match piece {
                            Piece::Text(text) => out.push_str(text),
                            Piece::Group(index) => {
                                out.push_str(
                                    captures.get(*index).map_or("", |group| group.as_str()),
                                );
                            }
                        }
                    }

                    out
                });

                Sequence::from(replaced.into_owned())
            }
            RegexFunction::Tokenize if input.is_empty() => Sequence::new(),
            RegexFunction::Tokenize => regex
                .split(&input)
                .map(|part| Item::Atomic(AtomicValue::from(part.to_owned())))
                .collect(),
        })
    }
}

/// A part of a replacement string.
enum Piece {
    /// Text taken as is.
    Text(String),
    /// The text of a capturing group, empty if it did not take part in the match.
    Group(usize),
}

impl Piece {
    /// Splits `replacement` into text and group references; `groups` counts group 0, the whole
    /// match. A reference takes as many digits as still name an existing group.
    fn parse(replacement: &str, groups: usize) -> Result<Vec<Self>, EvalError> {
        let mut pieces = Vec::new();
        let mut text = String::new();
        let mut chars = replacement.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\\' => match chars.next() {
                    Some(escaped @ ('\\' | '$')) => text.push(escaped),
                    _ => {
                        return Err(EvalError::invalid_replacement(
                            "a backslash must be followed by `\\` or `$`",
                        ))
                    }
                },
                '$' => {
                    let mut index = chars.next().and_then(digit).ok_or_else(|| {
                        EvalError::invalid_replacement("a `$` must be followed by a digit")
                    })?;
                    while let Some(next) = chars.peek().copied().and_then(digit) {
                        let longer = index.saturating_mul(10).saturating_add(next);
                        if longer >= groups {
                            break;
                        }

                        index = longer;
                        chars.next();
                    }

                    pieces.push(Self::Text(take(&mut text)));
                    pieces.push(Self::Group(index));
                }
                c => text.push(c),
            }
        }

        pieces.push(Self::Text(text));

        Ok(pieces)
    }
}

/// The text of argument `index`, `None` if the call has no such argument. These arguments are
/// required strings, so the empty sequence is a type error.
fn required<'a, TNode>(args: &[Sequence<TNode>], index: usize) -> Result<Option<String>, EvalError>
where
    TNode: XNode<'a>,
{
    args.get(index)
        .map(|value| {
            if value.is_empty() {
                return Err(EvalError::new(
                    "XPTY0004",
                    "an empty sequence is not allowed here",
                ));
            }

            Functions::<TNode>::text(value)
        })
        .transpose()
}

/// The value of a decimal digit.
fn digit(c: char) -> Option<usize> {
    c.to_digit(10).and_then(|digit| usize::try_from(digit).ok())
}
