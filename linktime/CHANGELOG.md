# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.19.2] - 2026-12-16

- Bumped `ctor`, `dtor` and `link-section` dependencies.

## [0.19.1] - 2026-11-13

- Bumped `ctor`, `dtor` and `link-section` dependencies.
- Added UEFI support (`*-unknown-uefi`), via `run_constructors`/`run_destructors`.
- The crate is now `#![no_std]` when the `std` feature is disabled.

## [0.19.0] - 2026-08-09

- Bumped `ctor`, `dtor`, `link-section` and `linktime-proc-macro` dependencies.

## [0.18.0] - 2026-07-06

- Bumped `ctor`, `dtor` and `link-section` dependencies.

## [0.17.0] - 2026-05-28

- Bumped `ctor`, `dtor` and `link-section` dependencies.

## [0.15.0] - 2026-05-08

- Bumped `ctor`, `dtor` and `link-section` dependencies.

## [0.14.1] - 2026-05-03

- Stabilized the `dtor` crate at 1.0.0 (optional dependency updated accordingly).

## [0.14.0] - 2026-05-03

- Stabilized the `ctor` crate.

## [0.13.1] - 2026-05-02

### Changed

- User-facing docs prefer **macOS** over legacy “OSX”.
