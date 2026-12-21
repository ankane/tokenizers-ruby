use super::macros::component_module;

tk::piece_normalizer_schemas!(component_module! {
    kind: PieceNormalizer,
    module: piece_normalizers,
    ruby_module: "Tokenizers::PieceNormalizers",
    tokenizer_field: piece_normalizer,
});
