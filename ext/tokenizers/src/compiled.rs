use std::path::PathBuf;

use magnus::Value;
use tk::pipeline;
use tk::pipeline::DecodeOptions;

use crate::RbResult;
use crate::encoding::Encoding;
use crate::input::RbInput;
use crate::type_hints::TokenIds;

#[magnus::wrap(class = "Tokenizers::Tokenizer")]
pub struct CompiledTokenizer {
    pipeline: pipeline::Tokenizer,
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
        _pair: Option<Value>,
        _is_pretokenized: bool,
        _add_special_tokens: bool,
    ) -> RbResult<Encoding> {
        let options = pipeline::EncodeOptions::default();
        let mut encodings = self.pipeline.encode(input, &options).wait().unwrap();
        let encoding = encodings
            .pop()
            .expect("a single input encodes to one encoding");
        Ok(Encoding::from(encoding))
    }

    pub fn decode(&self, ids: TokenIds, skip_special_tokens: bool) -> RbResult<String> {
        let ids = ids.as_slice();
        let options = DecodeOptions::default().with_skip_special_tokens(skip_special_tokens);
        Ok(self.pipeline.decode(ids, &options).unwrap())
    }
}
