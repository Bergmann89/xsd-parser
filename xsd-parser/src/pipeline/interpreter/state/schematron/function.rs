//! Reads `xsl:function` from the foreign elements of a Schematron schema.

use std::borrow::Cow;
use std::str::from_utf8;

use xsd_parser_runtime::xml::AnyElement;

use crate::models::{
    meta::{
        FunctionBody, FunctionMeta, FunctionParam, FunctionResult, FunctionValue, FunctionVariable,
    },
    schema::sch::Ns,
};

use super::{Kind, MAX_DEPTH};

impl FunctionMeta {
    /// Reads `element` as `xsl:function`, foreign elements are ignored.
    ///
    /// Every other XSL element is unsupported, and so is a function under a
    /// query binding other than `xslt2` and `xslt3`. The prefix of the function
    /// name is looked up in the in-scope `xmlns` declarations first, then in the
    /// `ns` declarations of the schema, like the XSLT implementations emit them.
    pub(super) fn read(
        element: &AnyElement,
        binding: Option<&str>,
        declared: &[Ns],
    ) -> Result<Option<Self>, Kind> {
        let Some(local) = xsl_name(element)? else {
            return Ok(None);
        };

        if local != "function" {
            return Err(Kind::unsupported(format!("xsl:{local}"), "schema"));
        }

        if !matches!(binding, Some("xslt2" | "xslt3")) {
            return Err(Kind::unsupported(
                "xsl:function",
                format!("queryBinding '{}'", binding.unwrap_or_default()),
            ));
        }

        let name = attribute(element, "name")?
            .ok_or_else(|| Kind::unsupported("xsl:function without name", "schema"))?;
        let (prefix, local) = name.split_once(':').unwrap_or(("", &name));
        let namespace = if prefix.is_empty() {
            None
        } else {
            Some(namespace(element, prefix, declared)?.ok_or_else(|| {
                Kind::unsupported(
                    format!("undeclared prefix of xsl:function {name}"),
                    "schema",
                )
            })?)
        };

        let at = format!("xsl:function {name}");
        let mut params = Vec::new();
        let body = FunctionBody::read(element, Some(&mut params), &at, 0)?;
        let mut namespaces = element
            .namespaces
            .iter()
            .map(|(prefix, uri)| {
                Ok(Ns {
                    uri: utf8(&uri.0, &at)?.to_owned(),
                    prefix: utf8(&prefix.0, &at)?.to_owned(),
                    any_attribute: Default::default(),
                })
            })
            .collect::<Result<Vec<_>, Kind>>()?;
        namespaces.sort_by(|a, b| a.prefix.cmp(&b.prefix));

        Ok(Some(Self {
            namespace,
            name: local.to_owned(),
            as_: attribute(element, "as")?,
            params,
            body,
            namespaces,
        }))
    }
}

impl FunctionBody {
    /// Reads the `variable`s and the result from the children of `element`. Only the
    /// function itself passes `params`.
    fn read(
        element: &AnyElement,
        mut params: Option<&mut Vec<FunctionParam>>,
        at: &str,
        depth: usize,
    ) -> Result<Self, Kind> {
        if depth > MAX_DEPTH {
            return Err(Kind::TooDeep {
                limit: MAX_DEPTH,
                at: at.to_owned(),
            });
        }

        let mut variables = Vec::new();
        let mut result = None;

        for child in children(element, at)? {
            let Some(local) = xsl_name(child)? else {
                continue;
            };

            if result.is_some() {
                return Err(Kind::unsupported(
                    format!("xsl:{local} after the result"),
                    at,
                ));
            }

            match (local.as_str(), params.as_deref_mut()) {
                ("param", Some(params)) if variables.is_empty() => params.push(FunctionParam {
                    name: required(child, "name", at)?,
                    as_: attribute(child, "as")?,
                }),
                ("variable", _) => variables.push(FunctionVariable::read(child, at, depth)?),
                ("sequence", _) => {
                    result = Some(FunctionResult::Sequence {
                        select: required(child, "select", at)?,
                    });
                }
                ("choose", _) => result = Some(FunctionResult::read_choose(child, at, depth)?),
                _ => return Err(Kind::unsupported(format!("xsl:{local}"), at)),
            }
        }

        let result =
            result.ok_or_else(|| Kind::unsupported("xsl:function body without a result", at))?;

        Ok(Self { variables, result })
    }
}

impl FunctionVariable {
    fn read(element: &AnyElement, at: &str, depth: usize) -> Result<Self, Kind> {
        let value = if let Some(select) = attribute(element, "select")? {
            FunctionValue::Select(select)
        } else if !element.child_elements().is_empty() {
            FunctionValue::Body(Box::new(FunctionBody::read(element, None, at, depth + 1)?))
        } else {
            FunctionValue::Text(element.text())
        };

        Ok(Self {
            name: required(element, "name", at)?,
            as_: attribute(element, "as")?,
            value,
        })
    }
}

impl FunctionResult {
    /// Reads an `xsl:choose` with its `xsl:when` branches and the optional `xsl:otherwise`. At
    /// least one `xsl:when` is required, any other child is unsupported.
    fn read_choose(element: &AnyElement, at: &str, depth: usize) -> Result<Self, Kind> {
        let mut when = Vec::new();
        let mut otherwise = None;

        for child in children(element, at)? {
            match xsl_name(child)?.as_deref() {
                None => (),
                Some("when") if otherwise.is_none() => {
                    when.push((
                        required(child, "test", at)?,
                        FunctionBody::read(child, None, at, depth + 1)?,
                    ));
                }
                Some("otherwise") if otherwise.is_none() => {
                    otherwise = Some(Box::new(FunctionBody::read(child, None, at, depth + 1)?));
                }
                Some(local) => {
                    return Err(Kind::unsupported(format!("xsl:{local} in xsl:choose"), at))
                }
            }
        }

        if when.is_empty() {
            return Err(Kind::unsupported("xsl:choose without xsl:when", at));
        }

        Ok(Self::Choose { when, otherwise })
    }
}

/// The child elements, comments and whitespace are skipped, other text is unsupported.
fn children<'a>(element: &'a AnyElement, at: &str) -> Result<Vec<&'a AnyElement>, Kind> {
    if !element.text().trim().is_empty() {
        return Err(Kind::unsupported("text in an xsl element", at));
    }

    Ok(element.child_elements())
}

/// The local name if `element` is in the XSL namespace, `None` for a foreign element.
fn xsl_name(element: &AnyElement) -> Result<Option<String>, Kind> {
    let name = element
        .qname()
        .map_err(|error| {
            Kind::unsupported(format!("name that is not UTF-8: {error}"), "xsl element")
        })?
        .0;
    let (prefix, local) = name.split_once(':').unwrap_or(("", name));

    Ok((namespace(element, prefix, &[])?.as_deref() == Some(XSL)).then(|| local.to_owned()))
}

fn namespace(element: &AnyElement, prefix: &str, declared: &[Ns]) -> Result<Option<String>, Kind> {
    let in_scope = element.resolve_prefix(prefix).map_err(|error| {
        Kind::unsupported(format!("name that is not UTF-8: {error}"), "namespace")
    })?;

    Ok(in_scope.map(ToOwned::to_owned).or_else(|| {
        declared
            .iter()
            .find(|ns| ns.prefix == prefix)
            .map(|ns| ns.uri.clone())
    }))
}

fn attribute(element: &AnyElement, name: &str) -> Result<Option<String>, Kind> {
    Ok(element
        .attribute_value(name)
        .map_err(|error| {
            Kind::unsupported(format!("invalid attribute {name}: {error}"), "xsl element")
        })?
        .map(Cow::into_owned))
}

fn required(element: &AnyElement, name: &str, at: &str) -> Result<String, Kind> {
    attribute(element, name)?
        .ok_or_else(|| Kind::unsupported(format!("xsl element without {name}"), at))
}

fn utf8<'a>(bytes: &'a [u8], at: &str) -> Result<&'a str, Kind> {
    from_utf8(bytes)
        .map_err(|error| Kind::unsupported(format!("name that is not UTF-8: {error}"), at))
}

const XSL: &str = "http://www.w3.org/1999/XSL/Transform";
