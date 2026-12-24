// SPDX-FileCopyrightText: 2026 Reion Wong <reionwong@gmail.com>
// SPDX-License-Identifier: BSD-3-Clause
use crate::decimal::Decimal;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Empty,
    Syntax,
    DivisionByZero,
    Overflow,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Failure {
    pub error: Error,
    pub position: usize,
}
type Eval<T> = Result<T, Failure>;
fn fail(error: Error, position: usize) -> Failure {
    Failure { error, position }
}
#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Number(Decimal),
    Ans,
    Plus,
    Minus,
    Times,
    Divide,
    Percent,
    End,
}
#[derive(Clone, Debug)]
struct Token {
    kind: Kind,
    position: usize,
}
fn tokenize(text: &str) -> Eval<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let start = i;
        let c = text.as_bytes()[i];
        if c == b' ' || c == b'\t' {
            i += 1;
            continue;
        }
        let kind = if c.is_ascii_digit() || c == b'.' {
            let mut point = false;
            while i < text.len() {
                match text.as_bytes()[i] {
                    b'0'..=b'9' => {}
                    b'.' if !point => point = true,
                    _ => break,
                }
                i += 1;
            }
            Kind::Number(Decimal::parse(&text[start..i]).ok_or(fail(Error::Syntax, start))?)
        } else if text[i..].starts_with("ans") {
            i += 3;
            Kind::Ans
        } else {
            let c = text[i..].chars().next().unwrap();
            i += c.len_utf8();
            match c {
                '+' => Kind::Plus,
                '-' | '−' => Kind::Minus,
                '*' | '×' => Kind::Times,
                '/' | '÷' => Kind::Divide,
                '%' => Kind::Percent,
                _ => return Err(fail(Error::Syntax, start)),
            }
        };
        tokens.push(Token {
            kind,
            position: start,
        });
    }
    tokens.push(Token {
        kind: Kind::End,
        position: text.len(),
    });
    Ok(tokens)
}
#[derive(Default)]
pub struct Evaluator {
    ans: Decimal,
}
impl Evaluator {
    pub fn ans(&self) -> &Decimal {
        &self.ans
    }
    pub fn evaluate(&mut self, text: &str) -> Eval<Decimal> {
        let tokens = tokenize(text)?;
        if tokens.len() == 1 {
            return Err(fail(Error::Empty, 0));
        }
        let mut p = Parser {
            tokens,
            i: 0,
            ans: &self.ans,
        };
        let value = p.expression()?;
        if p.peek() != &Kind::End {
            return Err(fail(Error::Syntax, p.tokens[p.i].position));
        }
        self.ans = value.value.clone();
        Ok(value.value)
    }
}
struct Operand {
    value: Decimal,
    percent_base: Option<Decimal>,
}
impl Operand {
    fn new(value: Decimal) -> Self {
        Self {
            value,
            percent_base: None,
        }
    }
}
struct Parser<'a> {
    tokens: Vec<Token>,
    i: usize,
    ans: &'a Decimal,
}
fn digits(a: &Decimal, b: &Decimal) -> i64 {
    if a.is_integer() && b.is_integer() {
        1001
    } else {
        Decimal::PRECISION
    }
}
fn checked(v: Decimal) -> Eval<Decimal> {
    if v.adjusted_exponent() > 999 {
        Err(fail(Error::Overflow, 0))
    } else if v.adjusted_exponent() < -1000 {
        Ok(Decimal::default())
    } else {
        Ok(v)
    }
}
impl Parser<'_> {
    fn peek(&self) -> &Kind {
        &self.tokens[self.i].kind
    }
    fn next(&mut self) -> Token {
        let t = self.tokens[self.i].clone();
        if t.kind != Kind::End {
            self.i += 1;
        }
        t
    }
    fn expression(&mut self) -> Eval<Operand> {
        let mut left = self.term()?;
        while matches!(self.peek(), Kind::Plus | Kind::Minus) {
            let plus = self.next().kind == Kind::Plus;
            let right = self.term()?;
            let amount = if let Some(base) = right.percent_base {
                left.value
                    .multiply(&base, Decimal::PRECISION)
                    .divide(&Decimal::from_i64(100), Decimal::PRECISION)
            } else {
                right.value
            };
            let d = digits(&left.value, &amount);
            left = Operand::new(checked(if plus {
                left.value.add(&amount, d)
            } else {
                left.value.subtract(&amount, d)
            })?);
        }
        Ok(left)
    }
    fn term(&mut self) -> Eval<Operand> {
        let mut left = self.unary()?;
        while matches!(self.peek(), Kind::Times | Kind::Divide) {
            let op = self.next();
            let right = self.unary()?;
            let v = if op.kind == Kind::Times {
                left.value
                    .multiply(&right.value, digits(&left.value, &right.value))
            } else if right.value.is_zero() {
                return Err(fail(Error::DivisionByZero, op.position));
            } else {
                left.value.divide(&right.value, Decimal::PRECISION)
            };
            left = Operand::new(checked(v)?);
        }
        Ok(left)
    }
    fn unary(&mut self) -> Eval<Operand> {
        // Iterative to avoid a stack overflow from long sequences of unary signs.
        let mut negative = false;
        while matches!(self.peek(), Kind::Plus | Kind::Minus) {
            negative ^= self.next().kind == Kind::Minus;
        }
        let mut v = self.postfix()?;
        if negative {
            v.value = v.value.negated();
            v.percent_base = v.percent_base.map(|v| v.negated());
        }
        Ok(v)
    }
    fn postfix(&mut self) -> Eval<Operand> {
        let t = self.next();
        let mut v = Operand::new(match t.kind {
            Kind::Number(v) => checked(v)?,
            Kind::Ans => self.ans.clone(),
            _ => return Err(fail(Error::Syntax, t.position)),
        });
        while self.peek() == &Kind::Percent {
            self.next();
            let value = v.value.divide(&Decimal::from_i64(100), Decimal::PRECISION);
            v.percent_base = Some(v.value);
            v.value = value;
        }
        Ok(v)
    }
}
