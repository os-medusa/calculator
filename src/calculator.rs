// SPDX-FileCopyrightText: 2026 Reion Wong <reionwong@gmail.com>
// SPDX-License-Identifier: BSD-3-Clause
use crate::{
    decimal::Decimal,
    evaluator::{Evaluator, Failure},
};
pub const CLEAR: &str = "CLEAR";
pub const BACKSPACE: &str = "BACKSPACE";
#[derive(Default)]
pub struct Calculator {
    expression: String,
    showing_result: bool,
    evaluator: Evaluator,
    last_error: Option<Failure>,
    history: Vec<String>,
    shown_result: String,
}
fn is_operator(s: &str) -> bool {
    matches!(s, "+" | "−" | "×" | "÷")
}
fn ends_operator(s: &str) -> bool {
    s.ends_with(['+', '−', '×', '÷'])
}
fn last_number(s: &str) -> &str {
    let start = s
        .as_bytes()
        .iter()
        .rposition(|b| !b.is_ascii_digit() && *b != b'.')
        .map_or(0, |i| i + 1);
    &s[start..]
}
impl Calculator {
    pub fn expression(&self) -> &str {
        &self.expression
    }
    pub fn history(&self) -> &[String] {
        &self.history
    }
    pub fn last_error(&self) -> Option<Failure> {
        self.last_error
    }
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
    pub fn format(v: &Decimal) -> String {
        v.to_fixed(10)
    }
    pub fn backspace(text: &str) -> String {
        let mut s = text.to_owned();
        s.pop();
        s
    }
    pub fn calculate(&mut self, expression: &str) -> Option<String> {
        let source = if !self.shown_result.is_empty() {
            expression
                .strip_prefix(&self.shown_result)
                .filter(|rest| {
                    rest.as_bytes()
                        .first()
                        .is_some_and(|b| !b.is_ascii_digit() && *b != b'.')
                })
                .map(|rest| format!("ans{rest}"))
        } else {
            None
        };
        match self
            .evaluator
            .evaluate(source.as_deref().unwrap_or(expression))
        {
            Err(e) => {
                self.last_error = Some(e);
                None
            }
            Ok(v) => {
                self.last_error = None;
                let result = Self::format(&v);
                if expression != result {
                    self.history.push(format!("{expression} = {result}"));
                }
                self.shown_result = result.clone();
                Some(result)
            }
        }
    }
    pub fn press(&mut self, key: &str) {
        if key == CLEAR {
            if self.expression.is_empty() {
                self.clear_history();
            }
            self.expression.clear();
            self.showing_result = false;
            return;
        }
        if key == BACKSPACE {
            self.expression.pop();
            self.showing_result = false;
            return;
        }
        if key == "=" {
            if self.expression.is_empty() || ends_operator(&self.expression) {
                return;
            }
            if let Some(result) = self.calculate(&self.expression.clone()) {
                self.expression = result;
                self.showing_result = true;
            }
            return;
        }
        let number =
            key == "." || key == "00" || (key.len() == 1 && key.as_bytes()[0].is_ascii_digit());
        if number && self.showing_result {
            self.expression.clear();
        }
        self.showing_result = false;
        if is_operator(key) {
            if self.expression.is_empty() {
                self.expression.push('0');
            } else if ends_operator(&self.expression) || self.expression.ends_with('.') {
                self.expression.pop();
            }
            self.expression.push_str(key);
            return;
        }
        if key == "%" {
            if self.expression.is_empty()
                || ends_operator(&self.expression)
                || self.expression.ends_with('%')
            {
                return;
            }
            if self.expression.ends_with('.') {
                self.expression.pop();
            }
            self.expression.push('%');
            return;
        }
        if !number || self.expression.ends_with('%') {
            return;
        }
        let n = last_number(&self.expression);
        if key == "." {
            if n.contains('.') {
                return;
            }
            self.expression
                .push_str(if n.is_empty() { "0." } else { "." });
        } else if key == "00" {
            if n == "0" {
                return;
            }
            self.expression
                .push_str(if n.is_empty() { "0" } else { "00" });
        } else if n == "0" {
            self.expression.pop();
            self.expression.push_str(key);
        } else {
            self.expression.push_str(key);
        }
    }
    pub fn paste(&mut self, text: &str) {
        for c in text.chars() {
            let mut utf8 = [0; 4];
            if let Some(key) = match c {
                '0'..='9' | '.' | '+' | '%' => Some(c.encode_utf8(&mut utf8) as &str),
                '-' | '−' => Some("−"),
                '*' | 'x' | 'X' | '×' => Some("×"),
                '/' | '÷' => Some("÷"),
                _ => None,
            } {
                self.press(key);
            }
        }
    }
}
