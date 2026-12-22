use std::collections::HashMap;

use magnus::{RArray, RHash, Ruby};
use tk::PaddingParams;
use tk::TruncationParams;
use tk::pipeline;
use tk::pipeline::DecodeOptions;
use tk::pipeline::EncodeOptions;
use tk::pipeline::Input;
use tk::pipeline::Inputs;

use crate::RbResult;
use crate::added_token::AddedToken;
use crate::components::decoders::Decoder;
use crate::components::normalizers::Normalizer;
use crate::decode_stream::DecodeStream;
use crate::encoding::Encoding;
use crate::error::err;
use crate::input::RbInput;
use crate::options::OverrideSentinel;
use crate::ruby::GvlExt;
use crate::type_hints::TokenIds;

#[magnus::wrap(class = "Tokenizers::CompiledTokenizer")]
pub struct CompiledTokenizer {
    pipeline: pipeline::Tokenizer,
}

impl CompiledTokenizer {
    pub(crate) fn new(pipeline: pipeline::Tokenizer) -> RbResult<Self> {
        Ok(Self { pipeline })
    }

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
    padding: OverrideSentinel<PaddingParams>,
    truncation: OverrideSentinel<TruncationParams>,
) -> EncodeOptions {
    let mut options = EncodeOptions::default();
    options.add_special_tokens = add_special_tokens;
    options.encode_special_tokens = encode_special_tokens;
    options.padding = padding.into();
    options.truncation = truncation.into();
    options
}

impl CompiledTokenizer {
    pub fn encode(
        rb: &Ruby,
        self_: &Self,
        input: RbInput,
        add_special_tokens: bool,
        encode_special_tokens: bool,
        padding: OverrideSentinel<PaddingParams>,
        truncation: OverrideSentinel<TruncationParams>,
    ) -> RbResult<Encoding> {
        let options = encode_options(
            add_special_tokens,
            encode_special_tokens,
            padding,
            truncation,
        );
        let encoding = rb
            .detach(|| self_.encode_one(input, &options))
            .map_err(err)?;
        Ok(Encoding::from(encoding))
    }

    pub fn tokenize(
        rb: &Ruby,
        self_: &Self,
        input: RbInput,
        add_special_tokens: bool,
        encode_special_tokens: bool,
        padding: OverrideSentinel<PaddingParams>,
        truncation: OverrideSentinel<TruncationParams>,
    ) -> RbResult<Vec<String>> {
        let options = encode_options(
            add_special_tokens,
            encode_special_tokens,
            padding,
            truncation,
        );
        rb.detach(|| -> tk::Result<Vec<String>> {
            let encoding = self_.encode_one(input, &options)?;
            Ok(self_
                .pipeline
                .decode_tokens(encoding.ids(), &DecodeOptions::keep_specials()))
        })
        .map_err(err)
    }

    pub fn encode_batch(
        rb: &Ruby,
        self_: &Self,
        inputs: Vec<RbInput>,
        add_special_tokens: bool,
        encode_special_tokens: bool,
        padding: OverrideSentinel<PaddingParams>,
        truncation: OverrideSentinel<TruncationParams>,
    ) -> RbResult<RArray> {
        let options = encode_options(
            add_special_tokens,
            encode_special_tokens,
            padding,
            truncation,
        );
        let inputs = Inputs::Batch(inputs.into_iter().map(Input::from).collect());
        let encodings = rb
            .detach(|| self_.pipeline.encode(inputs, &options).wait())
            .map_err(err)?;
        Ok(rb.ary_from_iter(encodings.into_iter().map(Encoding::from)))
    }

    pub fn decode(
        rb: &Ruby,
        self_: &Self,
        ids: TokenIds,
        skip_special_tokens: bool,
    ) -> RbResult<String> {
        let ids = ids.as_slice();
        let options = DecodeOptions::default().with_skip_special_tokens(skip_special_tokens);
        rb.detach(|| self_.pipeline.decode(ids, &options))
            .map_err(err)
    }

    pub fn decode_tokens(
        rb: &Ruby,
        self_: &Self,
        ids: TokenIds,
        skip_special_tokens: bool,
    ) -> RbResult<Vec<String>> {
        let ids = ids.as_slice();
        let options = DecodeOptions::default().with_skip_special_tokens(skip_special_tokens);
        Ok(rb.detach(|| self_.pipeline.decode_tokens(ids, &options)))
    }

    pub fn decode_stream(&self, ids: Option<TokenIds>, skip_special_tokens: bool) -> DecodeStream {
        DecodeStream::from_parts(self.pipeline.clone(), ids, skip_special_tokens)
    }

    pub fn added_tokens(rb: &Ruby, self_: &Self) -> RbResult<RHash> {
        let decoder = self_
            .pipeline
            .get_added_vocabulary()
            .get_added_tokens_decoder();
        Ok(rb.hash_from_iter(decoder.map(|(id, token)| (id, AddedToken::from(token)))))
    }

    pub fn get_vocab(rb: &Ruby, self_: &Self, with_added_tokens: bool) -> HashMap<String, u32> {
        rb.detach(|| self_.pipeline.get_vocab(with_added_tokens).collect())
    }

    pub fn get_vocab_size(rb: &Ruby, self_: &Self, with_added_tokens: bool) -> usize {
        rb.detach(|| self_.pipeline.get_vocab_size(with_added_tokens))
    }

    pub fn token_to_id(&self, token: String) -> Option<u32> {
        self.pipeline.token_to_id(&token)
    }

    pub fn id_to_token(&self, id: u32) -> Option<String> {
        self.pipeline.id_to_token(id)
    }
}

impl CompiledTokenizer {
    pub fn get_decoder(&self) -> Option<Decoder> {
        self.pipeline
            .get_decoder()
            .map(|v| Decoder { decoder: v.clone() })
    }

    pub fn get_normalizers(rb: &Ruby, self_: &Self) -> RArray {
        rb.ary_from_iter(
            self_
                .pipeline
                .get_normalizers()
                .into_iter()
                .map(|v| Normalizer {
                    normalizer: v.clone(),
                }),
        )
    }
}
