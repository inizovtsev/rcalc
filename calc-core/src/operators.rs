use crate::{
    errors::{CalcError, calc_err},
    features,
    operations::{Operand, OperationResult},
    operators::static_operators::{BASE_OPERATORS, BITWISE_OPERATORS, StaticOperatorInfo},
    quantity::Quantity,
    types::Str,
    utils::static_binary_search,
};

type OperatorHandler = fn(Operand, Operand) -> Result<OperationResult, CalcError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorType {
    Infix,
    Prefix,
    Postfix,
}

#[derive(Clone)]
pub struct Operator {
    name: Str,
    handler: OperatorHandler,
    priority: u8,
    is_right_associative: bool,
    type_: OperatorType,
}

impl std::fmt::Debug for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Operator")
            .field("name", &self.name)
            .field("priority", &self.priority)
            .field("type_", &self.type_)
            .finish()
    }
}

impl Operator {
    fn init_postfix(name: Str, priority: u8, handler: OperatorHandler) -> Self {
        Self {
            name,
            handler,
            priority,
            is_right_associative: false,
            type_: OperatorType::Postfix,
        }
    }

    fn init_prefix(name: Str, priority: u8, handler: OperatorHandler) -> Self {
        Self {
            name,
            handler,
            priority,
            is_right_associative: false,
            type_: OperatorType::Prefix,
        }
    }

    pub fn construct_implicit_multiplication() -> Self {
        Self {
            name: "<impl *>".into(),
            handler: ops::mul,
            priority: 8,
            is_right_associative: false,
            type_: OperatorType::Infix,
        }
    }

    pub fn from_static(name: &'static str, info: &StaticOperatorInfo) -> Self {
        Self {
            name: name.into(),
            handler: info.handler,
            priority: info.priority,
            is_right_associative: info.is_right_associative,
            type_: info.type_,
        }
    }

    pub fn name(&self) -> Str {
        self.name.clone()
    }

    pub fn is_postfix(&self) -> bool {
        self.type_ == OperatorType::Postfix
    }

    pub fn is_prefix(&self) -> bool {
        self.type_ == OperatorType::Prefix
    }

    pub fn is_right_associative(&self) -> bool {
        self.is_right_associative
    }

    pub fn get_priority(&self) -> u8 {
        self.priority
    }

    // TODO: refactor to use some kind of enum
    pub fn get_operands_num(&self) -> u8 {
        if self.type_ == OperatorType::Infix {
            return 2;
        }
        1
    }

    pub fn calc(&self, o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        if o1.is_none() {
            return calc_err!("First element is not defined");
        } else if self.get_operands_num() == 1 && !o2.is_none() {
            return calc_err!("Second element should not be defined");
        } else if self.get_operands_num() == 2 && o2.is_none() {
            return calc_err!("Second element is not defined");
        };

        (self.handler)(o1, o2)
    }
}

mod ops {
    use super::*;
    use crate::{errors::calc_err, types::Decimal};

    #[inline]
    fn q_res(q: Quantity) -> Result<OperationResult, CalcError> {
        Ok(OperationResult::Quantity(q))
    }

    fn check_units_match(o1: &Operand, o2: &Operand) -> Result<(), CalcError> {
        let q1 = o1.to_quantity_res()?;
        let q2 = o2
            .to_quantity_res()
            .map_err(|e| format!("Error in second operand: {}", e))?;

        if !q1.units_equal(&q2) {
            return calc_err!("Units are not match!");
        }

        Ok(())
    }

    pub fn add(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        let res: Decimal;

        let (q1, q2) = (o1.to_quantity_res()?, o2.to_quantity_res()?);
        if let Operand::Percentage(p) = o2 {
            res = q1.get_decimal() * (p + 1);
        } else {
            check_units_match(&o1, &o2)?;
            res = q1.get_decimal() + q2.get_decimal();
        }

        q_res(Quantity::new(res, *q1.get_base_unit()))
    }

    pub fn sub(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        let res: Decimal;

        let (q1, q2) = (o1.to_quantity_res()?, o2.to_quantity_res()?);
        if let Operand::Percentage(p) = o2 {
            res = q1.get_decimal() * (1 - p);
        } else {
            check_units_match(&o1, &o2)?;
            res = q1.get_decimal() - q2.get_decimal();
        }

        q_res(Quantity::new(res, *q1.get_base_unit()))
    }

    pub fn sub_pref(o1: Operand, _: Operand) -> Result<OperationResult, CalcError> {
        let q1 = o1.to_quantity_res()?;
        q_res(Quantity::new(q1.get_decimal() * -1, *q1.get_base_unit()))
    }

    pub fn mul(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        if let Operand::Unit(u) = &o2 {
            return Ok(OperationResult::Quantity(
                u.apply_to_quantity(&o1.to_quantity_res()?),
            ));
        }

        let (q1, q2) = (o1.to_quantity_res()?, o2.to_quantity_res()?);
        q_res(Quantity::new(
            q1.get_decimal() * q2.get_decimal(),
            *q1.get_base_unit() * *q2.get_base_unit(),
        ))
    }

    pub fn div(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        let (q1, q2) = (o1.to_quantity_res()?, o2.to_quantity_res()?);

        let q2_dec = q2.get_decimal();
        if q2_dec.is_zero() {
            return calc_err!("Division by zero");
        }

        q_res(Quantity::new(
            q1.get_decimal() / q2.get_decimal(),
            *q1.get_base_unit() / *q2.get_base_unit(),
        ))
    }

    pub fn pow(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        let (q1, q2) = (o1.to_quantity_res()?, o2.to_quantity_res()?);

        if !q2.get_base_unit().is_empty() {
            return calc_err!("Unit of second operand should be empty");
        }

        let q1_f64 = q1.decimal_to_f64()?;
        let q2_f64 = q2.decimal_to_f64()?;

        let new_decimal =
            Decimal::from_f64(q1_f64.powf(q2_f64)).ok_or("Cannot convert f64 to decimal")?;
        let new_unit = if q1.get_base_unit().is_empty() {
            *q1.get_base_unit()
        } else {
            if !(q2_f64.fract() == 0.0) {
                return calc_err!("Cannot raise unit to that power");
            };
            q1.get_base_unit().power(
                q2.get_decimal()
                    .to_i8()
                    .ok_or("Cannot raise unit to that power")?,
            )
        };
        q_res(Quantity::new(new_decimal, new_unit))
    }

    pub fn percentage(o1: Operand, _: Operand) -> Result<OperationResult, CalcError> {
        let mut q = o1
            .to_quantity_res()?
            .ensure_no_unit()?
            .get_decimal()
            .clone();
        q = q / 100;
        Ok(OperationResult::Percentage(q.clone()))
    }

    pub fn factorial(o1: Operand, _: Operand) -> Result<OperationResult, CalcError> {
        let n = o1
            .to_quantity_res()?
            .ensure_no_unit()?
            .ensure_is_int()?
            .get_decimal()
            .to_i64()
            .ok_or("cannot convert to i64")?;

        if n < 0 {
            return calc_err!("Operator ! does not allow negative operand");
        }

        let res = (1..n + 1).fold(Decimal::one(), |acc, i| acc * i);
        q_res(Quantity::from_big_decimal(&res))
    }

    fn ensure_bitwise_operators(o1: Operand, o2: Operand) -> Result<(i64, i64), CalcError> {
        let (q1, q2) = (o1.to_quantity_res()?, o2.to_quantity_res()?);

        let i1 = q1
            .ensure_is_int()
            .and_then(|v| v.ensure_no_unit())
            .and_then(|v| v.decimal_to_i64())
            .map_err(|e| format!("Wrong first operand for bitwise operation: {}", e))?;

        let i2 = q2
            .ensure_is_int()
            .and_then(|v| v.ensure_no_unit())
            .and_then(|v| v.decimal_to_i64())
            .map_err(|e| format!("Wrong second operand for bitwise operation: {}", e))?;

        Ok((i1, i2))
    }

    pub fn bitwise_shift_left(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        let (a, b) = ensure_bitwise_operators(o1, o2)?;
        let b: u32 = b
            .try_into()
            .map_err(|_| "Cannot convert types for binary operations")?;
        let r = a.checked_shl(b).ok_or("Cannot perform left shift")?;

        q_res(Quantity::from_i64(r)?)
    }

    pub fn bitwise_shift_right(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        let (a, b) = ensure_bitwise_operators(o1, o2)?;
        let b: u32 = b
            .try_into()
            .map_err(|_| "Cannot convert types for binary operations")?;
        let r = a.checked_shr(b).ok_or("Cannot perform right shift")?;

        q_res(Quantity::from_i64(r)?)
    }

    pub fn bitwise_shift_and(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        let (a, b) = ensure_bitwise_operators(o1, o2)?;
        let r = a & b;

        q_res(Quantity::from_i64(r)?)
    }

    pub fn bitwise_shift_or(o1: Operand, o2: Operand) -> Result<OperationResult, CalcError> {
        let (a, b) = ensure_bitwise_operators(o1, o2)?;
        let r = a | b;

        q_res(Quantity::from_i64(r)?)
    }
}

mod static_operators {
    use crate::utils::static_sort_pairs;

    use super::{OperatorHandler, OperatorType, ops};

    macro_rules! op {
        ( $name:expr, $type:expr, $handler:expr, $priority:expr, $is_right_associative:expr ) => {
            (
                $name,
                StaticOperatorInfo {
                    handler: $handler,
                    priority: $priority,
                    is_right_associative: $is_right_associative,
                    type_: $type,
                },
            )
        };
    }

    pub struct StaticOperatorInfo {
        pub handler: OperatorHandler,
        pub priority: u8,
        pub is_right_associative: bool,
        pub type_: OperatorType,
    }

    pub static BASE_OPERATORS: &[(&str, StaticOperatorInfo)] = &static_sort_pairs([
        op!("+", OperatorType::Infix, ops::add, 6, false),
        op!("-", OperatorType::Infix, ops::sub, 6, false),
        op!("*", OperatorType::Infix, ops::mul, 7, false),
        op!("/", OperatorType::Infix, ops::div, 7, false),
        op!("^", OperatorType::Infix, ops::pow, 8, true),
        // factorial
        op!("!", OperatorType::Postfix, ops::factorial, 10, true),
    ]);

    #[rustfmt::skip]
    pub static BITWISE_OPERATORS: &[(&str, StaticOperatorInfo)] = &static_sort_pairs([
        op!("<<", OperatorType::Infix, ops::bitwise_shift_left, 6, false),
        op!(">>", OperatorType::Infix, ops::bitwise_shift_right, 6, false),
        op!("&", OperatorType::Infix, ops::bitwise_shift_and, 6, false),
        op!("|", OperatorType::Infix, ops::bitwise_shift_or, 6, false),
    ]);
}

pub struct OperatorsCollection {
    flags: features::FeatureFlag,
}

impl OperatorsCollection {
    pub fn new() -> Self {
        Self {
            flags: features::NONE,
        }
    }

    pub fn init(flags: features::FeatureFlag) -> Self {
        let mut c = Self::new();
        c.flags = flags;
        c
    }

    /// Returns only prefix operators
    pub fn get_prefix_operator(&self, name: &str) -> Option<Operator> {
        // currently we have only one prefix operator - unary minus,
        // so perform a simple check
        if name == "-" {
            return Some(Operator::init_prefix("-".into(), 10, ops::sub_pref));
        }
        None
    }

    /// Returns infix or postfix operators
    pub fn get_operator(&self, name: &str) -> Option<Operator> {
        if let Some((name, info)) = static_binary_search(BASE_OPERATORS, name) {
            return Some(Operator::from_static(name, info));
        }

        if self.flags.has(features::BITWISE_OPS)
            && let Some((name, info)) = static_binary_search(BITWISE_OPERATORS, name)
        {
            return Some(Operator::from_static(name, info));
        }

        if name == "%" {
            return Some(Operator::init_postfix("%".into(), 10, ops::percentage));
        }

        None
    }

    // TODO: probably have to be refactored
    pub fn has_operator(&self, name: &str) -> bool {
        if static_binary_search(BASE_OPERATORS, name).is_some() {
            return true;
        }
        if self.flags.has(features::BITWISE_OPS)
            && static_binary_search(BITWISE_OPERATORS, name).is_some()
        {
            return true;
        }
        if name == "-" || name == "%" {
            return true;
        }
        false
    }
}

impl std::fmt::Debug for OperatorsCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OperatorsCollection")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{features, types::Decimal};

    #[test]
    fn test_add_1() {
        let collection = OperatorsCollection::init(features::NONE);

        let op = collection.get_operator("+").unwrap();
        let res = op.calc(
            Operand::Quantity(Quantity::from_str_unwrap("2")),
            Operand::Quantity(Quantity::from_str_unwrap("2")),
        );

        let Ok(OperationResult::Quantity(q)) = res else {
            panic!("error")
        };

        assert_eq!(*q.get_decimal(), Decimal::from_i64(4));
    }
}
