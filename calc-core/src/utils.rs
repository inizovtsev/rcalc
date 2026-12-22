use std::ops::Range;

use log::debug;

pub const DEFAULT_PRECISION: u8 = 12;

// taken from https://blog.jetbrains.com/rust/2024/03/12/rust-iterators-beyond-the-basics-part-ii-key-aspects/
pub struct PipelineBuilder<'a, T> {
    _iter: Box<dyn Iterator<Item = T> + 'a>,
}

impl<'a, T: 'a> PipelineBuilder<'a, T> {
    pub fn new(iter: impl Iterator<Item = T> + 'a) -> Self {
        Self {
            _iter: Box::new(iter),
        }
    }

    #[allow(dead_code)]
    pub fn with_filter(self, cond: impl FnMut(&T) -> bool + 'a) -> Self {
        Self {
            _iter: Box::new(self._iter.filter(cond)),
        }
    }

    #[allow(dead_code)]
    pub fn with_map<S>(self, f: impl FnMut(T) -> S + 'a) -> PipelineBuilder<'a, S> {
        PipelineBuilder {
            _iter: Box::new(self._iter.map(f)),
        }
    }
    pub fn with_filter_map<S>(self, f: impl FnMut(T) -> Option<S> + 'a) -> PipelineBuilder<'a, S> {
        PipelineBuilder {
            _iter: Box::new(self._iter.filter_map(f)),
        }
    }

    #[allow(dead_code)]
    pub fn for_each(self, f: impl FnMut(T) + 'a) {
        self._iter.for_each(f)
    }

    pub fn iter(self) -> impl Iterator<Item = T> + 'a {
        self._iter
    }
}

pub fn convert_formatted_str_to_number(s: &str) -> Option<i64> {
    let prefix = s.chars().take(2).collect::<String>();
    let radix = match prefix.to_lowercase().as_str() {
        "0x" => 16,
        "0o" => 8,
        "0b" => 2,
        _ => {
            return None;
        }
    };

    let res = i64::from_str_radix(&s[2..], radix);

    if let Err(e) = &res {
        debug!("Cannot convert {} to number: {}", s, e);
    }

    res.ok()
}

/// Get substring from &str within unicode boundaries.
///
/// More options are:
/// - <https://stackoverflow.com/questions/37157926/is-there-a-method-like-javascripts-substr-in-rust>
pub fn get_str_subslice(s: &str, range: Range<usize>) -> Option<&str> {
    if range.end < 1 && range.end <= range.start {
        return None;
    }

    let mut iter = s.char_indices();
    let char_index_start = iter.nth(range.start).map(|(i, _)| i)?;
    let char_index_end = iter
        .nth(range.end - range.start - 1)
        .map(|(i, _)| i)
        .unwrap_or(s.len());

    s.get(char_index_start..char_index_end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_str_subslice() {
        let c = "a😺🐶b";
        assert_eq!(get_str_subslice(c, 1..2), Some("😺"));
        assert_eq!(get_str_subslice(c, 2..3), Some("🐶"));
        assert_eq!(get_str_subslice(c, 1..3), Some("😺🐶"));

        assert_eq!(get_str_subslice(c, 0..2), Some("a😺"));
        assert_eq!(get_str_subslice(c, 2..usize::MAX), Some("🐶b"));
    }
}

pub fn is_number(s: &str) -> bool {
    let mut has_decimal_dot = false;
    let mut digits_num = 0;
    for c in s.chars() {
        match c {
            '0'..='9' => digits_num += 1,
            '.' => {
                if has_decimal_dot {
                    // this is second dot, which means wrong number
                    return false;
                }
                has_decimal_dot = true;
            }
            _ => return false,
        }
    }
    digits_num >= 1
}

pub const fn static_sort_pairs<T, const N: usize>(mut arr: [(&str, T); N]) -> [(&str, T); N] {
    let mut i: usize = 0;
    let arr_len = arr.len();

    while i < arr_len {
        let mut j = i + 1;
        while j < arr_len {
            if const_str::compare!(arr[i].0, arr[j].0).is_lt() {
                arr.swap(i, j);
            }
            j += 1;
        }
        i += 1;
    }

    arr
}

pub fn static_binary_search<T>(
    arr: &'static [(&str, T)],
    s: &str,
) -> Option<(&'static str, &'static T)> {
    match arr.binary_search_by(|(name, _)| const_str::compare!(s, *name)) {
        Ok(idx) => Some((arr[idx].0, &arr[idx].1)),
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests_is_number {
    use super::*;

    #[test]
    fn test_is_number() {
        // numbers
        assert!(is_number("123.456"));
        assert!(is_number(".0"));
        assert!(is_number("0."));
        assert!(is_number("0"));
        assert!(is_number("9"));
        // not numbers
        assert!(!is_number("foo"));
        assert!(!is_number(" "));
        assert!(!is_number("."));
    }
}
