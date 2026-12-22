#[derive(Debug)]
pub enum CalcError {
    Str(String),
    Static(&'static str),
}

impl CalcError {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Str(s) => s,
            Self::Static(s) => s,
        }
    }
}

impl std::fmt::Display for CalcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CalcError::Str(s) => write!(f, "{}", s),
            CalcError::Static(s) => write!(f, "{}", s),
        }
    }
}

impl From<String> for CalcError {
    fn from(msg: String) -> Self {
        Self::Str(msg)
    }
}

impl From<&'static str> for CalcError {
    fn from(msg: &'static str) -> Self {
        Self::Static(msg)
    }
}

impl PartialEq for CalcError {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

macro_rules! calc_err {
    ($s:expr) => {
        Err(CalcError::Static($s))
    };
    (str $s:expr) => {
        Err(CalcError::Str($s))
    };
}

pub(super) use calc_err;
