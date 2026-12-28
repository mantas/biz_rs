# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): periods come from the native schedule; no Linear merge.

module Biz
  module Periods
  end
end

require 'biz/periods/abstract'

require 'biz/periods/after'
require 'biz/periods/before'
require 'biz/periods/proxy'
