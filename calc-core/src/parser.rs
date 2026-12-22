use std::borrow::Borrow;
use std::rc::Rc;

use log::trace;

use crate::{
    context::Context,
    errors::{CalcError, calc_err},
    operations::Operation,
    quantity::Quantity,
    types::{Decimal, Str},
    utils,
};

#[derive(Eq, PartialEq, Debug, Clone, Copy)]
enum CharType {
    Nothing,
    Number,
    String,
    Operator,
    Separator,
    Bracket,
    ExpressionSeparator,
    ArgsSeparator,
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
enum TokenType {
    // This is special case for operations list maker.
    // Should be nether used in logic except couple places.
    Undefined,

    String,
    Number,
    Operator,
    BracketOpened,
    BracketClosed,

    ExpressionSeparator,
    AssignOperator,
    ArgsSeparator,
}

#[derive(Debug)]
struct Token {
    value: Str,
    token_type: TokenType,
}

impl Token {
    fn new(value: Str, token_type: TokenType) -> Token {
        Token { value, token_type }
    }
}

type CharData = (CharType, char);
const EMPTY_CHAR_DATA: CharData = (CharType::Nothing, 0 as char);

struct TokensIter<I>
where
    I: Iterator,
    I::Item: Borrow<char>,
{
    char_iter: I,
    context: Rc<Context>,

    memo: Vec<char>,
    prev_char: CharData,
    current_char: CharData,

    is_comment_block: bool,
}

impl<I> Iterator for TokensIter<I>
where
    I: Iterator,
    I::Item: Borrow<char>,
{
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        let mut is_formatted_number = false;
        let mut is_exponent_number = false;

        // Copy values here to have cleaner code
        let mut prev_ch = self.prev_char;
        let mut cur_ch = self.current_char;
        let mut next_ch = EMPTY_CHAR_DATA;

        trace!(
            "before while - c: {:?}, p: {:?}, n: {:?}",
            cur_ch, prev_ch, next_ch
        );

        while cur_ch != EMPTY_CHAR_DATA {
            if let Some(c) = self.char_iter.next() {
                next_ch = (self.check_char_type(c.borrow()), *c.borrow());
            };

            trace!(
                "after while - c: {:?}, p: {:?}, n: {:?}",
                cur_ch, prev_ch, next_ch
            );

            if self.is_comment_block {
                if self.context.is_newline_char(cur_ch.1) {
                    trace!("Comment block ended");
                    self.is_comment_block = false;
                }

                (prev_ch, cur_ch, next_ch) = (cur_ch, next_ch, EMPTY_CHAR_DATA);

                continue;
            }

            // Allow character formatters like `0x` be threated as numbers
            if cur_ch.0 == CharType::String
                && prev_ch.0 == CharType::Number
                && self.memo.len() == 1
                && self.memo[0] == '0'
                && self.context.is_number_formatter(&cur_ch.1.to_string())
            {
                cur_ch.0 = CharType::Number;
                is_formatted_number = true;
            } else if cur_ch.0 == CharType::String && is_formatted_number {
                cur_ch.0 = CharType::Number;
            }

            // Check for exponent numbers
            if cur_ch.0 == CharType::String
                && prev_ch.0 == CharType::Number
                && self.context.is_exponent_char(cur_ch.1)
                && (next_ch.0 == CharType::Number || next_ch.1 == '+' || next_ch.1 == '-')
            {
                cur_ch.0 = CharType::Number;
                is_exponent_number = true;
            } else if is_exponent_number
                && self.context.is_exponent_char(prev_ch.1)
                && (cur_ch.1 == '+' || cur_ch.1 == '-')
            {
                cur_ch.0 = CharType::Number;
            };

            if cur_ch.0 != CharType::Bracket
                && (cur_ch.0 == prev_ch.0
                    || prev_ch.0 == CharType::Nothing
                    || (prev_ch.0 == CharType::String && cur_ch.0 == CharType::Number))
            {
                trace!("Adding to memo {:?} type is {:?}", cur_ch.1, cur_ch.0);
                self.memo.push(cur_ch.1)
            } else {
                let mut val = self.memo.iter().collect::<String>();
                val = val.trim_matches(' ').to_string();

                trace!("Memo is {:?}, Val is {}", &self.memo, &val);

                self.memo.clear();
                self.memo.push(cur_ch.1);

                if !val.is_empty() {
                    self.prev_char = cur_ch;
                    self.current_char = next_ch;

                    if self.context.is_comment_line_start(&val) {
                        trace!("Found comment line");

                        if !self.context.is_newline_char(cur_ch.1) {
                            trace!("Set comment block");

                            self.is_comment_block = true;
                        }

                        (prev_ch, cur_ch, next_ch) = (cur_ch, next_ch, EMPTY_CHAR_DATA);

                        self.memo.clear();
                        continue;
                    } else {
                        trace!("Token is added");
                        return Some(Token::new(Str::from_str(&val), self.get_token_type(&val)));
                    }
                }

                is_exponent_number = false;
                is_formatted_number = false;
            }

            (prev_ch, cur_ch, next_ch) = (cur_ch, next_ch, EMPTY_CHAR_DATA);
        }

        let mut val = self.memo.iter().collect::<String>();
        self.memo.clear();
        val = val.trim_matches(' ').to_string();
        if !val.is_empty() && !self.is_comment_block && !self.context.is_comment_line_start(&val) {
            self.prev_char = cur_ch;
            self.current_char = next_ch;
            return Some(Token::new(Str::from_str(&val), self.get_token_type(&val)));
        }

        None
    }
}

impl<I> TokensIter<I>
where
    I: Iterator,
    I::Item: Borrow<char>,
{
    fn new(char_iter: I, context: Rc<Context>) -> TokensIter<I> {
        let mut ti = TokensIter {
            char_iter,
            context,
            prev_char: EMPTY_CHAR_DATA,
            current_char: EMPTY_CHAR_DATA,
            memo: Default::default(),
            is_comment_block: false,
        };

        if let Some(c) = ti.char_iter.next() {
            ti.current_char = (ti.check_char_type(c.borrow()), *c.borrow());
        };

        ti
    }

    fn check_char_type(&self, c: &char) -> CharType {
        // zero allocation way for making &str from char
        // see https://www.reddit.com/r/rust/comments/eanwkm/how_to_create_a_str_from_char/
        let mut str_buf = [0u8; 4];
        let s = c.encode_utf8(&mut str_buf);

        if self.context.is_number(s) || self.context.is_decimal_delimiter(s) {
            CharType::Number
        } else if self.context.is_operator_char(s) || s == "=" {
            CharType::Operator
        } else if self.context.is_bracket(s) {
            CharType::Bracket
        } else if s == " " {
            CharType::Separator
        } else if self.context.is_expressions_separator(s) {
            CharType::ExpressionSeparator
        } else if self.context.is_args_separator(s) {
            CharType::ArgsSeparator
        } else {
            CharType::String
        }
    }

    fn get_token_type(&self, s: &str) -> TokenType {
        let mut token_type = TokenType::String;
        if self.context.is_number(s) {
            token_type = TokenType::Number;
        } else if self.context.is_operator(s) {
            token_type = TokenType::Operator;
        } else if self.context.is_assign_operator(s) {
            token_type = TokenType::AssignOperator
        } else if self.context.is_expressions_separator(s) {
            token_type = TokenType::ExpressionSeparator
        } else if self.context.is_args_separator(s) {
            token_type = TokenType::ArgsSeparator
        } else if self.context.is_bracket(s) {
            if self.context.is_close_bracket(s) {
                token_type = TokenType::BracketClosed;
            } else {
                token_type = TokenType::BracketOpened
            }
        }

        token_type
    }
}

pub trait OperationsIter {
    fn next_iter(&mut self) -> Option<impl Iterator<Item = Result<Operation, CalcError>>>;

    #[cfg(test)]
    fn collect(&mut self) -> Result<Vec<Vec<Operation>>, CalcError> {
        let mut buf = vec![];
        while let Some(it) = self.next_iter() {
            let mut line = vec![];
            for op in it {
                line.push(op?);
            }
            buf.push(line);
        }
        Ok(buf)
    }
}

struct OperationsIterImpl<I>
where
    I: Iterator<Item = Token>,
{
    tokens_iter: I,
    context: Rc<Context>,

    done: bool,
}

impl<I> OperationsIterImpl<I>
where
    I: Iterator<Item = Token>,
{
    fn new(tokens_iter: I, context: Rc<Context>) -> Self {
        OperationsIterImpl::<I> {
            tokens_iter,
            context,
            done: false,
        }
    }

    fn next_iter(&mut self) -> Option<OperationsSubIterImpl<'_, I>> {
        if self.done {
            return None;
        }

        let ctx = self.context.clone();
        Some(OperationsSubIterImpl::<'_, I> {
            parent: self,
            context: ctx,
            prev_token_type: None,
            prev_op_is_postfix: None,
            prev_variable_name: None,
            num: 0,
        })
    }
}

impl<I> OperationsIter for OperationsIterImpl<I>
where
    I: Iterator<Item = Token>,
{
    fn next_iter(&mut self) -> Option<impl Iterator<Item = Result<Operation, CalcError>>> {
        self.next_iter()
    }
}

struct OperationsSubIterImpl<'a, I>
where
    I: Iterator<Item = Token>,
{
    parent: &'a mut OperationsIterImpl<I>,
    context: Rc<Context>,

    prev_token_type: Option<TokenType>,
    prev_op_is_postfix: Option<bool>,
    prev_variable_name: Option<Str>,
    num: usize,
}

impl<'a, I> Iterator for OperationsSubIterImpl<'a, I>
where
    I: Iterator<Item = Token>,
{
    type Item = Result<Operation, CalcError>;

    fn next(&mut self) -> Option<Self::Item> {
        let res: Operation;

        let Some(t) = self.parent.tokens_iter.next() else {
            self.parent.done = true;
            return None;
        };

        let mut new_variable_name: Option<Str> = None;
        let mut new_op_is_postfix: Option<bool> = None;

        match t.token_type {
            TokenType::String => {
                if let Some(c) = self.context.get_constant(&t.value) {
                    res = Operation::Constant { c };
                } else if let Some(u) = self.context.get_unit_info_by_name(&t.value) {
                    res = Operation::Unit { u };
                } else if let Some(f) = self.context.get_function_by_name(&t.value) {
                    res = Operation::Func { f };
                } else if let Some(i) = utils::convert_formatted_str_to_number(&t.value) {
                    // This is hex/oct/bin formatted number, store it
                    res = Operation::Quantity {
                        q: Quantity::from_i64(i).ok()?,
                    };
                } else if let Ok(f) = Decimal::from_str_exp(&t.value) {
                    // This is exponent number, store it
                    res = Operation::Quantity {
                        q: Quantity::from_big_decimal_move(f),
                    };
                } else {
                    new_variable_name = Some(t.value.clone());
                    res = Operation::Variable(t.value.clone());
                }
            }
            TokenType::Number => {
                let n = Quantity::from_str_unwrap(&t.value);
                res = Operation::Quantity { q: n };
            }
            TokenType::Operator => {
                let prev_type = self.prev_token_type.unwrap_or(TokenType::Undefined);
                let prev_op_is_postfix = self.prev_op_is_postfix.unwrap_or(false);

                if prev_type == TokenType::Undefined
                    || prev_type == TokenType::BracketOpened
                    || prev_type == TokenType::ArgsSeparator
                    || (prev_type == TokenType::Operator && !prev_op_is_postfix)
                {
                    // search for prefix operators
                    let op_opt = self.context.get_prefix_operator(&t.value);

                    if let Some(op) = op_opt {
                        new_op_is_postfix = Some(op.is_postfix());
                        res = Operation::Operator { o: Rc::new(op) };
                    } else {
                        return Some(
                            calc_err!(str format!("Prefix operator {} was not found", t.value)),
                        );
                    }
                } else {
                    // infix and postfix operators
                    let op_opt = self.context.get_operator_by_name(&t.value);

                    if let Some(op) = op_opt {
                        if op.is_prefix() {
                            return Some(
                                calc_err!(str format!("Prefix operator {} is not allowed here", t.value)),
                            );
                        }
                        new_op_is_postfix = Some(op.is_postfix());
                        res = Operation::Operator { o: Rc::new(op) };
                    } else {
                        return Some(calc_err!(str format!("Operator {} was not found", t.value)));
                    }
                }
            }
            TokenType::BracketOpened => {
                res = Operation::Bracket { closed: false };
            }
            TokenType::BracketClosed => {
                res = Operation::Bracket { closed: true };
            }
            TokenType::ExpressionSeparator => {
                return None;
            }
            TokenType::AssignOperator => {
                // Check line have just 1 value of type Variable
                if self.num != 1 {
                    return Some(calc_err!(
                        "Wrong usage of `=` operation, it has multiple elements before"
                    ));
                }
                res = Operation::AssignVariable;
            }
            TokenType::ArgsSeparator => {
                res = Operation::ArgsSeparator;
            }
            TokenType::Undefined => {
                return Some(calc_err!(str format!("Token type is unknown for `{}`", t.value)));
            }
        }

        self.prev_op_is_postfix = new_op_is_postfix;
        self.prev_variable_name = new_variable_name;
        self.prev_token_type = Some(t.token_type);
        self.num += 1;

        Some(Ok(res))
    }
}

pub fn parse_str_multiline_iter(context: Rc<Context>, s: &str) -> impl OperationsIter {
    let tokens = TokensIter::new(s.chars(), context.clone());
    OperationsIterImpl::new(tokens, context.clone())
}

#[cfg(test)]
mod tests {
    use log::debug;

    use crate::features;

    use super::*;

    fn get_tokens_from_string(s: &str) -> Vec<Token> {
        TokensIter::new(s.chars(), Rc::new(Context::new(features::NONE))).collect::<Vec<Token>>()
    }

    #[test]
    fn test_get_tokens_1() {
        let t = get_tokens_from_string("2+2");
        debug!("tokens are {:?}", &t);
        assert_eq!(t.len(), 3);
    }

    #[test]
    fn test_get_tokens_2() {
        let t = get_tokens_from_string("42 - ( .2+0.2)");
        debug!("tokens are {:?}", &t);
        assert_eq!(t.len(), 7);

        assert_eq!(t[2].token_type, TokenType::BracketOpened);
    }

    #[test]
    fn test_operations_list_maker_1() {
        let ctx = Rc::new(Context::new(features::NONE));
        let data = "2+2".chars();
        let tl = TokensIter::new(data, ctx.clone()).collect::<Vec<Token>>();
        debug!("tokens are {:?}", &tl);

        let mut ops = OperationsIterImpl::new(tl.into_iter(), ctx.clone());
        let lst = ops.collect().unwrap();
        let op_res = lst.first();
        match op_res {
            Some(op_l) => {
                debug!("operations list is {:?}", op_l);
                assert_eq!(op_l.len(), 3);
            }
            None => {
                panic!("error is raised")
            }
        }
    }

    #[test]
    fn test_operation_list_generators() {
        let ctx = Rc::new(Context::new(features::NONE));
        let data = "a=2;a+a".chars();
        let tl = TokensIter::new(data, ctx.clone());

        let mut c = vec![];

        let mut op_iter = OperationsIterImpl::new(tl, ctx);
        while let Some(it) = op_iter.next_iter() {
            for op in it {
                println!("{:?}", op);
                c.push(op);
            }
        }

        assert_eq!(c.len(), 6);
    }
}
