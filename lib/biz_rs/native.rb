# frozen_string_literal: true

begin
  RUBY_VERSION =~ /(\d+\.\d+)/
  require "biz_rs/#{Regexp.last_match(1)}/biz_rs"
rescue LoadError
  require 'biz_rs/biz_rs'
end
