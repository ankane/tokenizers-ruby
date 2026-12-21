use std::cell::RefCell;
use std::slice;

use magnus::try_convert::TryConvertOwned;
use magnus::{TryConvert, Value};
use tk::pipeline;

use crate::RbResult;
use crate::error::err;
use crate::type_hints::TokenIds;

#[magnus::wrap(class = "Tokenizers::Decoders::DecodeStream")]
pub struct DecodeStream(RefCell<pipeline::DecodeStream>);

impl DecodeStream {
    pub(crate) fn from_parts(
        tokenizer: pipeline::Tokenizer,
        ids: Option<TokenIds>,
        skip_special_tokens: bool,
    ) -> Self {
        let prompt: Vec<u32> = match ids {
            Some(ids) => ids.as_slice().to_vec(),
            None => Vec::new(),
        };
        let options =
            pipeline::DecodeOptions::default().with_skip_special_tokens(skip_special_tokens);
        Self(RefCell::new(tokenizer.decode_stream(prompt, options)))
    }
}

pub enum StepIds {
    One(u32),
    Many(Vec<u32>),
}

impl StepIds {
    fn as_slice(&self) -> &[u32] {
        match self {
            Self::One(id) => slice::from_ref(id),
            Self::Many(ids) => ids,
        }
    }
}

impl TryConvert for StepIds {
    fn try_convert(ob: Value) -> RbResult<Self> {
        if let Ok(v) = Vec::<u32>::try_convert(ob) {
            Ok(Self::Many(v))
        } else {
            Ok(Self::One(u32::try_convert(ob)?))
        }
    }
}

unsafe impl TryConvertOwned for StepIds {}

impl DecodeStream {
    pub fn step(&self, id: StepIds) -> RbResult<Option<String>> {
        self.0.borrow_mut().step(id.as_slice()).map_err(err)
    }
}
