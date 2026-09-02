# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

### Changed

### Deprecated

### Removed

### Fixed

### Security

## [0.2.0] - 2026-09-02

### Changed

- Upgraded the `fuzzy-parser` dependency from `0.1` to `0.5`. Because
  `fuzzy_parser::Algorithm` and `fuzzy_parser::Correction` are part of this
  crate's public API (`Algorithm` re-export, `Extracted::corrections`,
  `ExtractError::RepairFailed::corrections`, `RepairMode::Fuzzy::algorithm`),
  this is a breaking change for downstream crates that also depend on
  `fuzzy-parser` directly.
- Internal: `FuzzyOptions` is now built through its builder methods, and the
  field-name repair pass reads corrections from the `RepairLog` that
  `repair_fields_with_list` returns.

## [0.1.0] - 2026-04-09

### Added

- Initial release.
- Layer 1 (`extract_json`): `&str` to `serde_json::Value` — `<think>` block
  strip, markdown fence and prose strip, bracket matching, sanitization
  (trailing commas, single quotes, unquoted keys, Python literals, comments,
  unclosed brackets and strings) and parsing.
- Layer 2 (`extract`): `&str` to `T` — adds fuzzy repair of field names and
  tagged-enum variant names via `#[derive(Extract)]`.
- `Extractor` / `ExtractorBuilder` for configurable input limits and repair
  modes (`RepairMode::Strict` / `RepairMode::Fuzzy`).
- `extract_verbose` / `Extractor::extract_verbose` returning applied
  corrections alongside the deserialized value.
- `extract_all` / `extract_json_all` for multiple JSON entities in one input.

[Unreleased]: https://github.com/ynishi/llm-extract/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/ynishi/llm-extract/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ynishi/llm-extract/releases/tag/v0.1.0
