# frozen_string_literal: true

require_relative 'lib/biz_rs/version'

Gem::Specification.new do |spec|
  spec.name    = 'biz_rs'
  spec.version = BizRs::VERSION
  spec.authors = ['Mantas Masalskis']
  spec.email   = ['mm@zammad.com']

  spec.summary     = 'Time calculations using business hours, backed by a Rust extension.'
  spec.description = <<~DESCRIPTION
    A drop-in implementation of the biz gem's API whose business-time
    calculations run in a native extension written in Rust.
  DESCRIPTION
  spec.homepage = 'https://github.com/mantas/biz_rs'
  spec.license  = 'Apache-2.0'

  spec.required_ruby_version = '>= 3.4'

  spec.files = Dir[
    'lib/**/*.rb',
    'ext/**/*.{rb,rs,toml}',
    'crates/biz/src/**/*.rs',
    'crates/biz/Cargo.toml',
    'Cargo.toml',
    'Cargo.lock',
    'docs/*.md',
    'CHANGELOG.md',
    'LICENSE',
    'NOTICE',
    'README.md'
  ]
  spec.require_paths = ['lib']
  spec.extensions    = ['ext/biz_rs/extconf.rb']

  spec.add_dependency 'rb_sys', '~> 0.9'
  spec.add_dependency 'tzinfo', '~> 2.0'

  spec.metadata['source_code_uri']       = spec.homepage
  spec.metadata['changelog_uri']         = "#{spec.homepage}/blob/HEAD/CHANGELOG.md"
  spec.metadata['bug_tracker_uri']       = "#{spec.homepage}/issues"
  spec.metadata['rubygems_mfa_required'] = 'true'
end
