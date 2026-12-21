use std::fs;
use std::path::PathBuf;

use magnus::Ruby;

use tk::canonicalize_str;

use crate::RbResult;
use crate::compiled::CompiledTokenizer;
use crate::error::err;
use crate::ruby::GvlExt;

#[magnus::wrap(class = "Tokenizers::Tokenizer")]
pub struct Tokenizer {
    spec: String,
}

impl Tokenizer {
    pub fn from_file(rb: &Ruby, path: PathBuf) -> RbResult<Tokenizer> {
        let s = rb.detach(|| fs::read_to_string(path)).map_err(err)?;
        Ok(Tokenizer {
            spec: canonicalize_str(&s).map_err(err)?,
        })
    }

    pub fn compile(&self) -> RbResult<CompiledTokenizer> {
        Ok(CompiledTokenizer {
            pipeline: tk::from_json(&self.spec).unwrap(),
        })
    }
}
