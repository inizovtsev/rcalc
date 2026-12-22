use std::{cell::OnceCell, ops::Deref};

use crate::types::decimal::Decimal;

const EMPTY_STR: &str = "";

#[derive(Debug, Clone)]
pub struct LazyDecimal {
    s: &'static str,
    c: OnceCell<Decimal>,
}

impl LazyDecimal {
    pub fn new(s: &'static str) -> Self {
        Self {
            s,
            c: OnceCell::new(),
        }
    }
    fn get(&self) -> &Decimal {
        self.c.get_or_init(|| Decimal::from_str(self.s).unwrap())
    }

    pub fn as_decimal_ref(&self) -> &Decimal {
        self.get()
    }
}

impl From<LazyDecimal> for Decimal {
    fn from(value: LazyDecimal) -> Self {
        value.get().to_owned()
    }
}

impl From<Decimal> for LazyDecimal {
    fn from(value: Decimal) -> Self {
        LazyDecimal {
            s: EMPTY_STR,
            c: OnceCell::from(value),
        }
    }
}

impl Deref for LazyDecimal {
    type Target = Decimal;

    fn deref(&self) -> &Self::Target {
        self.get()
    }
}
