use std::{fmt::Display, rc::Rc};

use crate::{
    constants::Constant,
    errors::CalcError,
    functions::Function,
    operators::Operator,
    quantity::Quantity,
    types::{Decimal, Str},
    unit::{BaseUnit, UnitInfo},
};

/// Operand for function or operator
#[derive(Debug, Clone)]
pub enum Operand {
    Unit(Rc<UnitInfo>),
    Quantity(Quantity),
    // For percentage staff
    Percentage(Decimal),
    None,
}

impl Operand {
    pub fn from_operation(op: Option<Operation>) -> Self {
        match op {
            Some(o) => o.to_operand(),
            None => Self::None,
        }
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Operand::None)
    }

    pub fn to_quantity(&self) -> Option<Quantity> {
        match self {
            Operand::None => None,
            Operand::Unit(ui) => Some(ui.to_quantity()),
            Operand::Quantity(q) => Some(q.clone()),
            Operand::Percentage(d) => Some(Quantity::new(d.clone(), BaseUnit::empty())),
        }
    }

    pub fn to_quantity_res(&self) -> Result<Quantity, CalcError> {
        self.to_quantity()
            .ok_or(CalcError::Static("Operand should be defined"))
    }
}

#[derive(Debug, Clone)]
pub enum OperationResult {
    Quantity(Quantity),
    Percentage(Decimal),
}

impl OperationResult {
    pub fn to_operation(&self) -> Operation {
        match self {
            OperationResult::Quantity(q) => Operation::Quantity { q: q.clone() },
            OperationResult::Percentage(d) => Operation::Percentage(d.clone()),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Operation {
    // e.g. +, -, *...
    Operator { o: Rc<Operator> },
    // e.g. pi, e...
    Constant { c: Constant },
    // e.g. m, s...
    Unit { u: Rc<UnitInfo> },
    // It is decimal + basic unit
    Quantity { q: Quantity },
    // e.g. sin, cos...
    Func { f: Function },

    // Special operations, just for intermediate stage

    // TBD
    Variable(Str),
    // bracket, closed or not
    Bracket { closed: bool },
    // For percentage staff
    Percentage(Decimal),

    // Special thing which can be set once at the beginning of each vector
    AssignVariable,

    // Separator of function
    ArgsSeparator,
}

impl Operation {
    pub fn is_open_bracket(&self) -> bool {
        match self {
            Operation::Bracket { closed } => !closed,
            _ => false,
        }
    }

    pub fn to_operand(&self) -> Operand {
        match self {
            Operation::Unit { u } => Operand::Unit(u.clone()),
            Operation::Quantity { q } => Operand::Quantity(q.clone()),
            Operation::Percentage(d) => Operand::Percentage(d.clone()),
            _ => Operand::None,
        }
    }
}

//
// Formatter logic for Operation
//

pub struct OperationsFormatterOptions {
    pub precision: u8,
    pub separator: Str,
}

struct OperationFormatter<'a>(&'a Operation, &'a OperationsFormatterOptions);
pub struct OperationsDisplayWrapper<'a>(&'a [Operation], &'a OperationsFormatterOptions);

impl<'a> OperationsFormatterOptions {
    pub fn wrap_slice(&'a self, ops: &'a [Operation]) -> OperationsDisplayWrapper<'a> {
        OperationsDisplayWrapper(ops, self)
    }

    pub fn set_sep(&mut self, sep: Str) -> &mut Self {
        self.separator = sep;
        self
    }
}

impl<'a> Display for OperationsDisplayWrapper<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in 0..self.0.len() {
            let o = &self.0[i];
            OperationFormatter(o, self.1).fmt(f)?;

            if i != self.0.len() - 1 {
                f.write_str(self.1.separator.as_str())?
            }
        }

        Ok(())
    }
}

impl<'a> Display for OperationFormatter<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Operation::Operator { o } => f.write_str(o.name().as_str()),
            Operation::Constant { c } => f.write_str(c.name().as_str()),
            Operation::Unit { u } => f.write_str(u.name().as_str()),
            Operation::Quantity { q } => {
                let d: Str = q
                    .get_decimal()
                    .to_string(Some(self.1.precision))
                    .unwrap_or("<error>".into());
                write!(f, "{}{}", d, q.get_base_unit())
            }
            Operation::Func { f: func } => f.write_str(func.name().as_str()),
            Operation::Variable(v) => f.write_str(v.as_str()),
            Operation::Bracket { closed } => {
                if *closed {
                    f.write_str("]")
                } else {
                    f.write_str("[")
                }
            }
            Operation::Percentage(b) => {
                let b = b * 100;
                let d: Str = b
                    .to_string(Some(self.1.precision))
                    .unwrap_or("<error>".into());

                write!(f, "{}%", d)
            }
            Operation::AssignVariable => f.write_str("="),
            Operation::ArgsSeparator => f.write_str(","),
        }
    }
}

pub fn debug_formatter_options() -> OperationsFormatterOptions {
    OperationsFormatterOptions {
        precision: 3,
        separator: " : ".into(),
    }
}
