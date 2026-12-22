use crate::{
    calc_err, errors::CalcError, features, operations::Operand, quantity::Quantity, types::Str,
    utils::static_binary_search,
};

pub const FUNCTION_OPERANDS_MAX_COUNT: usize = 3;

fn get_first_quantity(o: &[Operand]) -> Result<Quantity, CalcError> {
    let op = o.first().ok_or("Wrong number of arguments")?;
    op.to_quantity_res()
}

#[derive(Clone)]
enum FnHandler {
    OneQ(fn(&Quantity) -> Result<Quantity, CalcError>),
    OneF64(fn(f64) -> Result<f64, CalcError>),
    MultiArgs(usize, fn(&[Operand]) -> Result<Quantity, CalcError>),
}

impl FnHandler {
    fn calc(&self, o: &[Operand]) -> Result<Quantity, CalcError> {
        match self {
            FnHandler::MultiArgs(s, f) => {
                assert!(*s <= FUNCTION_OPERANDS_MAX_COUNT);
                f(o)
            }
            FnHandler::OneQ(f) => f(&get_first_quantity(o)?),
            FnHandler::OneF64(f) => {
                let q = get_first_quantity(o)?;

                // Should not have a unit
                if !q.has_empty_unit() {
                    return calc_err!("Function argument should have no unit");
                }

                Quantity::from_f64(f(q.decimal_to_f64()?)?)
            }
        }
    }
}

#[derive(Clone)]
pub struct Function {
    name: Str,
    handler: FnHandler,
}

impl std::fmt::Debug for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Function")
            .field("name", &self.name)
            .finish()
    }
}

impl Function {
    fn new(name: Str, handler: FnHandler) -> Self {
        Function { name, handler }
    }

    pub fn name(&self) -> Str {
        self.name.clone()
    }

    pub fn args_num(&self) -> usize {
        match self.handler {
            FnHandler::MultiArgs(n, _) => n,
            FnHandler::OneQ(_) | FnHandler::OneF64(_) => 1,
        }
    }

    pub fn calc(&self, q: &[Operand]) -> Result<Quantity, CalcError> {
        self.handler.calc(q)
    }
}

mod math {
    /// Implementation of Greatest common divisor logic.
    /// See <https://en.wikipedia.org/wiki/Binary_GCD_algorithm>.
    /// The logic below is taken from wiki page.
    pub fn gcd(mut u: u64, mut v: u64) -> u64 {
        // Base cases: gcd(n, 0) = gcd(0, n) = n
        if u == 0 {
            return v;
        } else if v == 0 {
            return u;
        }

        // Using identities 2 and 3:
        // gcd(2ⁱ u, 2ʲ v) = 2ᵏ gcd(u, v) with u, v odd and k = min(i, j)
        // 2ᵏ is the greatest power of two that divides both 2ⁱ u and 2ʲ v
        let i = u.trailing_zeros();
        u >>= i;
        let j = v.trailing_zeros();
        v >>= j;
        let k = i.min(j);

        loop {
            // u and v are odd at the start of the loop
            debug_assert!(u % 2 == 1, "u = {} should be odd", u);
            debug_assert!(v % 2 == 1, "v = {} should be odd", v);

            // Swap if necessary so u ≤ v
            if u > v {
                (u, v) = (v, u);
            }

            // Identity 4: gcd(u, v) = gcd(u, v-u) as u ≤ v and u, v are both odd
            v -= u;
            // v is now even

            if v == 0 {
                // Identity 1: gcd(u, 0) = u
                // The shift by k is necessary to add back the 2ᵏ factor that was removed before the loop
                return u << k;
            }

            // Identity 3: gcd(u, 2ʲ v) = gcd(u, v) as u is odd
            v >>= v.trailing_zeros();
        }
    }

    // Least common multiple.
    // See <https://en.wikipedia.org/wiki/Least_common_multiple>.
    pub fn lcm(u: u64, v: u64) -> u64 {
        u * (v / gcd(u, v))
    }
}

mod funcs {
    use crate::{
        errors::{CalcError, calc_err},
        operations::Operand,
        quantity::Quantity,
    };

    use super::math;

    fn ensure_no_unit(q: &Quantity) -> Result<(), CalcError> {
        if !q.has_empty_unit() {
            return calc_err!("Function argument should have no unit");
        }
        Ok(())
    }
    fn correct_trigonometric_f_res(v: f64) -> f64 {
        // since we use native implementation of trigonometric functions
        // precision is not quite well and `sin pi` does not equal zero,
        // so return zero in such cases
        if v.abs() < 1e-15 {
            return 0.;
        }
        v
    }

    pub fn sin(n: f64) -> Result<f64, CalcError> {
        let v = n.sin();
        Ok(correct_trigonometric_f_res(v))
    }

    pub fn cos(n: f64) -> Result<f64, CalcError> {
        let v = n.cos();
        Ok(correct_trigonometric_f_res(v))
    }

    pub fn asin(n: f64) -> Result<f64, CalcError> {
        let v = n.asin();
        Ok(correct_trigonometric_f_res(v))
    }

    pub fn acos(n: f64) -> Result<f64, CalcError> {
        let v = n.acos();
        Ok(correct_trigonometric_f_res(v))
    }

    pub fn tan(n: f64) -> Result<f64, CalcError> {
        let v = n.tan();
        Ok(correct_trigonometric_f_res(v))
    }

    pub fn atan(n: f64) -> Result<f64, CalcError> {
        let v = n.atan();
        Ok(correct_trigonometric_f_res(v))
    }

    pub fn ln(q: &Quantity) -> Result<Quantity, CalcError> {
        ensure_no_unit(q)?;

        let v = q.decimal_to_f64()?.ln();
        Quantity::from_f64(v)
    }

    pub fn log10(q: &Quantity) -> Result<Quantity, CalcError> {
        ensure_no_unit(q)?;

        let v = q.decimal_to_f64()?.log10();
        Quantity::from_f64(v)
    }

    pub fn log2(q: &Quantity) -> Result<Quantity, CalcError> {
        ensure_no_unit(q)?;

        let v = q.decimal_to_f64()?.log2();
        Quantity::from_f64(v)
    }

    /// Implementation of Greatest common divisor logic.
    pub fn gcd(q: &[Operand]) -> Result<Quantity, CalcError> {
        let u = q[0].to_quantity_res()?.ensure_no_unit()?.decimal_to_u64()?;
        let v = q[1].to_quantity_res()?.ensure_no_unit()?.decimal_to_u64()?;

        Quantity::from_u64(math::gcd(u, v))
    }

    /// Implementation of Least common multiple logic.
    pub fn lcm(q: &[Operand]) -> Result<Quantity, CalcError> {
        let u = q[0].to_quantity_res()?.ensure_no_unit()?.decimal_to_u64()?;
        let v = q[1].to_quantity_res()?.ensure_no_unit()?.decimal_to_u64()?;

        Quantity::from_u64(math::lcm(u, v))
    }

    pub fn abs(q: &[Operand]) -> Result<Quantity, CalcError> {
        let u = q[0]
            .to_quantity_res()?
            .ensure_no_unit()?
            .get_decimal()
            .abs();
        Ok(Quantity::from_big_decimal(&u))
    }
}

mod static_data {
    use crate::utils::static_sort_pairs;

    use super::FnHandler::{self, MultiArgs as M, OneF64 as F64, OneQ as Q};
    use super::funcs;

    pub enum Type {
        GeneralMath,
        Logarithmic,
        Trigonometric,
    }

    pub static FUNCTIONS: &[(&str, (Type, FnHandler)); 12] = &static_sort_pairs([
        ("sin", (Type::Trigonometric, F64(funcs::sin))),
        ("cos", (Type::Trigonometric, F64(funcs::cos))),
        ("tan", (Type::Trigonometric, F64(funcs::tan))),
        ("asin", (Type::Trigonometric, F64(funcs::asin))),
        ("acos", (Type::Trigonometric, F64(funcs::acos))),
        ("atan", (Type::Trigonometric, F64(funcs::atan))),
        ("ln", (Type::Logarithmic, Q(funcs::ln))),
        ("log10", (Type::Logarithmic, Q(funcs::log10))),
        ("log2", (Type::Logarithmic, Q(funcs::log2))),
        ("gcd", (Type::GeneralMath, M(2, funcs::gcd))),
        ("lcm", (Type::GeneralMath, M(2, funcs::lcm))),
        ("abs", (Type::GeneralMath, M(1, funcs::abs))),
    ]);
}

pub struct FunctionsCollection {
    flags: features::FeatureFlag,
}

impl FunctionsCollection {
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

    pub fn get_by_name(&self, name: &str) -> Option<Function> {
        let (name, (type_, handler)) = static_binary_search(static_data::FUNCTIONS, name)?;

        if matches!(type_, static_data::Type::Trigonometric)
            && !self.flags.has(features::TRIGONOMETRIC_FUNCTIONS)
        {
            return None;
        }

        Some(Function::new(name.into(), handler.clone()))
    }
}

impl std::fmt::Debug for FunctionsCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FunctionsCollection")
            .finish_non_exhaustive()
    }
}
