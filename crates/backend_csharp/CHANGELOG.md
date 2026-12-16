# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- Fixed stack corruption when passing booleans by value on Apple ARM64. Regenerate C# bindings to pick up the fix. Regular functions and named callbacks keep their managed `Bool` signatures, and boolean fields retain their layout.

### Changed

- **Breaking change for bare Rust `extern "C" fn` delegates.** Update explicitly typed C# parameters and return values from `Bool` to `byte` for `ffi::Bool`, or to `bool` for primitive Rust `bool`. For `ffi::Bool`, only `1` means true. Use `0` for false.
