//! Reads `xsl:function` from the foreign elements of a Schematron schema.

use std::borrow::Cow;
use std::str::from_utf8;

use xsd_parser_types::xml::{AnyElement, Value};

use crate::models::meta::{
    FunctionBody, FunctionMeta, FunctionParam, FunctionResult, FunctionValue, FunctionVariable,
};
use crate::models::schema::sch::Ns;

use super::Kind;

const XSL: &str = "http://www.w3.org/1999/XSL/Transform";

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
) -> Result<Option<FunctionMeta>, Kind> {
    let Some(local) = xsl_name(element)? else {
        return Ok(None);
    };
    if local != "function" {
        return Err(unsupported(format!("xsl:{local}"), "schema"));
    }
    if !matches!(binding, Some("xslt2" | "xslt3")) {
        return Err(unsupported(
            "xsl:function",
            format!("queryBinding '{}'", binding.unwrap_or_default()),
        ));
    }

    let name = attribute(element, "name")?
        .ok_or_else(|| unsupported("xsl:function without name", "schema"))?;
    let (prefix, local) = name.split_once(':').unwrap_or(("", &name));
    let namespace = if prefix.is_empty() {
        None
    } else {
        Some(namespace(element, prefix, declared)?.ok_or_else(|| {
            unsupported(
                format!("undeclared prefix of xsl:function {name}"),
                "schema",
            )
        })?)
    };

    let at = format!("xsl:function {name}");
    let mut params = Vec::new();
    let body = body(element, Some(&mut params), &at)?;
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

    Ok(Some(FunctionMeta {
        namespace,
        name: local.to_owned(),
        as_: attribute(element, "as")?,
        params,
        body,
        namespaces,
    }))
}

/// Reads the `variable`s and the result from the children of `element`. Only the
/// function itself passes `params`.
fn body(
    element: &AnyElement,
    mut params: Option<&mut Vec<FunctionParam>>,
    at: &str,
) -> Result<FunctionBody, Kind> {
    let mut variables = Vec::new();
    let mut result = None;

    for child in children(element, at)? {
        let Some(local) = xsl_name(child)? else {
            continue;
        };
        if result.is_some() {
            return Err(unsupported(format!("xsl:{local} after the result"), at));
        }

        match (local.as_str(), params.as_deref_mut()) {
            ("param", Some(params)) if variables.is_empty() => params.push(FunctionParam {
                name: required(child, "name", at)?,
                as_: attribute(child, "as")?,
            }),
            ("variable", _) => variables.push(variable(child, at)?),
            ("sequence", _) => {
                result = Some(FunctionResult::Sequence(required(child, "select", at)?));
            }
            ("choose", _) => result = Some(choose(child, at)?),
            _ => return Err(unsupported(format!("xsl:{local}"), at)),
        }
    }

    let result = result.ok_or_else(|| unsupported("xsl:function body without a result", at))?;

    Ok(FunctionBody { variables, result })
}

fn variable(element: &AnyElement, at: &str) -> Result<FunctionVariable, Kind> {
    let value = if let Some(select) = attribute(element, "select")? {
        FunctionValue::Select(select)
    } else if element
        .values
        .iter()
        .any(|x| matches!(x, Value::Element(_)))
    {
        FunctionValue::Body(Box::new(body(element, None, at)?))
    } else {
        FunctionValue::Text(text(element))
    };

    Ok(FunctionVariable {
        name: required(element, "name", at)?,
        as_: attribute(element, "as")?,
        value,
    })
}

fn choose(element: &AnyElement, at: &str) -> Result<FunctionResult, Kind> {
    let mut when = Vec::new();
    let mut otherwise = None;

    for child in children(element, at)? {
        match xsl_name(child)?.as_deref() {
            None => (),
            Some("when") if otherwise.is_none() => {
                when.push((required(child, "test", at)?, body(child, None, at)?));
            }
            Some("otherwise") if otherwise.is_none() => {
                otherwise = Some(Box::new(body(child, None, at)?));
            }
            Some(local) => return Err(unsupported(format!("xsl:{local} in xsl:choose"), at)),
        }
    }
    if when.is_empty() {
        return Err(unsupported("xsl:choose without xsl:when", at));
    }

    Ok(FunctionResult::Choose { when, otherwise })
}

/// The child elements, comments and whitespace are skipped, other text is unsupported.
fn children<'a>(element: &'a AnyElement, at: &str) -> Result<Vec<&'a AnyElement>, Kind> {
    let mut ret = Vec::new();

    for value in &element.values {
        match value {
            Value::Element(x) => ret.push(x),
            Value::Comment(_) => (),
            Value::Text(_) | Value::CData(_) => {
                if !text_of(value).trim().is_empty() {
                    return Err(unsupported("text in an xsl element", at));
                }
            }
        }
    }

    Ok(ret)
}

/// The text and CDATA children of `element`.
fn text(element: &AnyElement) -> String {
    element.values.iter().map(text_of).collect()
}

fn text_of(value: &Value<'_>) -> String {
    match value {
        Value::Text(x) => x.xml10_content().into_owned(),
        Value::CData(x) => x.xml10_content().into_owned(),
        Value::Element(_) | Value::Comment(_) => String::new(),
    }
}

/// The local name if `element` is in the XSL namespace, `None` for a foreign element.
fn xsl_name(element: &AnyElement) -> Result<Option<String>, Kind> {
    let name = utf8(&element.name, "xsl element")?;
    let (prefix, local) = name.split_once(':').unwrap_or(("", name));

    Ok((namespace(element, prefix, &[])?.as_deref() == Some(XSL)).then(|| local.to_owned()))
}

fn namespace(element: &AnyElement, prefix: &str, declared: &[Ns]) -> Result<Option<String>, Kind> {
    let in_scope = element
        .namespaces
        .get(prefix.as_bytes())
        .map(|x| utf8(&x.0, "namespace").map(ToOwned::to_owned))
        .transpose()?;

    Ok(in_scope.or_else(|| {
        declared
            .iter()
            .find(|ns| ns.prefix == prefix)
            .map(|ns| ns.uri.clone())
    }))
}

fn attribute(element: &AnyElement, name: &str) -> Result<Option<String>, Kind> {
    element
        .attributes
        .get(name.as_bytes())
        .map(|x| {
            x.unescape()
                .map(Cow::into_owned)
                .map_err(|_| unsupported(format!("invalid attribute {name}"), "xsl element"))
        })
        .transpose()
}

fn required(element: &AnyElement, name: &str, at: &str) -> Result<String, Kind> {
    attribute(element, name)?.ok_or_else(|| unsupported(format!("xsl element without {name}"), at))
}

fn utf8<'a>(bytes: &'a [u8], at: &str) -> Result<&'a str, Kind> {
    from_utf8(bytes).map_err(|_| unsupported("name that is not UTF-8", at))
}

fn unsupported(construct: impl Into<String>, at: impl Into<String>) -> Kind {
    Kind::Unsupported {
        construct: construct.into(),
        at: at.into(),
    }
}
