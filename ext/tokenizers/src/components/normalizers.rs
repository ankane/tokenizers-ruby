use magnus::typed_data::DataTypeBuilder;
use magnus::value::Lazy;
use magnus::{
    DataType, DataTypeFunctions, Module, RClass, RModule, Ruby, TypedData, method, prelude::*,
};

use crate::RbResult;
use crate::error::err;

#[derive(DataTypeFunctions)]
pub struct Normalizer {
    pub(crate) normalizer: tk::pipeline::Normalizer,
}

static TOKENIZERS: Lazy<RModule> =
    Lazy::new(|ruby| ruby.class_object().const_get("Tokenizers").unwrap());

static NORMALIZERS: Lazy<RModule> = Lazy::new(|ruby| {
    ruby.get_inner(&TOKENIZERS)
        .const_get("Normalizers")
        .unwrap()
});

unsafe impl TypedData for Normalizer {
    fn class(ruby: &Ruby) -> RClass {
        static CLASS: Lazy<RClass> = Lazy::new(|ruby| {
            let class: RClass = ruby
                .get_inner(&NORMALIZERS)
                .const_get("Normalizer")
                .unwrap();
            class.undef_default_alloc_func();
            class
        });
        ruby.get_inner(&CLASS)
    }

    fn data_type() -> &'static DataType {
        static DATA_TYPE: DataType =
            DataTypeBuilder::<Normalizer>::new(c"Tokenizers::Normalizers::Normalizer").build();
        &DATA_TYPE
    }

    fn class_for(ruby: &Ruby, value: &Self) -> RClass {
        match &value.normalizer {
            _ => todo!(),
        }
    }
}

pub fn init(module: &RModule) -> RbResult<()> {
    let ruby = Ruby::get_with(module.as_value());

    let normalizer = module.define_class("Normalizer", ruby.class_object())?;

    Ok(())
}
