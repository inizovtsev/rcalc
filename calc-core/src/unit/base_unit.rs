use std::ops;

pub enum UnitName {
    Meter = 0,
    Kilogram = 1,
    Second = 2,
    Ampere = 3,
    Kelvin = 4,
}

/*
Fields:
    m  // meters
    kg // kilograms
    s  // seconds
    A  // amperes
    K  // kelvins

*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BaseUnit([i8; 5]);

impl BaseUnit {
    #[inline]
    pub const fn empty() -> Self {
        Self([0, 0, 0, 0, 0])
    }

    pub const fn new(m: i8, kg: i8, s: i8, a: i8, k: i8) -> Self {
        Self([m, kg, s, a, k])
    }

    pub const fn set(&mut self, unit_name: UnitName, val: i8) -> &mut Self {
        match unit_name {
            UnitName::Meter => self.0[0] = val,
            UnitName::Kilogram => self.0[1] = val,
            UnitName::Second => self.0[2] = val,
            UnitName::Ampere => self.0[3] = val,
            UnitName::Kelvin => self.0[4] = val,
        }
        self
    }

    pub fn is_equal(&self, other: &Self) -> bool {
        if self == other {
            return true;
        }
        false
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::empty()
    }

    pub fn multiply(&self, other: &Self) -> Self {
        let mut u = Self::empty();
        for n in 0..self.0.len() {
            u.0[n] = self.0[n] + other.0[n];
        }
        u
    }

    pub fn divide(&self, other: &Self) -> Self {
        let mut u = Self::empty();
        for n in 0..self.0.len() {
            u.0[n] = self.0[n] - other.0[n];
        }
        u
    }

    pub fn power(&self, pow: i8) -> Self {
        let mut u = Self::empty();
        for n in 0..self.0.len() {
            u.0[n] = self.0[n] * pow;
        }
        u
    }
}

impl std::fmt::Display for BaseUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_empty() {
            return f.write_str("");
        }

        const NAMES: [&str; 5] = ["m", "kg", "s", "A", "K"];

        let mut pos: Vec<DynString> = vec![];
        let mut neg: Vec<DynString> = vec![];

        for (i, v) in NAMES.iter().enumerate() {
            let pow = self.0[i];
            if pow == 1 {
                pos.push((*v).into());
            } else if pow >= 2 {
                pos.push(dyn_fmt!("{}^{}", v, pow));
            } else if pow == -1 {
                neg.push((*v).into());
            } else if pow <= -2 {
                neg.push(dyn_fmt!("{}^{}", v, -pow));
            }
        }

        let top = if pos.is_empty() {
            "1".to_string()
        } else {
            pos.join(" * ")
        };

        let bottom = if neg.is_empty() {
            "".to_string()
        } else {
            let mut s = neg.join(" * ");
            if neg.len() >= 2 {
                s = format!("({})", s);
            }
            format!(" / {}", s)
        };

        write![f, "[{}{}]", top, bottom]
    }
}

impl ops::Mul for BaseUnit {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.multiply(&rhs)
    }
}

impl ops::Div for BaseUnit {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        self.divide(&rhs)
    }
}

impl ops::Index<UnitName> for BaseUnit {
    type Output = i8;

    fn index(&self, unit: UnitName) -> &Self::Output {
        match unit {
            UnitName::Meter => &self.0[0],
            UnitName::Kilogram => &self.0[1],
            UnitName::Second => &self.0[2],
            UnitName::Ampere => &self.0[3],
            UnitName::Kelvin => &self.0[4],
        }
    }
}

impl ops::IndexMut<UnitName> for BaseUnit {
    fn index_mut(&mut self, unit: UnitName) -> &mut Self::Output {
        match unit {
            UnitName::Meter => &mut self.0[0],
            UnitName::Kilogram => &mut self.0[1],
            UnitName::Second => &mut self.0[2],
            UnitName::Ampere => &mut self.0[3],
            UnitName::Kelvin => &mut self.0[4],
        }
    }
}

macro_rules! b_unit_st {
    ( $( $m:tt, $v:expr ),* ) => {
        *BaseUnit::empty()
            $(
                .set(UnitName::$m, $v)
            )*
    };
}

pub(super) use b_unit_st;

use crate::types::{DynString, dyn_fmt};
