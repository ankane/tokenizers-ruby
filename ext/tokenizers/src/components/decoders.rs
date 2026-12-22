use tk::decoders::Decode;

use crate::RbResult;
use crate::error::err;

#[magnus::wrap(class = "Tokenizers::Decoders::Decoder")]
pub struct Decoder {
    pub(crate) decoder: tk::decoders::Decoder,
}

impl Decoder {
    pub fn decode(&self, tokens: Vec<String>) -> RbResult<String> {
        self.decoder.decode(tokens).map_err(err)
    }
}
