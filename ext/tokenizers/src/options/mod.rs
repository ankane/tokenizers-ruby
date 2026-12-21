pub mod padding;
pub mod truncation;

pub use padding::Padding;
pub use truncation::Truncation;

use magnus::{TryConvert, Value};

use tk::pipeline::Override;
use tk::{PaddingParams, TruncationParams};

use crate::RbResult;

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
        Ok(match Option::<&Padding>::try_convert(obj)? {
            None => Self::Off,
            Some(padding) => Self::With(padding.params().clone()),
        })
    }
}

impl TryConvert for OverrideSentinel<TruncationParams> {
    fn try_convert(obj: Value) -> RbResult<Self> {
        Ok(match Option::<&Truncation>::try_convert(obj)? {
            None => Self::Off,
            Some(truncation) => Self::With(truncation.params().clone()),
        })
    }
}
