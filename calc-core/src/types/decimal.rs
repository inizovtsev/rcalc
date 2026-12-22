use std::{
    num::NonZero,
    ops::{Add, Div, Mul, Sub},
    str::FromStr,
};

use bigdecimal::{BigDecimal, FromPrimitive, One, ToPrimitive, Zero};

use crate::{CalcError, calc_err, types::Str};

pub const DEFAULT_PRECISION: u8 = 12;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Decimal(BigDecimal);

impl Decimal {
    pub fn one() -> Self {
        Self(BigDecimal::one())
    }

    pub fn zero() -> Self {
        Self(BigDecimal::zero())
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    pub fn from_i64(val: i64) -> Self {
        Self(val.into())
    }

    pub fn from_u64(val: u64) -> Self {
        Self(val.into())
    }

    pub fn from_f64(val: f64) -> Option<Self> {
        Some(Self(BigDecimal::from_f64(val)?))
    }

    pub fn from_f64_precision(val: f64, precision: u64) -> Option<Self> {
        let d = BigDecimal::from_f64(val)?.with_prec(precision);
        Some(Self(d))
    }

    pub fn from_str(val: &str) -> Option<Self> {
        BigDecimal::from_str(val).map(Self).ok()
    }

    pub fn from_str_exp(val: &str) -> Result<Self, CalcError> {
        // TODO: check this is the same as from_str
        let d = val
            .parse::<bigdecimal::BigDecimal>()
            .map_err(|e| CalcError::Str(format!("Cannot parse decimal: {}", e)))?;

        Ok(Self(d))
    }

    pub fn to_i64(&self) -> Option<i64> {
        self.0.to_i64()
    }

    pub fn to_i8(&self) -> Option<i8> {
        self.0.to_i8()
    }

    pub fn to_f64(&self) -> Option<f64> {
        self.0.to_f64()
    }

    pub fn to_u64(&self) -> Option<u64> {
        self.0.to_u64()
    }

    pub fn abs(&self) -> Self {
        Self(self.0.abs())
    }

    pub fn powi(&self, exp: i64) -> Self {
        Self(self.0.powi(exp))
    }

    pub fn to_string(&self, decimals: Option<u8>) -> Result<Str, CalcError> {
        let mut d = self.0.clone();
        let decimals = decimals.unwrap_or(DEFAULT_PRECISION);

        // Applying precision can lead to extra zeros for integer numbers,
        // so do it only in case exponent is not 0.
        let (_, exp_val) = d.as_bigint_and_exponent();

        if exp_val >= (decimals as i64) {
            let int_digits = d.digits() as i64 - exp_val;
            let mut decimals = decimals as i64 + int_digits;

            if decimals <= 0 {
                decimals = DEFAULT_PRECISION as i64;
            }

            let decimals_nz = match NonZero::new(decimals as u64) {
                Some(d) => d,
                None => return calc_err!("decimals num cannot be zero"),
            };

            d = bigdecimal::Context::default()
                .with_precision(decimals_nz)
                .round_decimal(d);
        };

        let mut d_str = d.to_string();
        // remove trailing zeroes for non-integers
        if exp_val > 0 && d_str.chars().filter(|c| *c == 'e' || *c == 'E').count() == 0 {
            d_str = d_str.trim_end_matches("0").to_owned();
        }

        if let Some(s) = d_str.strip_suffix(".") {
            d_str = s.to_owned()
        };

        Ok(d_str.into())
    }
}

impl From<i64> for Decimal {
    fn from(val: i64) -> Self {
        Decimal::from_i64(val)
    }
}

impl TryFrom<f64> for Decimal {
    type Error = CalcError;

    fn try_from(val: f64) -> Result<Self, Self::Error> {
        Decimal::from_f64(val).ok_or(CalcError::Static("Cannot convert float to decimal"))
    }
}

/*------------------------------------------------------------------------
 *                           MACROS
 *------------------------------------------------------------------------*/

macro_rules! impl_for_type {
    ($tp:ty, $trait:ident, $op:ident ) => {
        impl $trait<$tp> for Decimal {
            type Output = Decimal;

            #[inline]
            fn $op(self, rhs: $tp) -> Self::Output {
                Decimal(self.0.$op(rhs))
            }
        }

        impl $trait<$tp> for &'_ Decimal {
            type Output = Decimal;

            #[inline]
            fn $op(self, rhs: $tp) -> Self::Output {
                Decimal((&self.0).$op(rhs))
            }
        }

        impl $trait<Decimal> for $tp {
            type Output = Decimal;

            #[inline]
            fn $op(self, rhs: Decimal) -> Self::Output {
                Decimal((Into::<BigDecimal>::into(self)).$op(rhs.0))
            }
        }

        impl $trait<&'_ Decimal> for $tp {
            type Output = Decimal;

            #[inline]
            fn $op(self, rhs: &Decimal) -> Self::Output {
                Decimal(Into::<BigDecimal>::into(self).$op(&rhs.0))
            }
        }
    };
}

macro_rules! impl_op {
    ($trait:ident, $op:ident ) => {
        impl $trait<Decimal> for Decimal {
            type Output = Decimal;

            #[inline]
            fn $op(self, rhs: Self) -> Self::Output {
                Decimal(self.0.$op(rhs.0))
            }
        }

        impl $trait<&Decimal> for Decimal {
            type Output = Decimal;

            #[inline]
            fn $op(self, rhs: &Self) -> Self::Output {
                Decimal(self.0.$op(&rhs.0))
            }
        }

        impl $trait<Decimal> for &'_ Decimal {
            type Output = Decimal;

            #[inline]
            fn $op(self, rhs: Decimal) -> Self::Output {
                Decimal((&self.0).$op(rhs.0))
            }
        }

        impl $trait<&Decimal> for &'_ Decimal {
            type Output = Decimal;

            #[inline]
            fn $op(self, rhs: &Decimal) -> Self::Output {
                Decimal((&self.0).$op(&rhs.0))
            }
        }
    };
}

/*------------------------------------------------------------------------
 *                           OPERATIONS
 *------------------------------------------------------------------------*/

//
// Addition functions
//

impl_op!(Add, add);
impl_for_type!(i64, Add, add);

//
// Subtraction operators
//

impl_op!(Sub, sub);
impl_for_type!(i64, Sub, sub);

//
// Division operators
//

impl_op!(Div, div);
impl_for_type!(i64, Div, div);

//
// Multiplication operators
//

impl_op!(Mul, mul);
impl_for_type!(i64, Mul, mul);

/*------------------------------------------------------------------------
 *                           TESTS
 *------------------------------------------------------------------------*/

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_pars_str() {
        assert_eq!(Decimal::from_str("42"), Some(42.into()));
        assert_eq!(Decimal::from_str("inf"), None);
        assert_eq!(
            Decimal::from_str("3.14"),
            Decimal::from_f64_precision(3.14, 3)
        );

        // NOTE: they are the same for BigDecimal, can be different for other crates
        assert_eq!(Decimal::from_str("1.0e3"), Some(1000.into()));
        assert_eq!(Decimal::from_str_exp("1.0e3"), Ok(1000.into()));
        assert_eq!(Decimal::from_str_exp("5e-1").ok(), Decimal::from_str("0.5"));
    }

    #[test]
    fn test_add() {
        let d1: Decimal = 42.into();
        let d2 = 24;
        assert_eq!(&d1 + d2, 66.into());
        assert_eq!(&d1 + 7, 49.into());
    }

    #[test]
    fn test_sub() {
        let d1: Decimal = 42.into();
        let d2 = 24;
        assert_eq!(&d1 - d2, 18.into());
        assert_eq!(&d1 - 7, 35.into());
    }

    #[test]
    fn test_mul() {
        assert_eq!(Decimal::one() * 10 * 7, 70.into());
    }

    #[test]
    fn test_div() {
        let d1: Decimal = 42.into();
        assert_eq!(&d1 / 7, 6.into());
        assert_eq!(Some(&d1 / 8), Decimal::from_f64_precision(5.25, 3));
    }

    #[test]
    fn test_abs() {
        let d: Decimal = (-42).into();
        assert_eq!(d.abs(), 42.into());
    }

    #[test]
    fn test_powi() {
        let d: Decimal = (-42).into();
        assert_eq!(d.powi(3), (-74_088).into());

        assert_eq!(Decimal::from_i64(-9).powi(2), 81.into());

        assert_eq!(Ok(Decimal::from_i64(8).powi(-2)), 0.015625.try_into());
    }

    #[test]
    fn test_to_string() {
        let d = Decimal::one() / 3;
        assert_eq!(d.to_string(Some(3)), Ok("0.333".into()));

        let d = Decimal::one() / 3;
        assert_eq!(d.to_string(Some(5)), Ok("0.33333".into()));

        let d = Decimal::one() / 3;
        assert_eq!(d.to_string(None), Ok("0.333333333333".into()));

        let d: Decimal = 42.into();
        assert_eq!((d * 1000).to_string(None), Ok("42000".into()));

        let d: Decimal = 1e20.try_into().unwrap();
        assert_eq!(d.to_string(None), Ok("100000000000000000000".into()));

        let d: Decimal = 1.5e-20.try_into().unwrap();
        // TODO: recheck, this looks wrong
        assert_eq!(d.to_string(Some(3)), Ok("1.50000000000E-20".into()));
    }
}
