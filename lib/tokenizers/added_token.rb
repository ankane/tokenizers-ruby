module Tokenizers
  class AddedToken
    def self.new(
      content,
      single_word: false,
      lstrip: false,
      rstrip: false,
      normalized: nil,
      special: false,
      control: false
    )
      _new(content, single_word, lstrip, rstrip, normalized, special, control)
    end
  end
end
