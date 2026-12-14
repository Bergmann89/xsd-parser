# XRechnung Schematron 2.6.0

- Upstream: https://github.com/itplr-kosit/xrechnung-schematron
- Tag: `v2.6.0`
- Archive: https://github.com/itplr-kosit/xrechnung-schematron/archive/refs/tags/v2.6.0.tar.gz
- sha256: `0e0957d1e9e8ff917ce65622c7dfde89501d2febd24286aae4dec16d627fe720`
- License: Apache 2.0 (`LICENSE`)

## Counts on the upstream archive

- `test/instances/**/*.xml`: 354 (`cii` 128, `ubl-cn` 93, `ubl-inv` 133)

## Vendored unchanged

`LICENSE`, `schematron/common.sch`, `schematron/cii/XRechnung-CII-validation.sch`, `schematron/ubl/XRechnung-UBL-validation.sch` (from `src/validation/schematron/`), `instances/{cii,ubl-inv,ubl-cn}/` (from `test/instances/`).

## Not vendored

Everything else (XSLT, docs, build files, tools).
