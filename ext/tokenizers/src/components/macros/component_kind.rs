#[rustfmt::skip]
macro_rules! component_kind {
    (
        kind: $kind:ident,
        ruby_module: $ruby_module:literal,
        tokenizer_field: $tokenizer_field:ident,
        items_key: $items_key:expr,
        classes: { $($json_type:pat => $class:ident),* $(,)? } $(,)?
    ) => {
        #[derive(Default)]
        pub struct $kind;

        impl $crate::components::ComponentKind for $kind {
            const ITEMS_KEY: Option<&'static str> = $items_key;

            fn tokenizer_field_mut(
                spec: &mut $crate::tokenizer::TokenizerSpec,
            ) -> &mut Option<$crate::components::component_spec::ComponentSpec> {
                &mut spec.$tokenizer_field
            }
        }
    };
}

pub(crate) use component_kind;
