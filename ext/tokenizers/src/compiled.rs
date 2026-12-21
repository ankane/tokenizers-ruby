use std::collections::HashMap;
use std::path::PathBuf;

use magnus::{RArray, Ruby, Value};
use tk::pipeline;
use tk::pipeline::DecodeOptions;
use tk::pipeline::EncodeOptions;
use tk::pipeline::Input;
use tk::pipeline::Inputs;

use crate::RbResult;
use crate::encoding::Encoding;
use crate::error::err;
use crate::input::RbInput;
use crate::type_hints::TokenIds;

#[magnus::wrap(class = "Tokenizers::CompiledTokenizer")]
pub struct CompiledTokenizer {
    pipeline: pipeline::Tokenizer,
}

impl CompiledTokenizer {
    fn encode_one(
        &self,
        input: RbInput,
        options: &EncodeOptions,
    ) -> tk::Result<pipeline::Encoding> {
        let mut encodings = self.pipeline.encode(input, options).wait()?;
        Ok(encodings
            .pop()
            .expect("a single input encodes to one encoding"))
    }
}

fn encode_options(
    add_special_tokens: bool,
    encode_special_tokens: bool,
    _padding: Value,
    _truncation: Value,
) -> EncodeOptions {
    let mut options = EncodeOptions::default();
    options.add_special_tokens = add_special_tokens;
    options.encode_special_tokens = encode_special_tokens;
    // options.padding = padding.into();
    // options.truncation = truncation.into();
    options
}

impl CompiledTokenizer {
    pub fn from_file(path: PathBuf) -> RbResult<Self> {
        Ok(Self {
            pipeline: tk::from_file(path).unwrap(),
        })
    }

    pub fn encode(
        &self,
        input: RbInput,
        add_special_tokens: bool,
        encode_special_tokens: bool,
        padding: Value,
        truncation: Value,
    ) -> RbResult<Encoding> {
        let options = encode_options(
            add_special_tokens,
            encode_special_tokens,
            padding,
            truncation,
        );
        let encoding = self.encode_one(input, &options).map_err(err)?;
        Ok(Encoding::from(encoding))
    }

    pub fn tokenize(
        &self,
        input: RbInput,
        add_special_tokens: bool,
        encode_special_tokens: bool,
        padding: Value,
        truncation: Value,
    ) -> RbResult<Vec<String>> {
        let options = encode_options(
            add_special_tokens,
            encode_special_tokens,
            padding,
            truncation,
        );
        let encoding = self.encode_one(input, &options).map_err(err)?;
        Ok(self
            .pipeline
            .decode_tokens(encoding.ids(), &DecodeOptions::keep_specials()))
    }

    pub fn encode_batch(
        &self,
        inputs: Vec<RbInput>,
        add_special_tokens: bool,
        encode_special_tokens: bool,
        padding: Value,
        truncation: Value,
    ) -> RbResult<RArray> {
        let options = encode_options(
            add_special_tokens,
            encode_special_tokens,
            padding,
            truncation,
        );
        let inputs = Inputs::Batch(inputs.into_iter().map(Input::from).collect());
        let encodings = self.pipeline.encode(inputs, &options).wait().map_err(err)?;
        Ok(Ruby::get()
            .unwrap()
            .ary_from_iter(encodings.into_iter().map(Encoding::from)))
    }

    pub fn decode(&self, ids: TokenIds, skip_special_tokens: bool) -> RbResult<String> {
        let ids = ids.as_slice();
        let options = DecodeOptions::default().with_skip_special_tokens(skip_special_tokens);
        self.pipeline.decode(ids, &options).map_err(err)
    }

    pub fn decode_tokens(&self, ids: TokenIds, skip_special_tokens: bool) -> RbResult<Vec<String>> {
        let ids = ids.as_slice();
        let options = DecodeOptions::default().with_skip_special_tokens(skip_special_tokens);
        Ok(self.pipeline.decode_tokens(ids, &options))
    }

    pub fn get_vocab(&self, with_added_tokens: bool) -> HashMap<String, u32> {
        self.pipeline.get_vocab(with_added_tokens).collect()
    }

    pub fn get_vocab_size(&self, with_added_tokens: bool) -> usize {
        self.pipeline.get_vocab_size(with_added_tokens)
    }

    pub fn token_to_id(&self, token: String) -> Option<u32> {
        self.pipeline.token_to_id(&token)
    }

    pub fn id_to_token(&self, id: u32) -> Option<String> {
        self.pipeline.id_to_token(id)
    }
}
