# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/satz-rs/satz-plugin-highlightjs/compare/v0.1.0...v0.2.0) - 2027-01-02

### Features

- distribute the Wasm plugin as a signed gzip download ([#3](https://github.com/satz-rs/satz-plugin-highlightjs/pull/3))

### Fixes

- *(release)* skip Rust API checks for the Wasm plugin ([#5](https://github.com/satz-rs/satz-plugin-highlightjs/pull/5))
- sign and attest the raw Wasm module ([#4](https://github.com/satz-rs/satz-plugin-highlightjs/pull/4))

## [0.1.0](https://github.com/satz-rs/satz-plugin-highlightjs/releases/tag/v0.1.0) - 2027-01-01

### Features

- add Highlight.js highlighting for Satz

### Fixes

- preserve plain code and embed locked browser dependencies ([#1](https://github.com/satz-rs/satz-plugin-highlightjs/pull/1))

### Other changes

- upload Rust coverage to Codecov
