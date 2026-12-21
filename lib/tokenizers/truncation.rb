module Tokenizers
  class Truncation
    def self.new(
      max_length,
      strategy: "longest_first",
      direction: "right"
    )
      _new(max_length, strategy, direction)
    end
  end
end
