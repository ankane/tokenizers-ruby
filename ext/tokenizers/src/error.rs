use magnus::{Error as RbErr, Ruby};

pub(crate) fn err<E: std::fmt::Display>(e: E) -> RbErr {
    RbErr::new(Ruby::get().unwrap().exception_arg_error(), e.to_string())
}
