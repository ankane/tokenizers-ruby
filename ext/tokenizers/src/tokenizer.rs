use std::path::PathBuf;

use magnus::Ruby;
use serde_json::Value;

use tk::{Result, canonicalize_str};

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
        let s = rb.detach(|| std::fs::read_to_string(path)).map_err(err)?;
        Ok(Tokenizer {
            spec: canonicalize_str(&s).map_err(err)?,
        })
    }

    pub fn to_str(rb: &Ruby, self_: &Self, pretty: bool) -> RbResult<String> {
        rb.detach(|| self_.to_json_string(pretty)).map_err(err)
    }

    pub fn save(&self, path: PathBuf, pretty: bool) -> RbResult<()> {
        let json = self.to_json_string(pretty).map_err(err)?;
        std::fs::write(&path, json)
            .map_err(|e| {
                std::io::Error::new(e.kind(), format!("cannot write {}: {e}", path.display()))
            })
            .map_err(err)?;
        Ok(())
    }

    pub fn compile(&self) -> RbResult<CompiledTokenizer> {
        Ok(CompiledTokenizer {
            pipeline: tk::from_json(&self.spec).unwrap(),
        })
    }
}

impl Tokenizer {
    pub(crate) fn to_json_string(&self, pretty: bool) -> Result<String> {
        let json = &self.spec;
        if !pretty {
            return Ok(json.clone());
        }
        let value: Value = serde_json::from_str(json).expect("the spec writes valid JSON");
        Ok(serde_json::to_string_pretty(&value).expect("a serde_json::Value always serializes"))
    }
}
