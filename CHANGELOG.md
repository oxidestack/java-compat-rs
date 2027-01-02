# Changelog

<!-- markdownlint-configure-file { "MD013": false, "MD024": { "siblings_only": true } } -->

All notable changes to java-compat-rs, newest release first. The layout is
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/)'s, with sections for the crate's users: Action
required, Features, Bug fixes, Performance and Other changes. The versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

The changes since the last release are the release notes of the commits after its tag; a release gathers them into
its section below.

## [0.1.1] - 2027-01-02

Nothing in the public API changes.

### Features

- `\N{name}` in a regex now matches the character the JDK names, in any case, instead of always failing as an unknown character name. (regex, 3c905c5)

### Bug fixes

- Patterns with an optional part between two repetitions, such as `\d+\.?\d+`, no longer match input that Java rejects, and nested repetitions such as `(a+?)*` or `(a*)*` give the matches and groups Java gives. A few patterns that nest repetitions of overlapping parts before a look-around, a `$`, a `\b` or a back reference, such as `(?:a+b?a+)+$`, may now throw `StackOverflowError` on long input that does not match, where they used to answer. (regex, c872180)
- `ChoiceFormat` and `MessageFormat.toPattern` follow the recorded JDK 26 behaviour for pieces without a relation and for braces in subformat patterns. (text, bd9f531)

## [0.1.0] - 2026-11-19

The first release, published to crates.io from the commit tagged `v0.1.0`. It has no earlier version to upgrade from.

[0.1.1]: https://github.com/oxidestack/java-compat-rs/compare/v0.1.0...v0.1.1
