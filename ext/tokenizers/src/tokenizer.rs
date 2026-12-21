use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use magnus::Ruby;
use serde_json::Value;

use tk::pipeline;
use tk::vocab::AddedToken;
use tk::{
    PaddingParams, Result, TruncationParams, canonicalize_value, from_json, padding_from_json,
    padding_to_json, truncation_from_json, truncation_to_json,
};

use crate::added_tokens_spec::AddedTokensSpec;
use crate::compiled::CompiledTokenizer;
use crate::components::ComponentKind;
use crate::components::component_spec::ComponentSpec;
use crate::components::decoders::Decoder;
use crate::components::models::Model;
use crate::components::normalizers::Normalizer;
use crate::components::piece_normalizers::PieceNormalizer;
use crate::components::pre_tokenizers::PreTokenizer;
use crate::components::processors::PostProcessor;
use crate::error::err;
use crate::options::{Padding, Truncation};
use crate::{JsonObject, RbResult};

#[magnus::wrap(class = "Tokenizers::Tokenizer")]
pub struct Tokenizer {
    spec: Mutex<TokenizerSpec>,
}

impl Tokenizer {
    fn from_spec(spec: TokenizerSpec) -> Self {
        Self {
            spec: Mutex::new(spec),
        }
    }

    fn spec(&self) -> MutexGuard<'_, TokenizerSpec> {
        self.spec.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Tokenizer {
    pub fn from_file(path: PathBuf) -> RbResult<Self> {
        let text = std::fs::read_to_string(&path)
            .map_err(|e| {
                std::io::Error::new(e.kind(), format!("cannot read {}: {e}", path.display()))
            })
            .map_err(err)?;
        let spec = TokenizerSpec::from_json(&text).map_err(err)?;
        Ok(Self::from_spec(spec))
    }

    pub fn compile(rb: &Ruby, self_: &Self) -> RbResult<CompiledTokenizer> {
        let snapshot = self_.spec().deep_clone();
        CompiledTokenizer::new(rb, snapshot)
    }
}

pub(crate) struct TokenizerSpec {
    truncation: Option<TruncationParams>,
    padding: Option<PaddingParams>,
    role_to_token: Arc<Value>,
    added_tokens: Arc<AddedTokensSpec>,
    pub(crate) normalizer: Option<ComponentSpec>,
    pub(crate) piece_normalizer: Option<ComponentSpec>,
    pub(crate) pre_tokenizer: Option<ComponentSpec>,
    pub(crate) post_processor: Option<ComponentSpec>,
    pub(crate) decoder: Option<ComponentSpec>,
    pub(crate) model: Option<ComponentSpec>,
}

impl TokenizerSpec {
    pub(crate) fn from_json(text: &str) -> Result<Self> {
        let mut file = serde_json::from_str(text)?;
        canonicalize_value(&mut file)?;
        let Value::Object(mut file) = file else {
            unreachable!("canonicalize_value refuses anything but an object");
        };
        let mut take = |key| file.remove(key).unwrap_or(Value::Null);
        let component = |items_key, value| match value {
            Value::Object(json) => Some(ComponentSpec::from_json(items_key, json)),
            _ => None,
        };
        let added_tokens = match take("added_tokens") {
            Value::Null => AddedTokensSpec::new(Vec::new()),
            Value::Array(entries) => AddedTokensSpec::new(entries),
            _ => return Err("malformed tokenizer.json: `added_tokens` is not an array".into()),
        };
        Ok(Self {
            truncation: truncation_from_json(&take("truncation").to_string())?,
            padding: padding_from_json(&take("padding").to_string())?,
            role_to_token: Arc::new(take("role_to_token")),
            added_tokens: Arc::new(added_tokens),
            normalizer: component(Normalizer::ITEMS_KEY, take("normalizer")),
            piece_normalizer: component(PieceNormalizer::ITEMS_KEY, take("piece_normalizer")),
            pre_tokenizer: component(PreTokenizer::ITEMS_KEY, take("pre_tokenizer")),
            post_processor: component(PostProcessor::ITEMS_KEY, take("post_processor")),
            decoder: component(Decoder::ITEMS_KEY, take("decoder")),
            model: Some(
                component(Model::ITEMS_KEY, take("model"))
                    .expect("canonicalize_value refuses a model that is not an object"),
            ),
        })
    }

    pub(crate) fn compile(&self) -> Result<pipeline::Tokenizer> {
        from_json(&self.to_json()?)
    }

    fn deep_clone(&self) -> Self {
        let deep_clone =
            |spec: &Option<ComponentSpec>| spec.as_ref().map(ComponentSpec::deep_clone);
        Self {
            truncation: self.truncation.clone(),
            padding: self.padding.clone(),
            role_to_token: self.role_to_token.clone(),
            added_tokens: self.added_tokens.clone(),
            normalizer: deep_clone(&self.normalizer),
            piece_normalizer: deep_clone(&self.piece_normalizer),
            pre_tokenizer: deep_clone(&self.pre_tokenizer),
            post_processor: deep_clone(&self.post_processor),
            decoder: deep_clone(&self.decoder),
            model: deep_clone(&self.model),
        }
    }

    pub(crate) fn to_json(&self) -> Result<String> {
        let mut out = String::from("{");
        for (key, field) in self.fields() {
            out.push('"');
            out.push_str(key);
            out.push_str("\":");
            out.push_str(&field.to_json()?);
            out.push(',');
        }
        out.pop();
        out.push('}');
        Ok(out)
    }

    fn fields(&self) -> [(&'static str, Field<'_>); 11] {
        let component = |spec: &Option<ComponentSpec>| match spec {
            Some(spec) => Field::JsonObject(spec.json()),
            None => Field::JsonValue(Cow::Owned(Value::Null)),
        };
        [
            ("version", Field::JsonValue(Cow::Owned(Value::from("2.0")))),
            ("truncation", Field::Truncation(self.truncation.as_ref())),
            ("padding", Field::Padding(self.padding.as_ref())),
            (
                "role_to_token",
                Field::JsonValue(Cow::Borrowed(&self.role_to_token)),
            ),
            (
                "added_tokens",
                Field::JsonValue(Cow::Borrowed(self.added_tokens.json())),
            ),
            ("normalizer", component(&self.normalizer)),
            ("piece_normalizer", component(&self.piece_normalizer)),
            ("pre_tokenizer", component(&self.pre_tokenizer)),
            ("post_processor", component(&self.post_processor)),
            ("decoder", component(&self.decoder)),
            ("model", component(&self.model)),
        ]
    }
}

pub(crate) enum Field<'spec> {
    JsonValue(Cow<'spec, Value>),
    JsonObject(Arc<JsonObject>),
    Padding(Option<&'spec PaddingParams>),
    Truncation(Option<&'spec TruncationParams>),
}

impl Field<'_> {
    fn to_json(&self) -> Result<String> {
        match self {
            Field::JsonValue(value) => Ok(value.to_string()),
            Field::JsonObject(json) => Ok(serde_json::to_string(&**json)
                .expect("a JSON object with string keys always writes")),
            Field::Padding(padding) => padding_to_json(*padding),
            Field::Truncation(truncation) => truncation_to_json(*truncation),
        }
    }
}
