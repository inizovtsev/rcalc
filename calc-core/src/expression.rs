use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::vec;

use log::{debug, trace, warn};

use crate::functions::FUNCTION_OPERANDS_MAX_COUNT;
use crate::operations::debug_formatter_options;
use crate::{
    context::Context,
    errors::{CalcError, calc_err},
    operations::{Operand, Operation},
    quantity::Quantity,
    types::Str,
};

pub type CalcScope = HashMap<Str, Quantity>;

fn process_operations_list(
    context: Rc<Context>,
    lst: &[Operation],
) -> Result<Vec<Operation>, CalcError> {
    let mut res: Vec<Operation> = vec![];

    let mut prev: Option<&Operation> = None;

    let impl_mul = Operation::Operator {
        o: Rc::new(context.get_implicit_mul()),
    };
    for op_ref in lst {
        let op = op_ref.clone();

        let prev_is_quantity = matches!(prev, Some(Operation::Quantity { .. }));
        let prev_is_variable = matches!(prev, Some(Operation::Variable { .. }));
        let prev_is_closed_bracket = matches!(prev, Some(Operation::Bracket { closed: true }));

        let op_is_variable = matches!(op, Operation::Variable { .. });
        let op_is_constant = matches!(op, Operation::Constant { .. });
        let op_is_unit = matches!(op, Operation::Unit { .. });

        if (prev_is_quantity
            && (op.is_open_bracket() || op_is_constant || op_is_variable || op_is_unit))
            || (prev_is_variable && op_is_variable)
            || (prev_is_closed_bracket && op_is_unit)
        {
            res.push(impl_mul.clone());
        }

        res.push(op);
        prev = Some(op_ref);
    }

    debug!(
        "Operations string is `{}`",
        debug_formatter_options().wrap_slice(&res)
    );
    trace!("process_operations_list result is {:?}", res);

    Ok(res)
}

// Converts operations list to RPN (https://en.wikipedia.org/wiki/Reverse_Polish_notation) format.
fn convert_operations_list_to_rpn(lst: &[Operation]) -> Result<Vec<Operation>, CalcError> {
    let mut res: Vec<Operation> = vec![];
    let mut stack: Vec<Operation> = vec![];

    for op in lst {
        match op {
            Operation::Quantity { .. }
            | Operation::Variable { .. }
            | Operation::Unit { .. }
            | Operation::Percentage { .. }
            | Operation::AssignVariable => {
                res.push(op.clone());
            }
            Operation::Constant { c } => {
                res.push(Operation::Quantity {
                    q: c.get_quantity(),
                });
            }
            Operation::Func { .. } => {
                stack.push(op.clone());
            }
            Operation::ArgsSeparator => {
                while let Some(op) = stack.last() {
                    if op.is_open_bracket() {
                        break;
                    }

                    if let Some(op) = stack.pop() {
                        res.push(op);
                    };
                }
            }
            Operation::Bracket { closed } => {
                if !*closed {
                    stack.push(op.clone());
                } else {
                    loop {
                        let br_opt = stack.pop();
                        if let Some(op) = br_opt {
                            if op.is_open_bracket() {
                                break;
                            }
                            // closed bracket or other operation
                            res.push(op);
                        } else {
                            return calc_err!("Wrong number of brackets in the expression");
                        };
                    }
                    if let Some(Operation::Func { .. }) = stack.last()
                        && let Some(f) = stack.pop()
                    {
                        res.push(f);
                    }
                }
            }
            Operation::Operator { o } => {
                let is_right = o.is_right_associative();
                let o1_priority = o.get_priority();

                loop {
                    let o2_opt = stack.last();
                    if let Some(o2_o) = o2_opt {
                        if o2_o.is_open_bracket() {
                            break;
                        }

                        if let Operation::Operator { o: o2 } = o2_o {
                            let o2_priority = o2.get_priority();

                            if (is_right && o1_priority < o2_priority)
                                || (!is_right && o1_priority <= o2_priority)
                            {
                                if let Some(o) = stack.pop() {
                                    res.push(o);
                                }
                            } else {
                                break;
                            }
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
                stack.push(op.clone());
            }
        }
    }

    trace!("convert_operations_list_to_rpn STACK is {:?}", stack);
    trace!("convert_operations_list_to_rpn RES is {:?}", res);

    while let Some(o) = stack.pop() {
        if matches!(o, Operation::Bracket { .. }) {
            return calc_err!("Wrong number of brackets in the expression");
        }
        res.push(o);
    }

    debug!(
        "RPN string is `{}`",
        debug_formatter_options().wrap_slice(&res)
    );
    trace!("convert_operations_list_to_rpn result is {:?}", res);

    Ok(res)
}

fn calc(rpn: &[Operation], scope: &mut OnceCell<CalcScope>) -> Result<Quantity, CalcError> {
    let mut stack: Vec<Operation> = vec![];

    let mut target_variable: Option<Str> = None;
    let mut operations = rpn;

    let mut rpn_it = rpn.iter();
    if let (Some(Operation::Variable(name)), Some(Operation::AssignVariable)) =
        (rpn_it.next(), rpn_it.next())
    {
        target_variable = Some(name.clone());
        operations = &rpn[2..];
    }

    for op in operations {
        match op {
            Operation::Quantity { .. } | Operation::Unit { .. } => {
                stack.push(op.clone());
            }
            Operation::Variable(s) => {
                if let Some(sc) = scope.get()
                    && let Some(v) = sc.get(s)
                {
                    stack.push(Operation::Quantity { q: v.clone() });
                    continue;
                }

                // Variable should not be here, if it passed then return error
                return calc_err!(str format!(
                    "Unit, Function, Constant or Variable \"{}\" was not found",
                    s
                ));
            }
            Operation::Operator { o } => {
                let mut operand1 = Operand::from_operation(stack.pop());
                let mut operand2 = Operand::None;
                if o.get_operands_num() == 2 {
                    operand2 = Operand::from_operation(stack.pop());
                }

                // We need to swap operands because nature of RPN, so do this trick
                if !operand2.is_none() {
                    (operand1, operand2) = (operand2, operand1);
                }

                let calc_res = o.calc(operand1, operand2);

                trace!("CALC RES of `{:?}` is `{:?}`", o, calc_res);

                stack.push(calc_res?.to_operation());
            }
            Operation::Func { f } => {
                let mut buf: [Operand; _] = [const { Operand::None }; FUNCTION_OPERANDS_MAX_COUNT];

                debug!(
                    "function `{}` is called with stack `{}`",
                    f.name(),
                    debug_formatter_options().wrap_slice(&stack),
                );

                if stack.len() < f.args_num() {
                    return calc_err!(str format!("Function {} takes {} args but only {} were left", f.name(), f.args_num(), stack.len()));
                }

                stack
                    .iter()
                    .skip(stack.len() - f.args_num())
                    .enumerate()
                    .for_each(|(s, e)| {
                        buf[s] = e.to_operand();
                    });

                let calc_res = f.calc(&buf[..f.args_num()]);

                trace!("CALC RES of `{:?}` is `{:?}`", f, calc_res);

                let res = calc_res?;

                stack.truncate(stack.len() - f.args_num());
                stack.push(Operation::Quantity { q: res });
            }
            Operation::AssignVariable => {
                return calc_err!("cannot use assign operator in this case");
            }
            _ => {
                panic!("Wrong operation: {:?}", op);
            }
        };
    }

    if stack.len() != 1 {
        warn!(
            "Stack is too long! Stack: `{}`",
            debug_formatter_options()
                .set_sep("; ".into())
                .wrap_slice(&stack)
        );
        return calc_err!("Stack is too long!");
    }

    let q = match stack.pop() {
        Some(Operation::Quantity { q }) => q,
        Some(Operation::Unit { u }) => u.to_quantity(),
        Some(Operation::Percentage(b)) => Quantity::from_big_decimal(&b),
        _ => return calc_err!("Something is wrong"),
    };

    if let Some(var) = target_variable {
        // init OnceCell
        scope.get_or_init(HashMap::new);
        // It is already initiated but I dont want to use unwrap, so let it be.
        if let Some(sc) = scope.get_mut() {
            sc.insert(var, q.clone());
        }
    }

    Ok(q)
}

pub fn calculate_with_scope(
    context: Rc<Context>,
    lst: &[Operation],
    scope: &mut OnceCell<CalcScope>,
) -> Result<Quantity, CalcError> {
    let op = process_operations_list(context, lst)?;
    let rpn = convert_operations_list_to_rpn(&op)?;
    calc(&rpn, scope)
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::context::Context;
    use crate::features;
    use crate::parser::{OperationsIter, parse_str_multiline_iter};
    use crate::types::Decimal;

    use super::*;

    #[test]
    fn test_calc_1() {
        let ctx = Rc::new(Context::new(features::ALL));

        let ops = parse_str_multiline_iter(ctx.clone(), "2*2").collect();
        println!("ops is {:?}", ops);

        let rpn = convert_operations_list_to_rpn(ops.unwrap().iter().next().unwrap());
        println!("rpn is {:?}", rpn);

        let mut scope = OnceCell::new();
        let res: Result<Quantity, CalcError> = calc(&rpn.unwrap(), &mut scope);
        println!("res is {:?}", res);

        assert_eq!(*res.unwrap().get_decimal(), Decimal::from_i64(4));
    }
}
