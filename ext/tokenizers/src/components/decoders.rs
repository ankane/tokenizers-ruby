use magnus::typed_data::DataTypeBuilder;
use magnus::value::Lazy;
use magnus::{
    DataType, DataTypeFunctions, Module, RClass, RModule, Ruby, TypedData, method, prelude::*,
};
use tk::decoders::Decode;

use crate::RbResult;
use crate::error::err;

#[derive(DataTypeFunctions)]
pub struct Decoder {
    pub(crate) decoder: tk::decoders::Decoder,
}

impl Decoder {
    pub fn decode(&self, tokens: Vec<String>) -> RbResult<String> {
        self.decoder.decode(tokens).map_err(err)
    }
}

macro_rules! getter {
    ($self: ident, $variant: ident, $($name: tt)+) => {{
        let decoder = &$self.decoder;
        if let &tk::decoders::Decoder::$variant(ref dec) = decoder {
            dec.$($name)+
        } else {
            unreachable!()
        }
    }};
}

impl Decoder {
    pub fn word_piece_get_prefix(&self) -> String {
        getter!(self, WordPiece, prefix.clone())
    }
}

static TOKENIZERS: Lazy<RModule> =
    Lazy::new(|ruby| ruby.class_object().const_get("Tokenizers").unwrap());

static DECODERS: Lazy<RModule> =
    Lazy::new(|ruby| ruby.get_inner(&TOKENIZERS).const_get("Decoders").unwrap());

unsafe impl TypedData for Decoder {
    fn class(ruby: &Ruby) -> RClass {
        static CLASS: Lazy<RClass> = Lazy::new(|ruby| {
            let class: RClass = ruby.get_inner(&DECODERS).const_get("Decoder").unwrap();
            class.undef_default_alloc_func();
            class
        });
        ruby.get_inner(&CLASS)
    }

    fn data_type() -> &'static DataType {
        static DATA_TYPE: DataType =
            DataTypeBuilder::<Decoder>::new(c"Tokenizers::Decoders::Decoder").build();
        &DATA_TYPE
    }

    fn class_for(ruby: &Ruby, value: &Self) -> RClass {
        // static BPE_DECODER: Lazy<RClass> = Lazy::new(|ruby| {
        //     let class: RClass = ruby.get_inner(&DECODERS).const_get("BPEDecoder").unwrap();
        //     class.undef_default_alloc_func();
        //     class
        // });
        // static BYTE_FALLBACK: Lazy<RClass> = Lazy::new(|ruby| {
        //     let class: RClass = ruby.get_inner(&DECODERS).const_get("ByteFallback").unwrap();
        //     class.undef_default_alloc_func();
        //     class
        // });
        // static BYTE_LEVEL: Lazy<RClass> = Lazy::new(|ruby| {
        //     let class: RClass = ruby.get_inner(&DECODERS).const_get("ByteLevel").unwrap();
        //     class.undef_default_alloc_func();
        //     class
        // });
        // static CTC: Lazy<RClass> = Lazy::new(|ruby| {
        //     let class: RClass = ruby.get_inner(&DECODERS).const_get("CTC").unwrap();
        //     class.undef_default_alloc_func();
        //     class
        // });
        // static FUSE: Lazy<RClass> = Lazy::new(|ruby| {
        //     let class: RClass = ruby.get_inner(&DECODERS).const_get("Fuse").unwrap();
        //     class.undef_default_alloc_func();
        //     class
        // });
        // static METASPACE: Lazy<RClass> = Lazy::new(|ruby| {
        //     let class: RClass = ruby.get_inner(&DECODERS).const_get("Metaspace").unwrap();
        //     class.undef_default_alloc_func();
        //     class
        // });
        // static REPLACE: Lazy<RClass> = Lazy::new(|ruby| {
        //     let class: RClass = ruby.get_inner(&DECODERS).const_get("Replace").unwrap();
        //     class.undef_default_alloc_func();
        //     class
        // });
        // static STRIP: Lazy<RClass> = Lazy::new(|ruby| {
        //     let class: RClass = ruby.get_inner(&DECODERS).const_get("Strip").unwrap();
        //     class.undef_default_alloc_func();
        //     class
        // });
        static WORD_PIECE: Lazy<RClass> = Lazy::new(|ruby| {
            let class: RClass = ruby.get_inner(&DECODERS).const_get("WordPiece").unwrap();
            class.undef_default_alloc_func();
            class
        });
        match &value.decoder {
            // DecoderWrapper::BPE(_) => ruby.get_inner(&BPE_DECODER),
            // DecoderWrapper::ByteFallback(_) => ruby.get_inner(&BYTE_FALLBACK),
            // DecoderWrapper::ByteLevel(_) => ruby.get_inner(&BYTE_LEVEL),
            // DecoderWrapper::CTC(_) => ruby.get_inner(&CTC),
            // DecoderWrapper::Fuse(_) => ruby.get_inner(&FUSE),
            // DecoderWrapper::Metaspace(_) => ruby.get_inner(&METASPACE),
            // DecoderWrapper::Replace(_) => ruby.get_inner(&REPLACE),
            // DecoderWrapper::Strip(_) => ruby.get_inner(&STRIP),
            tk::decoders::Decoder::WordPiece(_) => ruby.get_inner(&WORD_PIECE),
            _ => todo!(),
        }
    }
}

pub fn init(module: &RModule) -> RbResult<()> {
    let ruby = Ruby::get_with(module.as_value());

    let decoder = module.define_class("Decoder", ruby.class_object())?;
    decoder.define_method("decode", method!(Decoder::decode, 1))?;

    let class = module.define_class("WordPiece", decoder)?;
    class.define_method("prefix", method!(Decoder::word_piece_get_prefix, 0))?;

    Ok(())
}
