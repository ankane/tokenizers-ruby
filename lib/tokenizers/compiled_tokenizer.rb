module Tokenizers
  class CompiledTokenizer
    def encode(
      input,
      add_special_tokens: true,
      encode_special_tokens: false,
      padding: NO_DEFAULT,
      truncation: NO_DEFAULT
    )
      _encode(input, add_special_tokens, encode_special_tokens, padding, truncation)
    end

    def tokenize(
      input,
      add_special_tokens: true,
      encode_special_tokens: false,
      padding: NO_DEFAULT,
      truncation: NO_DEFAULT
    )
      _tokenize(input, add_special_tokens, encode_special_tokens, padding, truncation)
    end

    def encode_batch(
      input,
      add_special_tokens: true,
      encode_special_tokens: false,
      padding: NO_DEFAULT,
      truncation: NO_DEFAULT
    )
      _encode_batch(input, add_special_tokens, encode_special_tokens, padding, truncation)
    end

    def decode(ids, skip_special_tokens: true)
      _decode(ids, skip_special_tokens)
    end

    def decode_tokens(ids, skip_special_tokens: true)
      _decode_tokens(ids, skip_special_tokens)
    end

    def decode_stream(ids = nil, skip_special_tokens: true)
      _decode_stream(ids, skip_special_tokens)
    end

    def vocab(with_added_tokens: true)
      _vocab(with_added_tokens)
    end

    def vocab_size(with_added_tokens: true)
      _vocab_size(with_added_tokens)
    end
  end
end
