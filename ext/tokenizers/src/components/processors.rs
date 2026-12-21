use super::macros::component_kind;

component_kind! {
    kind: PostProcessor,
    ruby_module: "Processors",
    tokenizer_field: post_processor,
    items_key: None,
    classes: {},
}
