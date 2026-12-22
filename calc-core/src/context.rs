use std::rc::Rc;

use crate::{
    constants::{Constant, ConstantsCollection},
    features,
    functions::{Function, FunctionsCollection},
    operators::{Operator, OperatorsCollection},
    quantity::Quantity,
    unit::{UnitInfo, UnitsCollection},
    utils::is_number,
};

pub struct Context {
    operators: OperatorsCollection,
    constants: ConstantsCollection,
    units: UnitsCollection,
    functions: FunctionsCollection,
}

impl Context {
    pub fn new(flags: features::FeatureFlag) -> Context {
        Context {
            operators: OperatorsCollection::init(flags),
            constants: ConstantsCollection::new(),
            units: UnitsCollection::init(flags),
            functions: FunctionsCollection::init(flags),
        }
    }

    pub fn is_number(&self, s: &str) -> bool {
        is_number(s)
    }

    pub fn is_number_formatter(&self, s: &str) -> bool {
        let s = s.to_lowercase();
        matches!(s.as_str(), "x" | "b" | "o")
    }

    pub fn is_exponent_char(&self, c: char) -> bool {
        // TODO: add feature flag for parsing exponent numbers?
        c == 'E' || c == 'e'
    }

    pub fn is_decimal_delimiter(&self, s: &str) -> bool {
        s == "."
    }

    pub fn is_operator_char(&self, s: &str) -> bool {
        matches!(
            s,
            "+" | "-" | "*" | "/" | "^" | "<" | ">" | "!" | "&" | "|" | "%"
        )
    }

    pub fn is_operator(&self, s: &str) -> bool {
        self.operators.has_operator(s)
    }

    pub fn is_expressions_separator(&self, s: &str) -> bool {
        s.starts_with(";") || s.starts_with("\n") || s.starts_with("\r")
    }

    pub fn is_assign_operator(&self, s: &str) -> bool {
        s == "="
    }

    pub fn is_comment_line_start(&self, s: &str) -> bool {
        s.starts_with("#")
    }

    #[inline]
    pub fn is_newline_char(&self, c: char) -> bool {
        c == '\n' || c == '\r'
    }

    pub fn get_prefix_operator(&self, name: &str) -> Option<Operator> {
        self.operators.get_prefix_operator(name)
    }

    pub fn get_operator_by_name(&self, name: &str) -> Option<Operator> {
        self.operators.get_operator(name)
    }

    pub fn get_implicit_mul(&self) -> Operator {
        Operator::construct_implicit_multiplication()
    }

    pub fn get_constant(&self, name: &str) -> Option<Constant> {
        self.constants.get_constant(name)
    }

    pub fn get_unit_info_by_name(&self, name: &str) -> Option<Rc<UnitInfo>> {
        self.units.get_unit_info_by_name(name)
    }

    pub fn guess_unit(&self, q: Quantity) -> Option<(Quantity, String)> {
        self.units.guess_unit(q)
    }

    pub fn get_function_by_name(&self, name: &str) -> Option<Function> {
        self.functions.get_by_name(name)
    }

    pub fn is_bracket(&self, s: &str) -> bool {
        matches!(s, "(" | "[") || self.is_close_bracket(s)
    }

    pub fn is_close_bracket(&self, s: &str) -> bool {
        matches!(s, ")" | "]")
    }

    pub fn is_args_separator(&self, s: &str) -> bool {
        s == ","
    }
}

impl std::fmt::Debug for Context {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Context").finish_non_exhaustive()
    }
}
