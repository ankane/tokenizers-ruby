module Tokenizers
  class Padding
    def self.new(
      direction: "right",
      pad_id: 0,
      pad_type_id: 0,
      pad_token: "[PAD]",
      length: nil,
      pad_to_multiple_of: nil
    )
      _new(direction, pad_id, pad_type_id, pad_token, length, pad_to_multiple_of)
    end
  end
end
