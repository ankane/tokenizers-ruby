use magnus::{Error as RbErr, Ruby, TryConvert, Value};

use crate::RbResult;

pub(crate) struct MaxThreads(usize);

impl TryConvert for MaxThreads {
    fn try_convert(ob: Value) -> RbResult<Self> {
        let value = isize::try_convert(ob)?;
        if value < 1 {
            return Err(RbErr::new(
                Ruby::get_with(ob).exception_arg_error(),
                "max_threads must be at least 1, or None to restore the default",
            ));
        }
        Ok(Self(value as usize))
    }
}

pub(crate) fn get_max_threads() -> usize {
    tk::parallelism::max_threads()
}

pub(crate) fn set_max_threads(max_threads: Option<MaxThreads>) {
    tk::parallelism::set_max_threads(max_threads.map_or(0, |n| n.0));
}
