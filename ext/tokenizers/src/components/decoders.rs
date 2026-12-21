use super::macros::component_module;

tk::decoder_schemas!(component_module! {
    kind: Decoder,
    module: decoders,
    ruby_module: "Decoders",
    tokenizer_field: decoder,
    items_key: "decoders",
});
