# EN 16931 validation artefacts 1.3.17

- Upstream: https://github.com/ConnectingEurope/eInvoicing-EN16931
- Tag: `validation-1.3.17`
- Archive: https://github.com/ConnectingEurope/eInvoicing-EN16931/archive/refs/tags/validation-1.3.17.tar.gz
- sha256: `44b3a8ffd4b0d0b88e9da0d5f6beae065bbf7b28ae398df8044506635b5e19f7`
- License: EUPL 1.2 (`LICENSE.txt`)

## Counts on the upstream archive

- `<test>` elements in `test/cii`, `test/Invoice-unit-UBL`, `test/CreditNote-unit-UBL`: 1140 (9 in 2 files, 915 in 206 files, 216 in 71 files)
- `cii/examples`: 15 `.xml` files
- `ubl/examples`: 19 `.xml` files upstream, 18 vendored

## Vendored unchanged

`LICENSE.txt`, `cii/schematron/` and `ubl/schematron/` (validation file, `abstract/`, `CII/` or `UBL/`, `codelist/`, `preprocessed/`), `cii/examples/`, `ubl/examples/`, `test/cii/`, `test/Invoice-unit-UBL/`, `test/CreditNote-unit-UBL/`.

## Not vendored

- `ubl/examples/FT G2G_TD01 con Allegato, Bonifico e Split Payment.xml` (3.3 MB)
- `edifact/`, `xslt/`, `codelist/` (genericode sources), `test/testfiles/`, build scripts
