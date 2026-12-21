pub(crate) mod component_sequence;
pub(crate) mod component_spec;
pub(crate) mod decoders;
pub(crate) mod macros;
pub(crate) mod models;
pub(crate) mod normalizers;
pub(crate) mod piece_normalizers;
pub(crate) mod pre_tokenizers;
pub(crate) mod processors;

use crate::JsonObject;
use crate::components::component_spec::{ComponentSpec, SingleSpec};
use crate::error::err;
use crate::tokenizer::TokenizerSpec;

pub(crate) trait ComponentKind {
    const ITEMS_KEY: Option<&'static str>;

    fn tokenizer_field_mut(spec: &mut TokenizerSpec) -> &mut Option<ComponentSpec>;
}

pub(crate) trait JsonFieldsExt {}
