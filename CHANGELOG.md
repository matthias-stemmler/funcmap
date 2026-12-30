<!-- next-header -->

## [Unreleased] - (release date)

## [0.2.0] - 2026-12-30

### Fixed

- [BREAKING] Implementations of `FuncMap` and `TryFuncMap` for `HashMap<K, V, S>` and `HashSet<T, S>` now preserve the
  hasher `S` in their `Output` instead of replacing it with the default `RandomState`\
  *Note:* These implementations now require `S: BuildHasher + Clone`

## [0.1.9] - 2026-07-30

### Changed

- Updated `syn` dependency to `3.x`

## [0.1.8] - 2026-04-17

### Changed

- Increased MSRV to `1.85`

## [0.1.7] - 2026-03-13

### Fixed

- Fixed derive macro generating incorrect code for single-element tuple types like `(T,)`

## [0.1.6] - 2025-10-27

### Changed

- Increased MSRV to `1.82`

## [0.1.5] - 2024-11-05

### Changed

- Increased MSRV to `1.65`

## [0.1.4] - 2023-06-25

### Changed

- Updated `indexmap` dependency to `2.x`
- Increased MSRV to `1.64`

## [0.1.3] - 2023-03-21

### Changed

- Updated `syn` dependency to `2.x`
- [BREAKING] Derive macro no longer accepts edition 2018 keywords even in edition 2015 code\
  *Note:* This is considered a non-major breaking change

## [0.1.2] - 2022-08-13

### Fixed

- Documentation: typo in README

## [0.1.1] - 2022-04-24

### Added

- Documentation: section about recursive types
- Documentation: note about semver hazard

## [0.1.0] - 2022-04-08

### Added

Initial version

<!-- next-url -->
[Unreleased]: https://github.com/matthias-stemmler/funcmap/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.9...v0.2.0
[0.1.9]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/matthias-stemmler/funcmap/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/matthias-stemmler/funcmap/tree/v0.1.0
