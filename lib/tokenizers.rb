# ext
begin
  require "tokenizers/#{RUBY_VERSION.to_f}/tokenizers"
rescue LoadError
  require "tokenizers/tokenizers"
end

# other
require_relative "tokenizers/added_token"
require_relative "tokenizers/compiled_tokenizer"
require_relative "tokenizers/from_pretrained"
require_relative "tokenizers/padding"
require_relative "tokenizers/tokenizer"
require_relative "tokenizers/truncation"
require_relative "tokenizers/version"

module Tokenizers
  class Error < StandardError; end

  NO_DEFAULT = Object.new

  def self.from_pretrained(...)
    Tokenizer.from_pretrained(...)
  end

  def self.from_file(...)
    Tokenizer.from_file(...)
  end
end
