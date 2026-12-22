use std::ops;

use crate::types::Decimal;
use crate::unit::BaseUnit;
use crate::{CalcError, calc_err};

#[derive(Clone, PartialEq, Eq)]
pub struct Quantity {
    decimal: Decimal,
    unit: BaseUnit,
}

impl Quantity {
    pub fn new(decimal: Decimal, unit: BaseUnit) -> Self {
        Self { decimal, unit }
    }

    pub fn from_str_unwrap(s: &str) -> Self {
        let decimal = Decimal::from_str(s).unwrap();
        Self {
            decimal,
            unit: BaseUnit::empty(),
        }
    }

    pub fn from_f64(v: f64) -> Result<Self, CalcError> {
        let decimal = Decimal::from_f64(v).ok_or("Cannot convert f64 to decimal")?;
        Ok(Self {
            decimal,
            unit: BaseUnit::empty(),
        })
    }

    pub fn from_i64(v: i64) -> Result<Self, CalcError> {
        let decimal = Decimal::from_i64(v);
        Ok(Self {
            decimal,
            unit: BaseUnit::empty(),
        })
    }

    pub fn from_u64(v: u64) -> Result<Self, CalcError> {
        let decimal = Decimal::from_u64(v);
        Ok(Self {
            decimal,
            unit: BaseUnit::empty(),
        })
    }

    pub fn from_big_decimal(d: &Decimal) -> Self {
        Self {
            decimal: d.clone(),
            unit: BaseUnit::empty(),
        }
    }

    pub fn from_big_decimal_move(d: Decimal) -> Self {
        Self {
            decimal: d,
            unit: BaseUnit::empty(),
        }
    }

    // TODO: make it private
    pub fn get_decimal(&self) -> &Decimal {
        &self.decimal
    }

    // TODO: make it private
    pub fn get_base_unit(&self) -> &BaseUnit {
        &self.unit
    }

    pub fn has_empty_unit(&self) -> bool {
        self.unit.is_empty()
    }

    pub fn units_equal(&self, other: &Self) -> bool {
        self.unit.is_equal(&other.unit)
    }

    pub fn decimal_to_f64(&self) -> Result<f64, CalcError> {
        self.decimal
            .to_f64()
            .ok_or(CalcError::Static("Cannot convert decimal to float"))
    }

    pub fn decimal_to_i64(&self) -> Result<i64, CalcError> {
        self.decimal
            .to_i64()
            .ok_or(CalcError::Static("Cannot convert decimal to integer"))
    }

    pub fn decimal_to_u64(&self) -> Result<u64, CalcError> {
        self.decimal.to_u64().ok_or(CalcError::Static(
            "Cannot convert decimal to unsigned integer",
        ))
    }

    pub fn ensure_no_unit(&self) -> Result<&Self, CalcError> {
        if !self.unit.is_empty() {
            return calc_err!("Unit should not be defined");
        }
        Ok(self)
    }

    pub fn ensure_is_int(&self) -> Result<&Self, CalcError> {
        let f = self.decimal_to_f64()?;
        if !(f.fract() == 0.0) {
            return calc_err!("Value should be integer");
        }
        Ok(self)
    }
}

impl std::fmt::Debug for Quantity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.decimal.to_string(None).unwrap_or("NA".into());

        f.debug_struct("Quantity")
            .field("decimal", &s)
            .field("unit", &self.unit.to_string())
            .finish()
    }
}

impl ops::Div for Quantity {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Quantity::new(self.decimal / rhs.decimal, self.unit / rhs.unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_str_1() {
        let _ = Quantity::from_str_unwrap("123");
    }
}
