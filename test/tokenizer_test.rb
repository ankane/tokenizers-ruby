require_relative "test_helper"

class TokenizerTest < Minitest::Test
  def test_from_pretrained_bert
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile

    # encode
    encoded = tokenizer.encode("I can feel the magic, can you?")
    expected_ids = [101, 146, 1169, 1631, 1103, 3974, 117, 1169, 1128, 136, 102]
    assert_equal expected_ids, encoded.ids

    # decode
    assert_equal "I can feel the magic, can you?", tokenizer.decode(encoded.ids)
  end

  def test_from_pretrained_gpt2
    tokenizer = Tokenizers.from_pretrained("gpt2").compile

    # encode
    encoded = tokenizer.encode("Mythological creatures like the mighty gryphon inspire awe!")
    expected_ids = [41444, 2770, 8109, 588, 262, 18680, 308, 563, 746, 261, 18330, 25030, 0]
    assert_equal expected_ids, encoded.ids

    # decode
    assert_equal "Mythological creatures like the mighty gryphon inspire awe!", tokenizer.decode(encoded.ids)
  end

  def test_from_pretrained_namespace
    assert_kind_of Tokenizers::Tokenizer, Tokenizers.from_pretrained("google-bert/bert-base-cased")
  end

  def test_from_pretrained_bad_identifier
    error = assert_raises(Tokenizers::Error) do
      Tokenizers.from_pretrained("bad")
    end
    assert_equal "Model \"bad\" on the Hub doesn't have a tokenizer", error.message
  end

  def test_encode_add_special_tokens
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile

    # encode
    encoded = tokenizer.encode("I can feel the magic, can you?", add_special_tokens: false)
    expected_ids = [146, 1169, 1631, 1103, 3974, 117, 1169, 1128, 136]
    assert_equal expected_ids, encoded.ids

    # decode
    assert_equal "I can feel the magic, can you?", tokenizer.decode(encoded.ids)
  end

  def test_tokenizer_pair
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile
    question = "Am I allowed to pass two text arguments?"
    answer = "Yes I am!"
    tokens = tokenizer.tokenize([question, answer])
    expected_tokens = ["[CLS]", "Am", "I", "allowed", "to", "pass", "two", "text", "arguments", "?", "[SEP]", "Yes", "I", "am", "!", "[SEP]"]
    assert_equal expected_tokens, tokens
  end

  def test_encode_batch
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile
    encoded = tokenizer.encode_batch(["I can feel the magic, can you?"])
    assert_equal 1, encoded.size
    expected_ids = [101, 146, 1169, 1631, 1103, 3974, 117, 1169, 1128, 136, 102]
    assert_equal expected_ids, encoded[0].ids
    assert_equal ["I can feel the magic, can you?"], encoded.map { |v| tokenizer.decode(v.ids) }
  end

  def test_decode_with_special_tokens
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile
    token_ids = [101, 146, 1169, 1631, 1103, 3974, 117, 1169, 1128, 136, 102]
    assert_equal "[CLS] I can feel the magic, can you? [SEP]", tokenizer.decode(token_ids, skip_special_tokens: false)
  end

  def test_decode_batch
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile

    string_1 = "I can feel the magic, can you?"
    token_ids_1 = [101, 146, 1169, 1631, 1103, 3974, 117, 1169, 1128, 136, 102]

    string_2 = "Am I allowed to pass two text arguments?"
    token_ids_2 = [101, 7277, 146, 2148, 1106, 2789, 1160, 3087, 9989, 136, 102]

    assert_equal [string_1, string_2], [token_ids_1, token_ids_2].map { |v| tokenizer.decode(v) }
    assert_equal ["[CLS] #{string_1} [SEP]", "[CLS] #{string_2} [SEP]"], [token_ids_1, token_ids_2].map { |v| tokenizer.decode(v, skip_special_tokens: false) }
  end

  def test_id_token_conversion
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile
    assert_equal 1169, tokenizer.token_to_id("can")
    assert_equal "magic", tokenizer.id_to_token(3974)
  end

  def test_vocab_size
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile
    assert_equal 28996, tokenizer.vocab_size(with_added_tokens: false)
  end

  def test_vocab
    skip "vocab method performs many allocations" if stress?

    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile
    vocab_without_added_tokens = tokenizer.vocab(with_added_tokens: false)
    assert_equal 28996, vocab_without_added_tokens.size
    assert_equal 15011, vocab_without_added_tokens["upstream"]
    assert_nil vocab_without_added_tokens["mellifluous"]
  end

  def test_serialization
    skip "vocab method performs many allocations" if stress?

    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile
    assert_nil tokenizer.vocab["mellifluous"]

    as_pretty_str = tokenizer.to_s(pretty: true)
    assert_equal 29163, as_pretty_str.count("\n")

    Dir.mktmpdir do |dir|
      pretty_path = "#{dir}/pretty-tokenizer.json"
      tokenizer.save(pretty_path, pretty: true)

      # Compare file content
      pretty_from_file = File.read(pretty_path)
      assert_equal as_pretty_str, pretty_from_file
    end
  end

  def test_added_tokens_decoder
    tokenizer = Tokenizers.from_pretrained("bert-base-cased").compile
    assert_equal 5, tokenizer.added_tokens_decoder.size
    assert_equal "[UNK]", tokenizer.added_tokens_decoder[100].content
  end

  def test_padding
    padding = Tokenizers::Padding.new(direction: "left", pad_id: 151643)
    assert_equal "left", padding.direction
    assert_equal 151643, padding.pad_id
  end

  def test_truncation
    truncation = Tokenizers::Truncation.new(512, strategy: "longest_first")
    assert_equal 512, truncation.max_length
    assert_equal "longest_first", truncation.strategy
  end

  def test_decode_stream
    compiled = Tokenizers.from_pretrained("bert-base-cased").compile
    ids = compiled.encode("I can feel the magic, can you?").ids
    stream = compiled.decode_stream(skip_special_tokens: true)
    expected_tokens = [nil, "I", " can", " feel", " the", " magic", ",", " can", " you", "?", nil]
    assert_equal expected_tokens, ids.map { |id| stream.step(id) }
  end

  def test_max_threads
    assert_kind_of Integer, Tokenizers.max_threads
  end
end
