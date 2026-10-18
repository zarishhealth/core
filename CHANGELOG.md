# Changelog

All notable changes to this repository are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The Cargo workspace skeleton: `crates/` for the FHIR engine, storage, sync, auth
  and the server, plus `migrations/`, the pinned toolchain and the organization
  licence files.
- `scripts/check.sh`, which runs every local check for this repository.

### Changed

- Validation moved from GitHub Actions workflows to `scripts/check.sh`: no
  workflow is committed, so a check runs on the machine that made the change.
