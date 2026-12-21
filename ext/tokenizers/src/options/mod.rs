pub mod padding;
pub mod truncation;

pub use padding::Padding;
pub use truncation::Truncation;

use magnus::prelude::*;
use magnus::value::Lazy;
use magnus::{RModule, Ruby, TryConvert, Value};

use tk::pipeline::Override;
use tk::{PaddingParams, TruncationParams};

use crate::RbResult;

static NO_DEFAULT: Lazy<Value> = Lazy::new(|rb| {
    rb.class_object()
        .const_get::<_, RModule>("Tokenizers")
        .unwrap()
        .const_get("NO_DEFAULT")
        .unwrap()
});

pub enum OverrideSentinel<T> {
    InheritConfig,
    Off,
    With(T),
}

impl<T> From<OverrideSentinel<T>> for Override<T> {
    fn from(sentinel: OverrideSentinel<T>) -> Self {
        match sentinel {
            OverrideSentinel::InheritConfig => Override::InheritConfig,
            OverrideSentinel::Off => Override::Off,
            OverrideSentinel::With(params) => Override::With(params),
        }
    }
}

impl TryConvert for OverrideSentinel<PaddingParams> {
    fn try_convert(obj: Value) -> RbResult<Self> {
        if obj.eql(Ruby::get_with(obj).get_inner(&NO_DEFAULT))? {
            return Ok(Self::InheritConfig);
        }

        Ok(match Option::<&Padding>::try_convert(obj)? {
            None => Self::Off,
            Some(padding) => Self::With(padding.params().clone()),
        })
    }
}

impl TryConvert for OverrideSentinel<TruncationParams> {
    fn try_convert(obj: Value) -> RbResult<Self> {
        if obj.eql(Ruby::get_with(obj).get_inner(&NO_DEFAULT))? {
            return Ok(Self::InheritConfig);
        }

        Ok(match Option::<&Truncation>::try_convert(obj)? {
            None => Self::Off,
            Some(truncation) => Self::With(truncation.params().clone()),
        })
    }
}
