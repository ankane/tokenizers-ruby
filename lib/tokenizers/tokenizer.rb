module Tokenizers
  class Tokenizer
    extend FromPretrained

    def to_s(pretty: false)
      _to_s(pretty)
    end

    def save(path, pretty: false)
      _save(path, pretty)
    end

    def encode(input, add_special_tokens: true, encode_special_tokens: false, padding: nil, truncation: nil)
      _encode(input, add_special_tokens, encode_special_tokens, padding, truncation)
    end

    def tokenize(input, add_special_tokens: true, encode_special_tokens: false, padding: nil, truncation: nil)
      _tokenize(input, add_special_tokens, encode_special_tokens, padding, truncation)
    end

    def encode_batch(input, add_special_tokens: true, encode_special_tokens: false, padding: nil, truncation: nil)
      _encode_batch(input, add_special_tokens, encode_special_tokens, padding, truncation)
    end

    def decode(ids, skip_special_tokens: true)
      _decode(ids, skip_special_tokens)
    end

    def decode_batch(sequences, skip_special_tokens: true)
      _decode_batch(sequences, skip_special_tokens)
    end

    def enable_padding(**options)
      _enable_padding(options)
    end

    def enable_truncation(max_length, **options)
      _enable_truncation(max_length, options)
    end

    def vocab(with_added_tokens: true)
      _vocab(with_added_tokens)
    end

    def vocab_size(with_added_tokens: true)
      _vocab_size(with_added_tokens)
    end
  end
end
