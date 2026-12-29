# Development

This repository holds two things:

- **`crates/biz`**, a pure-Rust port of Zendesk's
  [`biz`](https://github.com/zendesk/biz) Ruby gem, built on `jiff`. It has
  no Ruby dependency and its own test suite (the gem's specs, ported). See
  [`crates/biz/README.md`](../crates/biz/README.md).
- **`biz_rs`**, a Ruby gem exposing the gem's public `Biz` API, with every
  calculation delegated to the Rust crate through a `magnus` extension in
  `ext/biz_rs`. The original gem's spec suite runs against it; the two
  examples that mocked TZInfo were rewritten to use real zone data, which
  their files say in a header.

## Building and testing

Requirements: Rust 1.85+, Ruby 3.4+, `bundle install`.

```sh
cargo test                  # the Rust crate; needs no Ruby
bundle exec rake compile    # build the extension into lib/biz_rs/
bundle exec rspec           # the gem's spec suite against the extension
bundle exec rake            # both of the above
gem build biz_rs.gemspec    # package; installs compile from source via rb_sys
```

`cargo test` and `cargo build` cover `crates/biz` only, the workspace's
default member; add `--workspace` to `cargo check` or `cargo clippy` to
include the extension, which needs a Ruby that `rb-sys` can find. The
extension itself links only through `rake compile`.

## Layout

```
Cargo.toml            Cargo workspace: crates/biz and ext/biz_rs
crates/biz/           the pure-Rust crate (library, tests, README)
ext/biz_rs/           the magnus extension (Cargo.toml, extconf.rb, src/lib.rs)
lib/biz.rb, lib/biz/  the gem's Ruby API, delegating to Biz::Native
lib/biz_rs/           version, extension loader, compiled extension
spec/                 the upstream spec suite plus spec/native_spec.rb
docs/                 this file and the list of differences from the gem
.github/workflows/    CI, and the release build of the precompiled gems
```

## What runs natively

The value objects of the gem (`Biz::TimeSegment`, `Biz::Duration`,
`Biz::Interval`, `Biz::Holiday`, `Biz::DayTime`, `Biz::WeekTime`, …), the
configuration and its validation, and the `Timeline` walkers are the gem's
own Ruby code. Everything that walks the calendar is native:

| Ruby API                                   | Native call                                          |
| ------------------------------------------ | ---------------------------------------------------- |
| `schedule.time(n, unit).after` / `.before` | `Native::Schedule#time_after` / `#time_before`       |
| `schedule.within(a, b)`                    | `Native::Schedule#within`                            |
| `in_hours?`, `on_break?`, `on_holiday?`    | the predicates of the same name                      |
| `schedule.periods.after` / `.before`       | `Native::Periods#next`, wrapped in a lazy enumerator |
| `schedule.dates` (business days)           | `date_after`, `days_before`, `dates_between`, …      |

`Biz::Configuration#native` (reachable as `schedule.native`) is the compiled
schedule. It is built once per `Biz::Schedule`, on first use, so a malformed
shift or break timestamp raises `Biz::Error::Configuration` when a
calculation first needs it, as in the gem; malformed hours still fail at
`Biz::Schedule.new`.

Files under `lib/biz` and `spec` that differ from the gem's say so in a
header comment.

## Releasing

The `Release` workflow (`.github/workflows/release.yml`) builds the source
gem and one precompiled gem per platform, each carrying a build of the
extension for every Ruby version in the workflow's `RUBY_VERSIONS`. The
precompiled gems are cross-compiled in the `rb-sys-dock` containers.

1. Set the version in `lib/biz_rs/version.rb` and in the two Cargo
   manifests (`crates/biz`, `ext/biz_rs`), and update `CHANGELOG.md`. A
   pre-release is `1.0.0.alpha` for the gem and `1.0.0-alpha` for Cargo.
2. Tag the commit `vX.Y.Z` and push the tag. The workflow checks the tag
   against the version, builds the gems and pushes them to RubyGems.org,
   precompiled ones first.

Starting the workflow by hand builds the gems and keeps them as artifacts
without publishing anything.

Bundler and `gem install` skip pre-release versions unless asked: `gem
'biz_rs', '1.0.0.alpha'` in a `Gemfile`, or `gem install biz_rs --pre`.

One-time setup, since publishing uses
[trusted publishing](https://guides.rubygems.org/trusted-publishing/) and
no stored API key:

- On RubyGems.org, add a trusted publisher for the repository
  `mantas/biz_rs`, the workflow `release.yml` and the environment
  `rubygems`. Before the first release the gem does not exist yet, so it is
  a pending trusted publisher on the account's page.
- In the repository settings, create the environment `rubygems`.
- For the first release only, set the repository variable
  `RUBYGEMS_OWNER_ID` to the account ID shown on the pending trusted
  publishers page.

When a new Ruby version comes out, update `rb_sys` to a version that can
cross-compile for it, add it to `RUBY_VERSIONS` and to the matrix in
`ci.yml`, and release. Until then that Ruby installs the source gem.

To try a precompiled build locally (needs Docker):

```sh
bundle exec rb-sys-dock --platform x86_64-linux --ruby-versions 3.4 --build
```

The gem lands in `pkg/`.

## Benchmark

`benchmark/compare.rb` times the same workloads on the original gem and on
this one:

```sh
IMPL=ruby ruby benchmark/compare.rb                 # the installed biz gem
IMPL=native bundle exec ruby benchmark/compare.rb   # biz_rs; needs rake compile
```

The first runs outside the bundle, because `biz` is not in the `Gemfile`.
Set `BIZ_ORACLE_LIB` to the `lib` directory of a zendesk/biz checkout to
time that instead of the installed gem. `cargo run --release --example
bench -p biz` runs the workloads on the pure crate.

## Checks beyond the spec suite

- `script/differential` generates random schedules and queries, runs them
  through the original gem and through biz_rs in separate processes and
  diffs every result (`--cases`, `--seed`, `--dump`, `--all-zones`). The
  oracle is the installed `biz` gem or the `lib` directory of the checkout
  named by `BIZ_ORACLE_LIB`, and the script prints which version it ran.
  biz 2.0.0 is on the `master` branch of zendesk/biz but not on RubyGems,
  where the latest is 1.8.2; diff against a checkout to cover 2.0.0. The
  script also verifies that biz_rs gives the same results under different
  process time zones. Against a gem that matches shifts to weekly hours by
  UTC date (any without zendesk/biz#156) the business-time queries of
  schedules with shifts outside UTC are left out of the comparison, and the
  script says how many; a checkout with the fix merged compares everything.
- `crates/biz/tests/properties.rs` checks invariants on generated inputs
  with `proptest`: periods are bounded and ordered and never overlap around
  shifts, `within` is additive and never exceeds the elapsed time, zero
  business time brackets the origin, `time(n).after` round-trips through
  `within`, business days are active, and segment algebra partitions
  correctly.
