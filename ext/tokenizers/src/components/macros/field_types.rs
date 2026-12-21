pub(crate) mod arg {
    pub(crate) type Bool = bool;
    pub(crate) type String<'a> = &'a str;
    pub(crate) type Char = char;
    pub(crate) type Usize = usize;
    pub(crate) type OptionalBool = Option<bool>;
}

pub(crate) mod value {
    pub(crate) type Bool = bool;
    pub(crate) type String = std::string::String;
    pub(crate) type Char = char;
    pub(crate) type Usize = usize;
    pub(crate) type OptionalBool = Option<bool>;
}
