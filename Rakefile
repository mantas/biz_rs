# frozen_string_literal: true

require 'bundler/gem_tasks'
require 'rb_sys/extensiontask'
require 'rspec/core/rake_task'

GEMSPEC = Gem::Specification.load('biz_rs.gemspec')

RbSys::ExtensionTask.new('biz_rs', GEMSPEC) do |ext|
  ext.lib_dir = 'lib/biz_rs'
end

# rake-compiler only watches ext/biz_rs; the crate the extension is built
# on lives in crates/biz, so its sources have to trigger a rebuild as well.
crate_sources = FileList['crates/biz/src/**/*.rs', 'crates/biz/Cargo.toml', 'Cargo.lock']
Rake::Task.tasks.each do |task|
  task.enhance(crate_sources) if task.is_a?(Rake::FileTask) && task.name.match?(/biz_rs\.(bundle|so|dll)\z/)
end

RSpec::Core::RakeTask.new(:spec)

task default: %i[compile spec]
