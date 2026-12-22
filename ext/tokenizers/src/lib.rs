mod added_token;
mod compiled;
mod components;
mod decode_stream;
mod encoding;
mod error;
mod input;
mod options;
mod parallelism;
mod repr;
mod ruby;
mod tokenizer;
mod type_hints;

use magnus::{Error, Ruby, function, method, prelude::*};

use crate::added_token::AddedToken;
use crate::compiled::CompiledTokenizer;
use crate::decode_stream::DecodeStream;
use crate::encoding::Encoding;
use crate::options::{Padding, Truncation};
use crate::parallelism::{get_max_threads, set_max_threads};
use crate::tokenizer::Tokenizer;

type RbResult<T> = Result<T, Error>;

#[magnus::init(name = "tokenizers")]
fn init(ruby: &Ruby) -> RbResult<()> {
    let module = ruby.define_module("Tokenizers")?;
    module.define_singleton_method("max_threads", function!(get_max_threads, 0))?;
    module.define_singleton_method("max_threads=", function!(set_max_threads, 1))?;

    let class = module.define_class("AddedToken", ruby.class_object())?;
    class.define_singleton_method("_new", function!(AddedToken::new, 7))?;
    class.define_method("content", method!(AddedToken::content, 0))?;
    class.define_method("single_word", method!(AddedToken::single_word, 0))?;
    class.define_method("lstrip", method!(AddedToken::lstrip, 0))?;
    class.define_method("rstrip", method!(AddedToken::rstrip, 0))?;
    class.define_method("normalized", method!(AddedToken::normalized, 0))?;
    class.define_method("special", method!(AddedToken::special, 0))?;
    class.define_method("control", method!(AddedToken::control, 0))?;
    class.define_method("inspect", method!(AddedToken::inspect, 0))?;

    let class = module.define_class("Encoding", ruby.class_object())?;
    class.define_method("ids", method!(Encoding::ids, 0))?;
    class.define_method("type_ids", method!(Encoding::type_ids, 0))?;
    class.define_method("attention_mask", method!(Encoding::attention_mask, 0))?;
    class.define_method("inspect", method!(Encoding::inspect, 0))?;

    let class = module.define_class("CompiledTokenizer", ruby.class_object())?;
    class.define_method("_encode", method!(CompiledTokenizer::encode, 5))?;
    class.define_method("_tokenize", method!(CompiledTokenizer::tokenize, 5))?;
    class.define_method("_encode_batch", method!(CompiledTokenizer::encode_batch, 5))?;
    class.define_method("_decode", method!(CompiledTokenizer::decode, 2))?;
    class.define_method(
        "_decode_tokens",
        method!(CompiledTokenizer::decode_tokens, 2),
    )?;
    class.define_method(
        "_decode_stream",
        method!(CompiledTokenizer::decode_stream, 2),
    )?;
    class.define_method("added_tokens", method!(CompiledTokenizer::added_tokens, 0))?;
    class.define_method("_vocab", method!(CompiledTokenizer::get_vocab, 1))?;
    class.define_method("_vocab_size", method!(CompiledTokenizer::get_vocab_size, 1))?;
    class.define_method("token_to_id", method!(CompiledTokenizer::token_to_id, 1))?;
    class.define_method("id_to_token", method!(CompiledTokenizer::id_to_token, 1))?;

    class.define_method("decoder", method!(CompiledTokenizer::get_decoder, 0))?;
    class.define_method(
        "normalizers",
        method!(CompiledTokenizer::get_normalizers, 0),
    )?;

    let class = module.define_class("Padding", ruby.class_object())?;
    class.define_singleton_method("_new", function!(Padding::new, 6))?;
    class.define_method("direction", method!(Padding::direction, 0))?;
    class.define_method("pad_id", method!(Padding::pad_id, 0))?;
    class.define_method("pad_type_id", method!(Padding::pad_type_id, 0))?;
    class.define_method("pad_token", method!(Padding::pad_token, 0))?;
    class.define_method("length", method!(Padding::length, 0))?;
    class.define_method(
        "pad_to_multiple_of",
        method!(Padding::pad_to_multiple_of, 0),
    )?;
    class.define_method("inspect", method!(Padding::inspect, 0))?;

    let class = module.define_class("Truncation", ruby.class_object())?;
    class.define_singleton_method("_new", function!(Truncation::new, 3))?;
    class.define_method("max_length", method!(Truncation::max_length, 0))?;
    class.define_method("strategy", method!(Truncation::strategy, 0))?;
    class.define_method("direction", method!(Truncation::direction, 0))?;
    class.define_method("inspect", method!(Truncation::inspect, 0))?;

    let class = module.define_class("Tokenizer", ruby.class_object())?;
    class.define_singleton_method("from_file", function!(Tokenizer::from_file, 1))?;
    class.define_method("compile", method!(Tokenizer::compile, 0))?;
    class.define_method("_to_s", method!(Tokenizer::to_str, 1))?;
    class.define_method("_save", method!(Tokenizer::save, 2))?;

    let decoders = module.define_module("Decoders")?;
    let class = decoders.define_class("DecodeStream", ruby.class_object())?;
    class.define_method("step", method!(DecodeStream::step, 1))?;

    crate::components::decoders::init(&decoders)?;

    let normalizers = module.define_module("Normalizers")?;

    crate::components::normalizers::init(&normalizers)?;

    Ok(())
}
