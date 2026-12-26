# Changelog
All notable changes to this project will be documented in this file.
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.3.0]
### Fixed
- One agent over budget and another under no longer cancel to 100% health.
- `pitch` overflowed (a panic in debug, the lowest note in release).
- `Report::json` was not valid JSON.
- Spending against a zero budget, small total budgets and NaN no longer read as healthy.
- Agent ids cannot break the Markdown table.

### Changed
- `health` counts each agent's own error.
- "Major" is reported only when the fleet is healthy.
- `utilization` is infinite for spending against a zero budget.

## [0.2.0] - 2026-06-08
### Added
- Production maturity: CI pipeline, doc comments, examples

## [0.1.0] - 2026-06-07
### Added
- Initial release
