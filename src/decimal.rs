// SPDX-FileCopyrightText: 2026 Reion Wong <reionwong@gmail.com>
// SPDX-License-Identifier: BSD-3-Clause
//! Decimal arithmetic, ported from decimal.cpp. BigUint replaces the custom limb engine.
use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::{One, Zero};
use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Decimal {
    coefficient: BigUint,
    exponent: i64,
    negative: bool,
}
fn pow10(n: i64) -> BigUint {
    BigUint::from(10u32).pow(u32::try_from(n).expect("bounded decimal exponent"))
}
impl Decimal {
    pub const PRECISION: i64 = 160;
    pub fn new(mut coefficient: BigUint, mut exponent: i64, negative: bool) -> Self {
        if coefficient.is_zero() {
            return Self::default();
        }
        let digits = coefficient.to_str_radix(10);
        let zeros = digits.bytes().rev().take_while(|&b| b == b'0').count();
        if zeros > 0 {
            coefficient /= pow10(zeros as i64);
            exponent += zeros as i64;
        }
        Self {
            coefficient,
            exponent,
            negative,
        }
    }
    pub fn from_i64(n: i64) -> Self {
        Self::new(BigUint::from(n.unsigned_abs()), 0, n < 0)
    }
    pub fn parse(text: &str) -> Option<Self> {
        let (negative, text) = if let Some(t) = text.strip_prefix('-') {
            (true, t)
        } else {
            (false, text.strip_prefix('+').unwrap_or(text))
        };
        let (mantissa, exp) = match text.split_once(['e', 'E']) {
            Some((m, e)) => {
                let d = e.strip_prefix(['+', '-']).unwrap_or(e);
                if d.is_empty() || !d.bytes().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                let exp = e.parse::<i64>().ok()?;
                // Original accepts huge standalone exponents; bound at the
                // observable evaluator limit plus guard digits, avoiding allocation DoS.
                if exp.unsigned_abs() > 100_000 {
                    return None;
                }
                (m, exp)
            }
            None => (text, 0),
        };
        let mut digits = String::new();
        let mut point = false;
        let mut exponent = exp;
        for c in mantissa.bytes() {
            if c.is_ascii_digit() {
                digits.push(c as char);
                if point {
                    exponent -= 1;
                }
            } else if c == b'.' && !point {
                point = true;
            } else {
                return None;
            }
        }
        if digits.is_empty() {
            return None;
        }
        Some(Self::new(
            BigUint::parse_bytes(digits.as_bytes(), 10)?,
            exponent,
            negative,
        ))
    }
    pub fn is_zero(&self) -> bool {
        self.coefficient.is_zero()
    }
    pub fn is_negative(&self) -> bool {
        self.negative
    }
    pub fn is_integer(&self) -> bool {
        self.exponent >= 0
    }
    pub fn coefficient(&self) -> &BigUint {
        &self.coefficient
    }
    pub fn exponent(&self) -> i64 {
        self.exponent
    }
    pub fn digit_count(&self) -> i64 {
        if self.is_zero() {
            0
        } else {
            self.coefficient.to_str_radix(10).len() as i64
        }
    }
    pub fn adjusted_exponent(&self) -> i64 {
        if self.is_zero() {
            0
        } else {
            self.exponent + self.digit_count() - 1
        }
    }
    pub fn negated(&self) -> Self {
        let mut n = self.clone();
        if !n.is_zero() {
            n.negative = !n.negative;
        }
        n
    }
    pub fn rounded(&self, digits: i64) -> Self {
        let drop = self.digit_count() - digits;
        if drop <= 0 {
            return self.clone();
        }
        let unit = pow10(drop);
        let (mut q, r) = self.coefficient.div_rem(&unit);
        let half = (r * 2u32).cmp(&unit);
        if half == Ordering::Greater || (half == Ordering::Equal && q.is_odd()) {
            q += BigUint::one();
        }
        Self::new(q, self.exponent + drop, self.negative)
    }
    pub fn to_fixed(&self, decimals: i64) -> String {
        if self.is_zero() || self.exponent >= -decimals {
            return self.to_string();
        }
        let drop = -decimals - self.exponent;
        if drop > self.digit_count() + 1 {
            return "0".into();
        }
        let unit = pow10(drop);
        let (mut q, r) = self.coefficient.div_rem(&unit);
        if r * 2u32 >= unit {
            q += BigUint::one();
        }
        Self::new(q, -decimals, self.negative).to_string()
    }
    pub fn add(&self, b: &Self, digits: i64) -> Self {
        if self.is_zero() {
            return b.rounded(digits);
        }
        if b.is_zero() {
            return self.rounded(digits);
        }
        let (a, b) = if self.adjusted_exponent() >= b.adjusted_exponent() {
            (self, b)
        } else {
            (b, self)
        };
        let floor = a.adjusted_exponent() - digits - 3;
        let nudge;
        let b = if b.adjusted_exponent() < floor {
            nudge = Self::new(BigUint::one(), floor, b.negative);
            &nudge
        } else {
            b
        };
        let e = a.exponent.min(b.exponent);
        let x = &a.coefficient * pow10(a.exponent - e);
        let y = &b.coefficient * pow10(b.exponent - e);
        let (c, n) = if a.negative == b.negative {
            (x + y, a.negative)
        } else if x >= y {
            (x - y, a.negative)
        } else {
            (y - x, b.negative)
        };
        Self::new(c, e, n).rounded(digits)
    }
    pub fn subtract(&self, b: &Self, digits: i64) -> Self {
        self.add(&b.negated(), digits)
    }
    pub fn multiply(&self, b: &Self, digits: i64) -> Self {
        Self::new(
            &self.coefficient * &b.coefficient,
            self.exponent + b.exponent,
            self.negative != b.negative,
        )
        .rounded(digits)
    }
    pub fn divide(&self, b: &Self, digits: i64) -> Self {
        assert!(!b.is_zero());
        if self.is_zero() {
            return Self::default();
        }
        let shift = (digits + 2 + b.digit_count() - self.digit_count()).max(0);
        let (mut q, r) = (&self.coefficient * pow10(shift)).div_rem(&b.coefficient);
        let mut e = self.exponent - b.exponent - shift;
        if !r.is_zero() {
            q = q * 10u32 + BigUint::one();
            e -= 1;
        }
        Self::new(q, e, self.negative != b.negative).rounded(digits)
    }
}
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            return f.write_str("0");
        }
        if self.negative {
            f.write_str("-")?;
        }
        let digits = self.coefficient.to_str_radix(10);
        let point = digits.len() as i64 + self.exponent;
        if self.exponent >= 0 {
            f.write_str(&digits)?;
            for _ in 0..self.exponent {
                f.write_str("0")?;
            }
        } else if point <= 0 {
            f.write_str("0.")?;
            for _ in 0..-point {
                f.write_str("0")?;
            }
            f.write_str(&digits)?;
        } else {
            let (a, b) = digits.split_at(point as usize);
            write!(f, "{a}.{b}")?;
        }
        Ok(())
    }
}
impl Ord for Decimal {
    fn cmp(&self, b: &Self) -> Ordering {
        if self.is_zero() {
            return if b.is_zero() {
                Ordering::Equal
            } else if b.negative {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
        if b.is_zero() {
            return if self.negative {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        if self.negative != b.negative {
            return if self.negative {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let m = self
            .adjusted_exponent()
            .cmp(&b.adjusted_exponent())
            .then_with(|| {
                let e = self.exponent.min(b.exponent);
                (&self.coefficient * pow10(self.exponent - e))
                    .cmp(&(&b.coefficient * pow10(b.exponent - e)))
            });
        if self.negative { m.reverse() } else { m }
    }
}
impl PartialOrd for Decimal {
    fn partial_cmp(&self, b: &Self) -> Option<Ordering> {
        Some(self.cmp(b))
    }
}
