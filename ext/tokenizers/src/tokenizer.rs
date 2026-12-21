use std::path::PathBuf;

use crate::CompiledTokenizer;
use crate::RbResult;

#[magnus::wrap(class = "Tokenizers::Tokenizer")]
pub struct Tokenizer;

impl Tokenizer {
    pub fn from_file(path: PathBuf) -> RbResult<CompiledTokenizer> {
        Ok(CompiledTokenizer {
            pipeline: tk::from_file(path).unwrap(),
        })
    }
}
