macro_rules! sequence_class {
    (kind: $kind:ident, class: $class:ident, ruby_module: $ruby_module:literal $(,)?) => {
        mod sequence {
            use super::$kind;
            use $crate::components::component_sequence::ComponentSequence;

            #[derive(Default)]
            pub struct $class;

            impl ComponentSequence<$kind> for $class {}
        }
        pub use sequence::$class;
    };
}

pub(crate) use sequence_class;
