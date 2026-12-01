# Changelog

All notable changes to `spatie-schema-org` will be documented in this file.

## 1.0.2 - 2026-12-01

- Republish the 2.0.0 implementation on the 1.x patch line. Version 2.0.0 is superseded.

- Preserve Schema.org's `3DModel` name in JSON-LD and string-based collection operations while retaining `ThreeDimensionalModel` and `three_dimensional_model()` in Rust. Replace the incorrect `ThreeDimensionalModel` string with `3DModel` when looking up, hiding or removing these nodes.

## 1.0.1 - 2026-11-30

- Update dependencies to their latest stable versions.

## 1.0.0 - 2026-11-24

- Fluent builders generated from Schema.org 30.0: 925 types, 1,529 properties, and 536 enumeration values.
- JSON-LD values, Serde output, HTML-safe scripts, and CSP nonces.
- Shared nested entities, identifier references, keyed graphs, visibility controls, and multi-typed entities.
- Reproducible generator, tested v1 guides, and stable/MSRV/security CI checks.
