//! Names, literals, comments and the low-level token helpers.

use std::borrow::Cow;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::{from_utf8, FromStr};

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

/// Implementation of [`EQName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-EQName).
///
/// ```text
/// [112] EQName ::= QName | URIQualifiedName
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum EQName<'a> {
    /// Q name.
    QName(QName<'a>),
    /// Uri qualified name.
    URIQualifiedName(URIQualifiedName<'a>),
}

impl EQName<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> EQName<'static> {
        match self {
            Self::QName(x) => EQName::QName(x.into_owned()),
            Self::URIQualifiedName(x) => EQName::URIQualifiedName(x.into_owned()),
        }
    }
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

impl Display for EQName<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::QName(q) => q.fmt(f),
            Self::URIQualifiedName(u) => u.fmt(f),
        }
    }
}

/// Implementation of [`IntegerLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-IntegerLiteral).
///
/// ```text
/// [113] IntegerLiteral ::= Digits
/// [125] Digits         ::= [0-9]+
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IntegerLiteral(pub u128);

impl_deref_mut!(IntegerLiteral, u128);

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

impl Display for IntegerLiteral {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}", self.0)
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
pub struct DecimalLiteral(pub Decimal);

impl_deref_mut!(DecimalLiteral, Decimal);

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

/// Why [`exact_decimal`] rejected a decimal lexical form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecimalError {
    /// The value is outside the range of [`Decimal`].
    Range,
    /// The form has more fraction digits than [`Decimal`] keeps (28).
    Precision,
}

/// Parses `[-]digits.digits` into a [`Decimal`] without rounding.
///
/// [`Decimal::from_str`] silently rounds excess fraction digits. Trailing zeros carry no value,
/// so only the significant fraction digits are compared with the scale of the result.
pub(crate) fn exact_decimal(text: &str) -> Result<Decimal, DecimalError> {
    let value = Decimal::from_str(text).map_err(|_| DecimalError::Range)?;
    let significant = text
        .split_once('.')
        .map_or("", |(_, fraction)| fraction.trim_end_matches('0'));

    if significant.len() <= usize::try_from(value.scale()).unwrap_or(usize::MAX) {
        Ok(value)
    } else {
        Err(DecimalError::Precision)
    }
}

impl Display for DecimalLiteral {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if self.0.scale() == 0 {
            write!(f, "{}.0", self.0)
        } else {
            write!(f, "{}", self.0)
        }
    }
}

/// Implementation of [`DoubleLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-DoubleLiteral).
///
/// ```text
/// [115] DoubleLiteral ::= (("." Digits) | (Digits ("." [0-9]*)?)) [eE] [+-]? Digits
/// [125] Digits        ::= [0-9]+
/// ```
#[derive(Debug, Clone)]
pub struct DoubleLiteral(pub f64);

impl_deref_mut!(DoubleLiteral, f64);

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

impl Eq for DoubleLiteral {}

impl PartialEq for DoubleLiteral {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq(&other.0)
    }
}

impl Display for DoubleLiteral {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{:e}", self.0)
    }
}

/// Implementation of [`StringLiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-StringLiteral).
///
/// ```text
/// [116] StringLiteral ::= ('"' (EscapeQuot | [^"])* '"') | ("'" (EscapeApos | [^'])* "'")
/// [119] EscapeQuot ::= '""'
/// [120] EscapeApos ::= "''"
/// ```
#[derive(Clone, Eq, PartialEq)]
pub struct StringLiteral<'a>(Cow<'a, [u8]>, char);

impl StringLiteral<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> StringLiteral<'static> {
        StringLiteral(Cow::Owned(self.0.into_owned()), self.1)
    }
}

impl_deref!(StringLiteral<'a>, Cow<'a, [u8]>);

impl_nom_parser! {
    fn StringLiteral<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        /// The text between the quotes, with a doubled quote kept as two quotes.
        fn quoted(input: &[u8], quote: u8) -> IResult<&[u8], &[u8]> {
            let fail = || Err::Error(Error::new(input, ErrorKind::Tag));
            let body = input.strip_prefix(&[quote]).ok_or_else(fail)?;
            let mut start = 0;
            loop {
                let offset = body
                    .get(start..)
                    .and_then(|tail| tail.iter().position(|&c| c == quote))
                    .ok_or_else(fail)?;
                let close = start + offset;
                let (text, rest) = body.split_at(close);
                let rest = rest.get(1..).ok_or_else(fail)?;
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

impl Display for StringLiteral<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self(x, s) = self;

        write!(f, "{s}")?;
        format_utf8_slice(x, f)?;
        write!(f, "{s}")?;

        Ok(())
    }
}

impl std::fmt::Debug for StringLiteral<'_> {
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
pub struct URIQualifiedName<'a> {
    /// Namespace uri.
    pub namespace_uri: BracedURILiteral<'a>,
    /// Local name.
    pub local_name: NCName<'a>,
}

impl URIQualifiedName<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> URIQualifiedName<'static> {
        URIQualifiedName {
            namespace_uri: self.namespace_uri.into_owned(),
            local_name: self.local_name.into_owned(),
        }
    }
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

impl Display for URIQualifiedName<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self {
            namespace_uri,
            local_name,
        } = self;

        write!(f, "{namespace_uri}{local_name}")
    }
}

/// Implementation of [`BracedURILiteral`](https://www.w3.org/TR/xpath-31/#prod-xpath31-BracedURILiteral).
///
/// ```text
/// [118] BracedURILiteral ::= "Q" "{" [^{}]* "}"
/// ```
#[derive(Clone, Eq, PartialEq)]
pub struct BracedURILiteral<'a>(pub Cow<'a, [u8]>);

impl BracedURILiteral<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> BracedURILiteral<'static> {
        BracedURILiteral(Cow::Owned(self.0.into_owned()))
    }
}

impl_deref_mut!(BracedURILiteral<'a>, Cow<'a, [u8]>);

impl_nom_parser! {
    fn BracedURILiteral<'a>::nom(input: &'a [u8]) -> IResult<&'a [u8], Self> {
        let rest = input.trim_ascii();

        delimited(trim0(tag("Q{")), take_until("}"), trim0(tag("}")))
            .map(|b: &[u8]| Self(Cow::Borrowed(b.trim_ascii())))
            .parse(rest)
    }
}

impl Display for BracedURILiteral<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "Q{{")?;
        format_utf8_slice(&self.0, f)?;
        write!(f, "}}")?;

        Ok(())
    }
}

impl std::fmt::Debug for BracedURILiteral<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "BracedURILiteral(\"")?;
        format_utf8_slice(&self.0, f)?;
        write!(f, "\")")?;

        Ok(())
    }
}

/// Implementation of [`Comment`](https://www.w3.org/TR/xpath-31/#prod-xpath31-Comment).
///
/// ```text
/// [121] Comment         ::= "(:" (CommentContents | Comment)* ":)"
/// [124] Char            ::= [http://www.w3.org/TR/REC-xml#NT-Char]XML
/// [126] CommentContents ::= (Char+ - (Char* ('(:' | ':)') Char*))
/// ```
#[derive(Clone, Eq, PartialEq)]
pub struct Comment<'a>(pub Cow<'a, [u8]>);

impl Comment<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> Comment<'static> {
        Comment(Cow::Owned(self.0.into_owned()))
    }
}

impl_deref_mut!(Comment<'a>, Cow<'a, [u8]>);

impl Display for Comment<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "(:")?;
        format_utf8_slice(&self.0, f)?;
        write!(f, ":)")?;

        Ok(())
    }
}

impl std::fmt::Debug for Comment<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "Comment(\"")?;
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
pub struct QName<'a> {
    /// Prefix.
    pub prefix: Option<NCName<'a>>,
    /// Local.
    pub local: NCName<'a>,
}

impl QName<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> QName<'static> {
        QName {
            prefix: self.prefix.map(NCName::into_owned),
            local: self.local.into_owned(),
        }
    }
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

impl Display for QName<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let Self { prefix, local } = self;

        match prefix {
            Some(prefix) => write!(f, "{prefix}:{local}"),
            None => local.fmt(f),
        }
    }
}

/// Implementation of [`NCName`](https://www.w3.org/TR/xpath-31/#prod-xpath31-NCName).
///
/// ```text
/// [123] NCName ::= Names  (per [XML Namespaces spec](http://www.w3.org/TR/REC-xml-names/#NT-NCName))
/// ```
#[derive(Clone, Eq, PartialEq)]
pub struct NCName<'a>(pub Cow<'a, [u8]>);

impl NCName<'_> {
    /// Converts the object to an owned version of the same type with a `'static` lifetime.
    #[must_use]
    pub fn into_owned(self) -> NCName<'static> {
        NCName(Cow::Owned(self.0.into_owned()))
    }
}

impl_deref_mut!(NCName<'a>, Cow<'a, [u8]>);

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

impl Display for NCName<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        format_utf8_slice(&self.0, f)
    }
}

impl std::fmt::Debug for NCName<'_> {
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
