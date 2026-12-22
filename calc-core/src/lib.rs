use std::cell::OnceCell;
use std::rc::Rc;

use log::debug;

mod constants;
mod context;
mod errors;
mod expression;
pub mod features;
mod functions;
mod operations;
mod operators;
mod parser;
mod quantity;
mod unit;
mod utils;

mod types;

pub use errors::CalcError;
pub use utils::DEFAULT_PRECISION;

use crate::{errors::calc_err, operations::Operation, parser::OperationsIter, quantity::Quantity};

pub fn calc(s: &str, decimals: u8, auto_conversation: bool) -> Result<String, CalcError> {
    let mut c = Calc::new(features::ALL);
    c.set_auto_conversation(auto_conversation)
        .set_decimals(decimals);
    c.calc_str(s)
}

pub struct CalcSession<'a> {
    calc: &'a Calc,
    scope: OnceCell<expression::CalcScope>,
}

impl<'a> CalcSession<'a> {
    pub fn calc_str(&mut self, s: &str) -> Result<String, CalcError> {
        let s = s.trim();
        if s.is_empty() {
            return calc_err!("Expression is empty");
        }

        let mut ops_iter = parser::parse_str_multiline_iter(self.calc.ctx.clone(), s);

        let mut q: Quantity = Quantity::from_i64(0)?;
        let mut buf = vec![];
        let mut to_op: Option<&[Operation]> = None;

        while let Some(it) = ops_iter.next_iter() {
            buf.clear();
            for op in it {
                buf.push(op?);
            }

            let mut ops: &[Operation] = &buf;
            (ops, to_op) = self.calc.split_operations(ops);

            q = expression::calculate_with_scope(self.calc.ctx.clone(), ops, &mut self.scope)?;
        }

        let mut to_str = "".to_owned();
        if let Some(to_op) = to_op {
            if to_op.len() == 1 {
                // handle formatted conversations
                if let Some(Operation::Variable(v)) = to_op.first() {
                    match v.to_lowercase().as_ref() {
                        "hex" => {
                            return Ok(format!("{:#X}", q.decimal_to_i64()?));
                        }
                        "oct" => {
                            return Ok(format!("{:#o}", q.decimal_to_i64()?));
                        }
                        "bin" => {
                            return Ok(format!("{:#b}", q.decimal_to_i64()?));
                        }
                        _ => {}
                    }
                }

                // handle units with custom unapply functionality.
                if let Some(Operation::Unit { u }) = to_op.first() {
                    q = u.un_apply_from_quantity(&q);
                };
            } else {
                let to_q = expression::calculate_with_scope(
                    self.calc.ctx.clone(),
                    to_op,
                    &mut self.scope,
                )?;

                q = q / to_q;
            }

            let fmt_opts = operations::OperationsFormatterOptions {
                precision: self.calc.decimals,
                separator: "".into(),
            };
            to_str = format!(" {}", fmt_opts.wrap_slice(to_op));
        }

        let formatted_result = self.calc.format_quantity(&q)?;

        Ok(format!("{}{}", formatted_result, to_str))
    }
}

pub struct Calc {
    ctx: Rc<context::Context>,
    decimals: u8,
    auto_conversation: bool,
}

impl Calc {
    pub fn new(flags: features::FeatureFlag) -> Self {
        Calc {
            ctx: Rc::new(context::Context::new(flags)),
            decimals: DEFAULT_PRECISION,
            auto_conversation: false,
        }
    }

    pub fn set_decimals(&mut self, decimals: u8) -> &mut Self {
        self.decimals = decimals;
        self
    }
    pub fn set_auto_conversation(&mut self, auto_conversation: bool) -> &mut Self {
        self.auto_conversation = auto_conversation;
        self
    }

    pub fn reset_flags(&mut self, flags: features::FeatureFlag) {
        self.ctx = Rc::new(context::Context::new(flags));
    }

    fn split_operations<'a>(
        &self,
        op: &'a [Operation],
    ) -> (&'a [Operation], Option<&'a [Operation]>) {
        // Handle conversations using `to` keyword
        for i in (0..op.len()).rev() {
            // find the `to` keyword and split operations on two lists
            if let Operation::Variable(n) = &op[i]
                && n.to_lowercase() == "to"
            {
                debug!("`to` keyword is found, splitting operations list...");
                let to_op = Some(&op[i + 1..]);
                let new_op = &op[0..i];

                return (new_op, to_op);
            }
        }
        (op, None)
    }

    fn format_quantity(&self, q: &quantity::Quantity) -> Result<String, CalcError> {
        let mut d = q.get_decimal().clone();

        let unit_str;
        let base_unit = q.get_base_unit();

        if self.auto_conversation {
            match self.ctx.guess_unit(q.clone()) {
                Some((value, name)) => {
                    d = value.get_decimal().clone();
                    unit_str = " ".to_owned() + &name;
                }
                None => unit_str = base_unit.to_string(),
            };
        } else {
            unit_str = base_unit.to_string()
        }

        let d_str = d.to_string(Some(self.decimals))?;
        Ok(format!("{}{}", d_str, unit_str))
    }

    pub fn new_session(&self) -> CalcSession<'_> {
        CalcSession {
            calc: self,
            scope: OnceCell::new(),
        }
    }

    pub fn calc_str(&self, s: &str) -> Result<String, CalcError> {
        let mut session = self.new_session();
        session.calc_str(s)
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::OperationsIter;
    use crate::parser::parse_str_multiline_iter;

    use super::*;

    fn check_err(exp: &str, res: &str) {
        assert_eq!(
            calc(exp, utils::DEFAULT_PRECISION, false),
            Err(CalcError::Str(res.to_string()))
        );
    }

    fn check_ok_pres(exp: &str, res: &str, pres: u8) {
        assert_eq!(calc(exp, pres, false), Ok(res.to_string()));
    }

    fn check_ok(exp: &str, res: &str) {
        check_ok_pres(exp, res, utils::DEFAULT_PRECISION);
    }

    fn check_ok_auto_conv(exp: &str, res: &str) {
        assert_eq!(
            calc(exp, utils::DEFAULT_PRECISION, true),
            Ok(res.to_string())
        );
    }

    #[test]
    fn test_calc_multiple() {
        check_ok("2*2", "4");
        check_ok_pres("2 + 2*(2+2)", "10", 10);
        check_ok_pres("1/3", "0.3333333", 7);
        check_ok_pres("1/4", "0.2", 1);
        check_ok_pres("1/4", "0.25", 10);

        check_ok_pres("2*pi", "6.283", 3);
        check_ok_pres("24 / 1.7", "14.1", 1);
        check_ok_pres("123/4444", "0.028", 3);

        check_ok("2m/s", "2[m / s]");
        check_ok("(2)g", "0.002[kg]");
        check_ok_pres("2pi", "6.28", 2);

        check_ok("2^3", "8");
        check_ok("(2m)^3", "8[m^3]");

        check_ok_auto_conv("A*V", "1 W");
        check_ok_auto_conv(".1A*.1V", "10 mW");
        check_ok_auto_conv("dm*dm*dm", "1 l");
        check_ok_auto_conv("0.7dm^3", "7 dl");

        check_err(
            "1 wtf",
            "Unit, Function, Constant or Variable \"wtf\" was not found",
        );

        check_ok("1m^3 to l", "1000 l");
        check_ok("0 degC to degF", "32 degF");
        check_ok("97.7 degF to degC", "36.5 degC");

        check_ok("42e5", "4200000");
        check_ok("42e-5", "0.00042");
        check_ok("42E+5", "4200000");
        check_ok("1e3l", "1[m^3]");
    }

    #[test]
    fn test_bitwise_operations() {
        check_ok("0b1 << 1 to bin", "0b10");
        check_ok("0b100 >> 2 to bin", "0b1");
        check_ok("0b0101 & 0b1011 to bin", "0b1");
        check_ok("0b0101 | 0b1001 to bin", "0b1101");
        check_ok("0xff-1", "254");
    }

    #[test]
    fn test_percentage_operations() {
        check_ok("42 + 10%", "46.2");
        check_ok("42 - 10%", "37.8");
        check_ok("42 * 10%", "4.2");
        check_ok("42 / 10%", "420");
        check_ok("42 + 10% - 20%", "36.96");
    }

    #[test]
    fn test_check_output_format() {
        check_ok("1e-90", "1.00000000000E-90");
    }

    #[test]
    fn test_non_latin_input() {
        check_err(
            "км",
            "Unit, Function, Constant or Variable \"км\" was not found",
        );
    }

    #[test]
    fn test_multiline() {
        check_ok("power=800W; time=3min; power*time to kWh", "0.04 kWh");
        check_ok("power=800W\n time=3min\n power*time to kWh", "0.04 kWh");

        // check for windows newline notation
        check_ok("power=800W\r\n time=3min\r\n power*time to kWh", "0.04 kWh");
    }

    #[test]
    fn test_unit_synonym() {
        check_ok("1 foot to inch", "12 in");
    }

    #[test]
    fn test_operation_list_generators() {
        let ctx = Rc::new(context::Context::new(features::NONE));
        let s = "a=2;a+a";

        let mut ops_iter = parse_str_multiline_iter(ctx.clone(), s);

        let mut c = vec![];

        while let Some(it) = ops_iter.next_iter() {
            c.clear();
            for op in it {
                println!("{:?}", op);
                c.push(op.unwrap());
            }
            println!("{:?}", c);
            assert_eq!(c.len(), 3);
        }
    }

    #[test]
    fn test_functions() {
        check_ok("gcd(42, 56)", "14");
        check_err("gcd(42, -56)", "Cannot convert decimal to unsigned integer");
        check_err("gcd(42m, 56)", "Unit should not be defined");
        check_ok("lcm(42, 56)", "168");
        check_ok("abs(-42)", "42");
    }

    #[test]
    fn test_comments() {
        check_err("# nothing", "Stack is too long!");
        check_ok("2 + 2 # foobar", "4");
        check_ok("# header\n 2*2", "4");
        check_ok("# foo bar\n 2*2", "4");
        check_ok("#header\n 2*2", "4");
    }

    #[test]
    fn test_units_reassign() {
        // TODO: we probably need to handle it more gently, like create variable with that name.
        check_err("dm = 10", "cannot use assign operator in this case");
    }

    #[test]
    #[ignore]
    fn test_todo() {
        // Add here failing tests for future fix
    }
}
