//! Names, literals, comments and the low-level token helpers.

use std::borrow::Cow;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::str::from_utf8;

use nom::{
    branch::alt,
    bytes::complete::{tag, take_until, take_while, take_while1},
    character::complete::{digit0, digit1, multispace0},
    combinator::{opt, recognize},
    error::{Error, ErrorKind, ParseError as NomParseError},
    sequence::{delimited, preceded},
    AsChar, Err, IResult, Input, Parser,
};
use rust_decimal::Decimal;

use crate::value::exact_decimal;

/// Implementation of [`EQName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-EQName).
///
/// ```text
/// [112] EQName ::= QName | URIQualifiedName
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum EQName<'a> {
    /// Q name.
    QName(QName<'a>),
    /// Uri qualified name.
    URIQualifiedName(URIQualifiedName<'a>),
}

impl_nom_parser! {
    fn EQName<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        alt((
            URIQualifiedName::nom.map(Self::URIQualifiedName),
            QName::nom.map(Self::QName),
        ))
        .parse(rest)
    }
}

/// Implementation of [`IntegerLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-IntegerLiteral).
///
/// ```text
/// [113] IntegerLiteral ::= Digits
/// [125] Digits         ::= [0-9]+
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct IntegerLiteral(pub(crate) u128);

impl_nom_parser! {
    fn IntegerLiteral::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        recognize(digit1)
            .map_res(|b: &[u8]| {
                let s = from_utf8(b).map_err(|_| ())?;
                let v = s.parse::<u128>().map_err(|_| ())?;

                Ok::<Self, ()>(Self(v))
            })
            .parse(rest)
    }
}

/// Implementation of [`DecimalLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-DecimalLiteral).
///
/// ```text
/// [114] DecimalLiteral ::= ("." Digits) | (Digits "." [0-9]*)
/// [125] Digits         ::= [0-9]+
/// ```
///
/// The value is exact and keeps its scale (`1.50` stays `1.50`). A literal with more than 28
/// fraction digits, more than 28-29 significant digits in total, or a value beyond the range of
/// [`Decimal`] is a parse error.
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DecimalLiteral(pub(crate) Decimal);

impl_nom_parser! {
    fn DecimalLiteral::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        let (after, literal) = recognize(alt((
            (tag("."), digit1).map(|_| ()),
            (digit1, tag("."), digit0).map(|_| ()),
        )))
        .parse(rest)?;
        let text = from_utf8(literal)
            .map_err(|_| Err::Error(Error::new(rest, ErrorKind::Digit)))?;
        let text = match (text.strip_prefix('.'), text.strip_suffix('.')) {
            (Some(fraction), _) => format!("0.{fraction}"),
            (_, Some(integer)) => format!("{integer}.0"),
            _ => text.to_owned(),
        };

        // A valid literal that `xs:decimal` cannot hold is final: no other literal matches it.
        match exact_decimal(&text) {
            Ok(value) => Ok((after, Self(value))),
            Err(_) => Err(Err::Failure(Error::new(rest, ErrorKind::LengthValue))),
        }
    }
}

/// Implementation of [`DoubleLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-DoubleLiteral).
///
/// ```text
/// [115] DoubleLiteral ::= (("." Digits) | (Digits ("." [0-9]*)?)) [eE] [+-]? Digits
/// [125] Digits        ::= [0-9]+
/// ```
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DoubleLiteral(pub(crate) f64);

impl_nom_parser! {
    fn DoubleLiteral::nom(input: &[u8]) -> IResult<&[u8], Self> {
        let rest = input.trim_ascii();

        recognize((
            alt((
                (tag("."), digit1).map(|_| ()),
                (digit1, opt((tag("."), digit0))).map(|_| ()),
            )),
            alt((tag("e"), tag("E"))),
            opt(alt((tag("+"), tag("-")))),
            digit1,
        ))
        .map_res(|b: &[u8]| {
            let s = from_utf8(b).map_err(|_| ())?;
            let v = s.parse::<f64>().map_err(|_| ())?;

            Ok::<Self, ()>(Self(v))
        })
        .parse(rest)
    }
}

// A literal is parsed from digits and never NaN, so equality is reflexive.
impl Eq for DoubleLiteral {}

/// Implementation of [`StringLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-StringLiteral).
///
/// ```text
/// [116] StringLiteral ::= ('"' (EscapeQuot | [^"])* '"') | ("'" (EscapeApos | [^'])* "'")
/// [119] EscapeQuot ::= '""'
/// [120] EscapeApos ::= "''"
/// ```
#[derive(Clone, Eq, PartialEq)]
pub(crate) struct StringLiteral<'a>(Cow<'a, [u8]>, char);

impl_nom_parser! {
    fn StringLiteral<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        /// The text between the quotes, with a doubled quote kept as two quotes.
        fn quoted(input: &[u8], quote: u8) -> IResult<&[u8], &[u8]> {
            let fail = Err::Error(Error::new(input, ErrorKind::Tag));
            let body = input.strip_prefix(&[quote]).ok_or(fail.clone())?;
            let mut start = 0;
            loop {
                let offset = body
                    .get(start..)
                    .and_then(|tail| tail.iter().position(|&c| c == quote))
                    .ok_or(fail.clone())?;
                let close = start + offset;
                let (text, rest) = body.split_at(close);
                let rest = rest.get(1..).ok_or(fail.clone())?;
                if rest.first() == Some(&quote) {
                    start = close + 2;
                } else {
                    return Ok((rest, text));
                }
            }
        }

        let rest = input.trim_ascii();

        alt((
            (|i| quoted(i, b'"')).map(|b: &[u8]| Self(Cow::Borrowed(b), '"')),
            (|i| quoted(i, b'\'')).map(|b: &[u8]| Self(Cow::Borrowed(b), '\'')),
        ))
        .parse(rest)
    }
}

impl StringLiteral<'_> {
    /// The text of the literal, a doubled quote collapsed into one.
    pub(crate) fn value(&self) -> String {
        let quote = self.1;

        String::from_utf8_lossy(&self.0).replace(&format!("{quote}{quote}"), &quote.to_string())
    }
}

impl Debug for StringLiteral<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "StringLiteral(\"")?;
        format_utf8_slice(&self.0, f)?;
        write!(f, "\")")?;

        Ok(())
    }
}

/// Implementation of [`URIQualifiedName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-URIQualifiedName).
///
/// ```text
/// [117] URIQualifiedName ::= BracedURILiteral NCName
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct URIQualifiedName<'a> {
    /// Namespace uri.
    pub(crate) namespace_uri: BracedURILiteral<'a>,
    /// Local name.
    pub(crate) local_name: NCName<'a>,
}

impl_nom_parser! {
    fn URIQualifiedName<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        (BracedURILiteral::nom, NCName::nom)
            .map(|(namespace_uri, local_name)| Self {
                namespace_uri,
                local_name,
            })
            .parse(rest)
    }
}

/// Implementation of [`BracedURILiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-BracedURILiteral).
///
/// ```text
/// [118] BracedURILiteral ::= "Q" "{" [^{}]* "}"
/// ```
#[derive(Clone, Eq, PartialEq)]
pub(crate) struct BracedURILiteral<'a>(pub(crate) Cow<'a, [u8]>);

impl_nom_parser! {
    fn BracedURILiteral<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("Q{")), take_until("}"), trim0(tag("}")))
            .map(|b: &[u8]| Self(Cow::Borrowed(b.trim_ascii())))
            .parse(rest)
    }
}

impl Debug for BracedURILiteral<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "BracedURILiteral(\"")?;
        format_utf8_slice(&self.0, f)?;
        write!(f, "\")")?;

        Ok(())
    }
}

/// Implementation of [`QName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-QName).
///
/// ```text
/// [122] QName ::= Names (per [XML Namespaces spec](http://www.w3.org/TR/REC-xml-names/#NT-QName))
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct QName<'a> {
    /// Prefix.
    pub(crate) prefix: Option<NCName<'a>>,
    /// Local.
    pub(crate) local: NCName<'a>,
}

impl_nom_parser! {
    fn QName<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        let (rest, first) = NCName::nom(rest)?;
        let (rest, second) = opt(preceded(tag(":"), NCName::nom)).parse(rest)?;

        let ret = if let Some(local) = second {
            Self {
                prefix: Some(first),
                local,
            }
        } else {
            Self {
                prefix: None,
                local: first,
            }
        };

        Ok((rest, ret))
    }
}

impl QName<'_> {
    /// Whether the name is a keyword that starts a kind test or a construct, so no function of
    /// this name can be called.
    pub(super) fn is_reserved_function_name(&self) -> bool {
        self.prefix.is_none() && RESERVED_FUNCTION_NAMES.contains(&&*self.local.0)
    }
}

/// Implementation of [`NCName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NCName).
///
/// ```text
/// [123] NCName ::= Names  (per [XML Namespaces spec](http://www.w3.org/TR/REC-xml-names/#NT-NCName))
/// ```
#[derive(Clone, Eq, PartialEq)]
pub(crate) struct NCName<'a>(pub(crate) Cow<'a, [u8]>);

impl_nom_parser! {
    fn NCName<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        fn is_ncname_start(b: u8) -> bool {
            b.is_ascii_alphabetic() || b == b'_'
        }

        fn is_ncname_char(b: u8) -> bool {
            is_ncname_start(b) || b.is_ascii_digit() || b == b'-' || b == b'.'
        }

        let rest = input.trim_ascii();

        recognize((take_while1(is_ncname_start), take_while(is_ncname_char)))
            .map(|b| Self(Cow::Borrowed(b)))
            .parse(rest)
    }
}

impl Debug for NCName<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "NCName(\"")?;
        format_utf8_slice(&self.0, f)?;
        write!(f, "\")")?;

        Ok(())
    }
}

pub(super) fn trim0<I, E, F>(parser: F) -> impl Parser<I, Output = F::Output, Error = E>
where
    I: Input,
    I::Item: AsChar,
    E: NomParseError<I>,
    F: Parser<I, Error = E>,
{
    delimited(multispace0, parser, multispace0)
}

pub(super) fn format_utf8_slice(bytes: &[u8], f: &mut Formatter<'_>) -> FmtResult {
    f.write_str(&String::from_utf8_lossy(bytes))
}

/// The names of the kind tests and the other constructs written like a function call.
const RESERVED_FUNCTION_NAMES: &[&[u8]] = &[
    b"array",
    b"attribute",
    b"comment",
    b"document-node",
    b"element",
    b"empty-sequence",
    b"function",
    b"if",
    b"item",
    b"map",
    b"namespace-node",
    b"node",
    b"processing-instruction",
    b"schema-attribute",
    b"schema-element",
    b"switch",
    b"text",
    b"typeswitch",
];
