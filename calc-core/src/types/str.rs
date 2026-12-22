use std::{borrow::Borrow, error::Error, fmt::Display, hash::Hash, ops::Deref, rc::Rc};

mod small_string {
    use core::fmt;
    use std::fmt::Write;

    #[derive(Clone, Debug, PartialEq, PartialOrd)]
    pub struct SmallString<const N: usize> {
        len: u8,
        data: [u8; N],
    }

    impl<const N: usize> SmallString<N> {
        #[inline]
        pub fn empty() -> Self {
            Self {
                len: 0,
                data: [0; N],
            }
        }

        #[inline]
        pub fn from_str(s: &str) -> Option<Self> {
            if s.len() <= N {
                let mut res = Self::empty();

                let buf = &mut res.data[..s.len()];
                buf.copy_from_slice(s.as_bytes());
                res.len += s.len() as u8;
                Some(res)
            } else {
                None
            }
        }

        #[inline]
        pub fn len(&self) -> usize {
            self.len as usize
        }

        #[inline]
        pub fn as_str(&self) -> &str {
            let data_len = self.len as usize;

            // SAFETY: self.data buffer must have valid utf8 sequence
            unsafe { std::str::from_utf8_unchecked(&self.data[..data_len]) }
        }

        #[inline]
        pub fn has_cap(&self, s: &str) -> bool {
            (self.len as usize) + s.len() <= N
        }
    }

    impl<const N: usize> Write for SmallString<N> {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            if !self.has_cap(s) {
                return Err(fmt::Error);
            }
            let data_len = self.len as usize;
            let buf = &mut self.data[data_len..data_len + s.len()];
            buf.copy_from_slice(s.as_bytes());
            self.len += s.len() as u8;

            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use std::fmt;

        use super::*;

        type SmallString7 = SmallString<7>;

        #[test]
        fn test_write() {
            let mut b = SmallString7::empty();

            assert_eq!(write!(b, "test"), fmt::Result::Ok(()));
            assert_eq!(b.as_str(), "test");

            assert_eq!(write!(b, "_ab"), fmt::Result::Ok(()));
            assert_eq!(b.as_str(), "test_ab");

            assert_eq!(write!(b, "x"), fmt::Result::Err(fmt::Error));
        }
    }
}

mod dyn_string {
    use std::borrow::Borrow;

    use super::small_string::SmallString;

    #[repr(u8)]
    pub enum DynString<const N: usize> {
        Small(SmallString<N>),
        Big(String),
    }

    impl<const N: usize> DynString<N> {
        pub fn empty() -> Self {
            Self::Small(SmallString::<N>::empty())
        }

        pub fn from_str(s: &str) -> Self {
            if let Some(small) = SmallString::<N>::from_str(s) {
                Self::Small(small)
            } else {
                Self::Big(s.into())
            }
        }

        pub fn as_str(&self) -> &str {
            match self {
                DynString::Small(s) => s.as_str(),
                DynString::Big(s) => s,
            }
        }

        pub fn is_small(&self) -> bool {
            matches!(self, Self::Small(_))
        }
    }

    impl<const N: usize> std::fmt::Write for DynString<N> {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            match self {
                Self::Small(st) => {
                    if !st.has_cap(s) {
                        let mut new_str = String::with_capacity(st.len() + s.len());
                        new_str.push_str(st.as_str());
                        new_str.push_str(s);
                        *self = Self::Big(new_str);
                        return Ok(());
                    }

                    st.write_str(s)
                }
                Self::Big(st) => st.write_str(s),
            }
        }
    }

    impl<const N: usize> From<&str> for DynString<N> {
        fn from(value: &str) -> Self {
            DynString::from_str(value)
        }
    }

    // is implemented for joining strings
    impl<const N: usize> Borrow<str> for DynString<N> {
        fn borrow(&self) -> &str {
            self.as_str()
        }
    }

    #[cfg(test)]
    mod tests {
        use std::{fmt, fmt::Write};

        use super::*;

        #[test]
        fn test() {
            let mut b = DynString::<7>::empty();

            assert_eq!(write!(b, "test"), fmt::Result::Ok(()));
            assert_eq!(b.as_str(), "test");
            assert!(b.is_small());

            assert_eq!(write!(b, "_ab"), fmt::Result::Ok(()));
            assert_eq!(b.as_str(), "test_ab");
            assert!(b.is_small());

            assert_eq!(write!(b, "x"), fmt::Result::Ok(()));
            assert_eq!(b.as_str(), "test_abx");

            assert!(!b.is_small());
        }

        #[test]
        fn test_join() {
            let v: Vec<DynString<10>> = vec!["foo".into(), "bar".into()];
            let j = v.join("-");
            assert_eq!(j, "foo-bar")
        }
    }
}

// The value should be in sync with implementation of `Str` bellow
// in order all options have the same size.
const SMALL_STRING_SIZE: usize = 22;

type SmallString = small_string::SmallString<SMALL_STRING_SIZE>;
// It is public because it is used in string formatting logic (see macro `dyn_fmt!` bellow).
pub type DynString = dyn_string::DynString<SMALL_STRING_SIZE>;

macro_rules! dyn_fmt {
    ($($arg:tt)*) => {
        {
            use std::fmt::Write;

            let mut buf = crate::types::DynString::empty();
            _ = write!(buf, $($arg)*);
            buf
        }
    };
}

pub(crate) use dyn_fmt;

#[derive(Debug)]
pub enum Str {
    Small(SmallString),
    Static(&'static str),
    Shared(Rc<str>),
}

impl Display for Str {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Str::Static(s) => write!(f, "{s}"),
            Str::Shared(s) => write!(f, "{s}"),
            Str::Small(s) => write!(f, "{}", s.as_str()),
        }
    }
}

impl Str {
    pub fn from_str(s: &str) -> Self {
        if let Some(small) = SmallString::from_str(s) {
            Self::Small(small)
        } else {
            Self::Shared(s.into())
        }
    }

    pub fn from_static(s: &'static str) -> Self {
        Self::Static(s)
    }

    pub fn from_dyn_str(ds: DynString) -> Self {
        match ds {
            dyn_string::DynString::Small(s) => Self::Small(s),
            dyn_string::DynString::Big(s) => Self::Shared(s.into()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Str::Static(s) => s,
            Str::Shared(s) => s,
            Str::Small(s) => s.as_str(),
        }
    }
}

impl Deref for Str {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl From<&'static str> for Str {
    fn from(s: &'static str) -> Self {
        Self::from_static(s)
    }
}

impl From<DynString> for Str {
    fn from(s: DynString) -> Self {
        Self::from_dyn_str(s)
    }
}

impl From<String> for Str {
    fn from(s: String) -> Self {
        Self::from_str(&s)
    }
}

impl From<Str> for Rc<str> {
    fn from(value: Str) -> Self {
        match value {
            Str::Static(s) => s.into(),
            Str::Shared(s) => s,
            Str::Small(s) => s.as_str().into(),
        }
    }
}

impl Default for Str {
    fn default() -> Self {
        Self::Static("")
    }
}

impl Clone for Str {
    fn clone(&self) -> Self {
        match self {
            Self::Static(s) => Self::Static(s),
            Self::Shared(s) => Self::Shared(s.clone()),
            Self::Small(s) => Self::Small(s.clone()),
        }
    }
}

impl PartialEq for Str {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Str {}

impl Error for Str {}

impl PartialOrd for Str {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Str {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl Hash for Str {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl Borrow<str> for Str {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashSet,
        hash::{DefaultHasher, Hash, Hasher},
    };

    use super::*;

    #[test]
    fn test_static() {
        let s = Str::from_static("foo");
        assert_eq!(3 as usize, s.len());

        let s_fmt: String = format!("{} bar", s);
        assert_eq!("foo bar", s_fmt);
    }

    #[test]
    fn test_eq() {
        let s1 = Str::from_static("foo");
        let s2 = Str::from_str("foo");

        assert_eq!(s1, s2);
    }

    #[test]
    fn test_hash() {
        let s1 = Str::from_static("foo");
        let s2 = Str::from_str("foo");

        let mut h1 = DefaultHasher::new();
        s1.hash(&mut h1);

        let mut h2 = DefaultHasher::new();
        s2.hash(&mut h2);

        assert_eq!(h1.finish(), h2.finish());
    }

    #[test]
    fn test_hash_lookups() {
        let s = "foo";
        let s1 = Str::from_static("foo");
        let s2 = Str::from_str("foo");

        let mut h: HashSet<Str> = HashSet::new();
        h.insert(s2);
        assert!(h.contains(s));
        assert!(h.contains(&s1));
    }

    #[test]
    fn test_hash_ord() {
        let s1_s = Str::from_static("1");
        let s1_rc = Str::from_str("1");

        let s2_s = Str::from_static("2");
        let s2_rc = Str::from_str("2");

        assert!(s1_s < s2_rc);
        assert!(s1_rc < s2_s);
    }
}
