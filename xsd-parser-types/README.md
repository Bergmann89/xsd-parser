# xsd-parser-types

Names, namespaces and XML values used by
[`xsd-parser`](https://github.com/Bergmann89/xsd-parser) and the code it generates.

<a href="https://github.com/Bergmann89/xsd-parser/blob/master/LICENSE"><img src="https://img.shields.io/crates/l/xsd-parser-types" alt="Crates.io License"></a> <a href="https://crates.io/crates/xsd-parser-types"><img src="https://img.shields.io/crates/v/xsd-parser-types" alt="Crates.io Version"></a> <a href="https://crates.io/crates/xsd-parser-types"><img src="https://img.shields.io/crates/d/xsd-parser-types" alt="Crates.io Total Downloads"></a> <a href="https://docs.rs/xsd-parser-types"><img src="https://img.shields.io/docsrs/xsd-parser-types" alt="docs.rs"></a> <a href="https://github.com/Bergmann89/xsd-parser/actions/workflows/main.yml"><img src="https://github.com/Bergmann89/xsd-parser/actions/workflows/main.yml/badge.svg" alt="Github CI"></a> <a href="https://deps.rs/repo/github/Bergmann89/xsd-parser"><img src="https://deps.rs/repo/github/Bergmann89/xsd-parser/status.svg" alt="Dependency Status"></a>

---

## Overview

`xsd-parser-types` contains the **base types** of
[`xsd-parser`](https://crates.io/crates/xsd-parser): small utility traits
(`AsAny`, `WithNamespace`), types for XML namespaces and raw byte handling, and
types for unstructured XML content (`xs:any`, `xs:anyAttribute`, mixed text), and the
checks for the facets of simple types (`facets`). With the feature `xml` it also
contains the built-in types of XSD as comparable values (in `xml`): `Integer` with up to
10,000 digits and `Decimal` with up to 28 fraction digits, both read exactly, `DateTime` for the eight
date and time types with the years -9999 to 9999 and 9 fraction digits of a second, and
`Duration` with a number of months and a time as `i64` seconds. `BuiltInType` lists every
built-in type of XSD 1.1 with its base type, item type and white space, and `TypedValue::parse`
checks the form and the range of a text and returns a `TypedValue`. Values compare as XSD
defines it (`1` equals `1.0`, `NaN` equals `NaN`, `P1Y` equals `P12M`), and the order has `None`
where there is none. A text that is valid but beyond a limit gives an own error and never a
wrong value.
It has no dependency on the other crates of the project and contains no
serializers or deserializers.

Generated code does not name this crate. It uses
[`xsd-parser-runtime`](https://crates.io/crates/xsd-parser-runtime), which
re-exports these types at the same place (`facets`, `misc`, `traits`, `xml`) and adds the
`quick-xml` serializers and deserializers for them. Depend on this crate only if
you need the types without the serializers. Users of the runtime enable `num` and
`base64` on the runtime, not on this crate.

## Features

```toml
[dependencies]
xsd-parser-types = { version = "0.5", features = [ "xml" ] }
```

Available features:

  - `xml` - enables the unstructured XML types and the data types (this brings `base64`, `const-hex`, `jiff`, `num-bigint`, `num-traits` and `rust_decimal`)
  - `quick-xml` - uses the `quick-xml` types in the XML types and enables the conversions from them (implies `xml`)
  - `base64` - enables the decoding type for `xs:base64Binary`
  - `num` - uses exact numbers for `xs:decimal` and `xs:integer` in `AnySimpleType`
  - `serde` - implements `Serialize` and `Deserialize` for `Text`, `HexString`, `HexBinary`, `Base64String` and, with `base64`, `Base64Binary`

## License

This crate is licensed under the MIT License.
