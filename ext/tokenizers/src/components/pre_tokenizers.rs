use super::macros::component_module;

tk::pre_tokenizer_schemas!(component_module! {
    kind: PreTokenizer,
    module: pre_tokenizers,
    ruby_module: "Tokenizers::PreTokenizers",
    tokenizer_field: pre_tokenizer,
    items_key: "pretokenizers",
});
