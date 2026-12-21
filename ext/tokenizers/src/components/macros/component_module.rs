macro_rules! component_module {
    ({
        kind: $kind:ident,
        module: $module:ident,
        ruby_module: $ruby_module:literal,
        tokenizer_field: $tokenizer_field:ident
        $(, items_key: $items_key:literal)?
        $(, also_exports: [$($export:path),* $(,)?])? $(,)?
    } $($definitions:tt)*) => {
        $crate::components::macros::component_module! {
            @module {
                kind: $kind,
                module: $module,
                ruby_module: $ruby_module,
                tokenizer_field: $tokenizer_field,
                sequence: [$($items_key => Sequence)?],
                also_exports: [$($($export),*)?],
            } $($definitions)*
        }
    };
    (@items_key) => { None };
    (@items_key $items_key:literal) => { Some($items_key) };
    (@module {
        kind: $kind:ident,
        module: $module:ident,
        ruby_module: $ruby_module:literal,
        tokenizer_field: $tokenizer_field:ident,
        sequence: [$($items_key:literal => $sequence:ident)?],
        also_exports: [$($export:path),*],
    } $(
        $(#[doc = $doc:literal])+
        $class:ident $({
            $($key:ident: $field_type:ident $(($choices:expr))? $(= $default:tt)?),* $(,)?
        })?
    ),* $(,)?) => {
        mod classes {
            $crate::components::macros::component_kind! {
                kind: $kind,
                ruby_module: $ruby_module,
                tokenizer_field: $tokenizer_field,
                items_key: $crate::components::macros::component_module!(@items_key $($items_key)?),
                classes: { $(stringify!($sequence) => $sequence,)? $(stringify!($class) => $class),* },
            }

            $($crate::components::macros::sequence_class! {
                kind: $kind,
                class: $sequence,
                ruby_module: $ruby_module,
            })?

            $(
                pub struct $class;
            )*
        }

        pub use classes::{$kind, $($sequence,)? $($class),*};

        use magnus::{Ruby, RModule, prelude::*};
        use crate::RbResult;

        pub fn init(tokenizers: &RModule) -> RbResult<()> {
            let ruby = Ruby::get_with(tokenizers.as_value());
            let module = tokenizers.define_module($ruby_module)?;
            $(
                module.define_class(stringify!($class), ruby.class_object())?;
            )*

            Ok(())
        }
    };
}

pub(crate) use component_module;
