# Changelog

## [0.2.0](https://github.com/mjkoo/epoxy-rs/compare/v0.1.2...v0.2.0) (2026-12-30)


### ⚠ BREAKING CHANGES

* `epoxy::FnPtr` is no longer public.
* Rust 1.85 or newer is required.

### Features

* require Rust 1.85 and move to edition 2024 ([#18](https://github.com/mjkoo/epoxy-rs/issues/18)) ([a695211](https://github.com/mjkoo/epoxy-rs/commit/a695211d8c9bbc45366832bc779bf69450b60ee1))


### Bug Fixes

* **build:** enable unstable_generator_utils on the build-dependency ([#17](https://github.com/mjkoo/epoxy-rs/issues/17)) ([50ac1ed](https://github.com/mjkoo/epoxy-rs/commit/50ac1ed09b05a553fea4fbc5aea257fa603b579d))
* make loading the function table thread-safe ([#25](https://github.com/mjkoo/epoxy-rs/issues/25)) ([b7365bb](https://github.com/mjkoo/epoxy-rs/commit/b7365bb76a4439ec3bab00bfc8ed208b9d4acacf))


### Code Refactoring

* make FnPtr private ([#24](https://github.com/mjkoo/epoxy-rs/issues/24)) ([e528b8a](https://github.com/mjkoo/epoxy-rs/commit/e528b8a8bdd8a8243e0ead06793c796a61813cdf))

## [0.1.2](https://github.com/mjkoo/epoxy-rs/compare/v0.1.1...v0.1.2) (2026-12-27)


### Features

* add epoxy::load() to load libepoxy without a loader function ([#15](https://github.com/mjkoo/epoxy-rs/issues/15)) ([ea53488](https://github.com/mjkoo/epoxy-rs/commit/ea53488988e12da8a9844019fb40084fa7808300))

## [0.1.1](https://github.com/mjkoo/epoxy-rs/compare/v0.1.0...v0.1.1) (2026-12-27)


### Bug Fixes

* **deps:** bump gl_generator to 0.14 to drop yanked xml-rs ([#12](https://github.com/mjkoo/epoxy-rs/issues/12)) ([478753d](https://github.com/mjkoo/epoxy-rs/commit/478753dd533bc4e3314d28b51a0aea2eb0c0d7ad))
