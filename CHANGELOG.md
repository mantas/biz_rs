# Changelog

## 1.0.0.alpha (2026-12-30)

The first version, a pre-release: a port of [`biz`](https://github.com/zendesk/biz) 2.0.0
with its calculations in a Rust extension.

- The `Biz` API of the gem, with business-time calculations, periods,
  predicates and business days delegated to the `biz` Rust crate.
- A shift replaces the weekly hours of its date in the schedule's time
  zone rather than in UTC. `Biz::TimeSegment` carries the schedule's time
  zone to that end.
- `Biz::Dates` replaces the `clavius` dependency.
- Time-zone data comes from the system `zoneinfo` database through `jiff`.
- Precompiled gems for Linux (x86_64 and aarch64, glibc and musl) and macOS
  (x86_64 and arm64), for Ruby 3.4 and 4.0.

[docs/differences.md](docs/differences.md) lists every difference from the
gem.
