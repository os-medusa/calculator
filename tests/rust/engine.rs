// SPDX-FileCopyrightText: 2026 Reion Wong <reionwong@gmail.com>
// SPDX-License-Identifier: BSD-3-Clause
use lawn_calculator::{
    calculator::{BACKSPACE, CLEAR, Calculator},
    decimal::Decimal,
    evaluator::{Error, Evaluator},
};
fn cases(cases: &[(&str, &str)]) {
    let mut ev = Evaluator::default();
    for &(expr, want) in cases {
        assert_eq!(ev.evaluate(expr).unwrap().to_fixed(10), want, "{expr}");
    }
}
fn typed(keys: &[&str]) -> String {
    let mut c = Calculator::default();
    for k in keys {
        c.press(k);
    }
    c.expression().to_owned()
}
#[test]
fn evaluator_arithmetic() {
    cases(&[
        ("1+2", "3"),
        ("2+3×4", "14"),
        ("10÷4", "2.5"),
        ("1÷3", "0.3333333333"),
        ("2÷3", "0.6666666667"),
        ("0.1+0.2", "0.3"),
        ("1-0.9", "0.1"),
        ("0.1×3", "0.3"),
        ("1÷3×3", "1"),
        ("10-2-3", "5"),
        ("100÷10÷5", "2"),
        ("8÷2×4", "16"),
        ("-5+2", "-3"),
        ("--5", "5"),
        ("+5", "5"),
        ("3×-2", "-6"),
        ("123456789×987654321", "121932631112635269"),
        (".5+.5", "1"),
        ("5.+1", "6"),
        ("007", "7"),
        ("300-1", "299"),
    ]);
}
#[test]
fn evaluator_notation() {
    cases(&[("6/3*2", "4"), ("5−3", "2"), ("  1 +\t2  ", "3")]);
}
#[test]
fn evaluator_percent() {
    cases(&[
        ("50%", "0.5"),
        ("200+10%", "220"),
        ("200-10%", "180"),
        ("200×10%", "20"),
        ("10%×200", "20"),
        ("200÷50%", "400"),
        ("50%%", "0.005"),
        ("100+-10%", "90"),
        ("100+50+10%", "165"),
        ("10%+5", "5.1"),
    ]);
}
#[test]
fn keypad_operators() {
    assert_eq!(typed(&["+"]), "0+");
    assert_eq!(typed(&["−", "5"]), "0−5");
    assert_eq!(typed(&["×"]), "0×");
    assert_eq!(typed(&["7", "+", "×"]), "7×");
    assert_eq!(typed(&["7", "×", "−", "÷"]), "7÷");
    assert_eq!(typed(&["5", ".", "+"]), "5+");
    assert_eq!(typed(&["5", "%", "+", "2"]), "5%+2");
}
#[test]
fn keypad_numbers() {
    assert_eq!(typed(&["0", "7"]), "7");
    assert_eq!(typed(&["0", "0", "0"]), "0");
    assert_eq!(typed(&["1", "+", "0", "5"]), "1+5");
    assert_eq!(typed(&["1", "0", "0"]), "100");
    assert_eq!(typed(&["00"]), "0");
    assert_eq!(typed(&["00", "00"]), "0");
    assert_eq!(typed(&["1", "+", "00"]), "1+0");
    assert_eq!(typed(&["3", "00"]), "300");
    assert_eq!(typed(&["0", ".", "00"]), "0.00");
    assert_eq!(typed(&["."]), "0.");
    assert_eq!(typed(&["1", "+", "."]), "1+0.");
    assert_eq!(typed(&["1", ".", "5", "."]), "1.5");
    assert_eq!(typed(&["1", ".", "5", "+", "2", "."]), "1.5+2.");
    assert_eq!(typed(&["0", ".", "0", "5"]), "0.05");
    assert_eq!(typed(&["5", "%", "3"]), "5%");
    assert_eq!(typed(&["5", "%", "."]), "5%");
}
#[test]
fn keypad_percentkey() {
    assert_eq!(typed(&["%"]), "");
    assert_eq!(typed(&["5", "+", "%"]), "5+");
    assert_eq!(typed(&["5", "%", "%"]), "5%");
    assert_eq!(typed(&["5", ".", "%"]), "5%");
}
#[test]
fn errors() {
    let mut ev = Evaluator::default();
    for expr in [
        "1+", "×2", "2 3", "1..2", ".", "%", "(1+2)", "2^3", "1e3", "5÷(0)",
    ] {
        assert_eq!(
            ev.evaluate(expr).unwrap_err().error,
            Error::Syntax,
            "{expr}"
        );
    }
    for expr in ["", "   "] {
        assert_eq!(ev.evaluate(expr).unwrap_err().error, Error::Empty);
    }
    assert_eq!(ev.evaluate("1÷0").unwrap_err().error, Error::DivisionByZero);
    assert_eq!(
        ev.evaluate(&format!("1{}", "0".repeat(1000)))
            .unwrap_err()
            .error,
        Error::Overflow
    );
    assert_eq!(ev.evaluate("1 + $").unwrap_err().position, 4);
    assert_eq!(ev.evaluate("4÷0").unwrap_err().position, 1);
}
#[test]
fn limits() {
    let mut ev = Evaluator::default();
    let largest = "9".repeat(1000);
    assert_eq!(ev.evaluate(&largest).unwrap().to_fixed(10), largest);
    for expr in [format!("{largest}+1"), format!("{largest}×10")] {
        assert_eq!(ev.evaluate(&expr).unwrap_err().error, Error::Overflow);
    }
    let n = format!("1{}", "0".repeat(998));
    assert_eq!(
        ev.evaluate(&format!("{n}+1-{n}")).unwrap().to_fixed(10),
        "1"
    );
    assert_eq!(
        ev.evaluate(&format!("{largest}-{largest}+1"))
            .unwrap()
            .to_fixed(10),
        "1"
    );
    assert_eq!(
        ev.evaluate(&format!("0.{}1", "0".repeat(1000)))
            .unwrap()
            .to_fixed(10),
        "0"
    );
}
#[test]
fn ans() {
    let mut ev = Evaluator::default();
    for (expr, want) in [("ans", "0"), ("1÷3", "0.3333333333"), ("ans×3", "1")] {
        assert_eq!(ev.evaluate(expr).unwrap().to_fixed(10), want);
    }
    assert!(ev.evaluate("1÷0").is_err());
    assert_eq!(ev.evaluate("ans+1").unwrap().to_string(), "2");
    assert_eq!(ev.ans().to_string(), "2");
}
#[test]
fn history_results() {
    let mut c = Calculator::default();
    for (expr, want) in [("1+2", "3"), ("7×8", "56"), ("56", "56")] {
        assert_eq!(c.calculate(expr).as_deref(), Some(want));
    }
    assert_eq!(c.calculate("1÷0"), None);
    assert_eq!(c.last_error().unwrap().error, Error::DivisionByZero);
    assert_eq!(c.calculate(""), None);
    assert_eq!(c.history(), ["1+2 = 3", "7×8 = 56"]);
    c.clear_history();
    assert!(c.history().is_empty());
}
#[test]
fn full_precision_chain() {
    let mut c = Calculator::default();
    for (expr, want) in [
        ("1÷3", "0.3333333333"),
        ("0.3333333333×3", "1"),
        ("2÷3", "0.6666666667"),
        ("0.66666666671×3", "2.0000000001"),
        ("1÷3", "0.3333333333"),
        ("3×0.3333333333", "0.9999999999"),
        ("2÷3", "0.6666666667"),
        ("0.6666666667×150%", "1"),
    ] {
        assert_eq!(c.calculate(expr).as_deref(), Some(want), "{expr}");
    }
}
#[test]
fn backspace() {
    for (before, after) in [
        ("123", "12"),
        ("1", ""),
        ("", ""),
        ("6×", "6"),
        ("6÷2", "6÷"),
    ] {
        assert_eq!(Calculator::backspace(before), after);
    }
}
#[test]
fn equals_clear() {
    let mut c = Calculator::default();
    for k in ["=", "7", "+", "="] {
        c.press(k);
    }
    assert_eq!(c.expression(), "7+");
    assert!(c.history().is_empty());
    for k in ["8", "=", "×", "2", "="] {
        c.press(k);
    }
    assert_eq!(c.expression(), "30");
    c.press("4");
    assert_eq!(c.expression(), "4");
    for k in ["=", "."] {
        c.press(k);
    }
    assert_eq!(c.expression(), "0.");
    assert_eq!(c.history(), ["7+8 = 15", "15×2 = 30"]);
    for k in [CLEAR, "9", "×", "9", "=", BACKSPACE, "1"] {
        c.press(k);
    }
    assert_eq!(c.expression(), "81");
    c.press(CLEAR);
    assert_eq!(c.expression(), "");
    assert_eq!(c.history().len(), 3);
    c.press(CLEAR);
    assert!(c.history().is_empty());
}
#[test]
fn paste_and_keypad_scenarios() {
    let mut c = Calculator::default();
    for k in ["7", "×", "8", "=", "−", "6", "%", "="] {
        c.press(k);
    }
    assert_eq!(c.expression(), "52.64");
    c.press(BACKSPACE);
    assert_eq!(c.expression(), "52.6");
    c.press("÷");
    c.press(BACKSPACE);
    assert_eq!(c.expression(), "52.6");
    c.press(CLEAR);
    assert_eq!(c.history().len(), 2);
    c.press(CLEAR);
    assert!(c.history().is_empty());
    c.paste("1,234.5 + 10% =");
    assert_eq!(c.expression(), "1234.5+10%");
    c.paste("*2-1/4");
    assert_eq!(c.expression(), "1234.5+10%×2−1÷4");
    c.press(CLEAR);
    c.paste("..5x+−3");
    assert_eq!(c.expression(), "0.5−3");
    c.press("=");
    assert_eq!(c.expression(), "-2.5");
    c.clear_history();
    assert_eq!(c.expression(), "-2.5");
}
fn d(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}
#[test]
fn decimal_parse_print() {
    for (s, want) in [
        ("123", "123"),
        ("-1.50", "-1.5"),
        (".5", "0.5"),
        ("2.", "2"),
        ("1e-3", "0.001"),
        ("6.02E23", "602000000000000000000000"),
        ("0.000", "0"),
        ("-0", "0"),
    ] {
        assert_eq!(d(s).to_string(), want);
    }
    assert!(!d("-0").is_negative());
    for bad in ["", ".", "e5", "1e", "1e+", "1.2.3", "1x", "--1"] {
        assert!(Decimal::parse(bad).is_none(), "{bad}");
    }
}
#[test]
fn decimal_fixed() {
    for (s, n, want) in [
        ("0.33333333333333", 10, "0.3333333333"),
        ("0.66666666666666", 10, "0.6666666667"),
        ("2.5", 0, "3"),
        ("-2.5", 0, "-3"),
        ("1.10", 10, "1.1"),
        ("-0.00000000001", 10, "0"),
        ("0.99999999999", 10, "1"),
        ("1e-1000", 10, "0"),
        ("1e12", 10, "1000000000000"),
    ] {
        assert_eq!(d(s).to_fixed(n), want);
    }
}
#[test]
fn decimal_arithmetic() {
    let p = Decimal::PRECISION;
    assert_eq!(d("0.1").add(&d("0.2"), p).to_string(), "0.3");
    assert_eq!(d("1").subtract(&d("0.9"), p).to_string(), "0.1");
    assert_eq!(d("1.5").multiply(&d("-4"), p).to_string(), "-6");
    assert_eq!(d("1").divide(&d("8"), p).to_string(), "0.125");
    assert_eq!(
        d("1e20").add(&d("1"), p).to_string(),
        "100000000000000000001"
    );
    assert_eq!(d("5").subtract(&d("5"), p).to_string(), "0");
    assert_eq!(d("2").divide(&d("3"), 5).to_string(), "0.66667");
    assert_eq!(d("1").divide(&d("3"), 160).digit_count(), 160);
    for (a, b, p, want) in [
        ("1", "1e-500", 5, "1"),
        ("1", "-1e-500", 5, "1"),
        ("1.000005", "1e-500", 6, "1.00001"),
        ("1.000005", "-1e-500", 6, "1"),
    ] {
        assert_eq!(d(a).add(&d(b), p).to_string(), want);
    }
}
#[test]
fn decimal_rounding_comparison() {
    for (s, want) in [
        ("12345", "12300"),
        ("12350", "12400"),
        ("12450", "12400"),
        ("99999", "100000"),
    ] {
        assert_eq!(d(s).rounded(3).to_string(), want);
    }
    for (a, b) in [
        ("-2", "-1"),
        ("-1", "0"),
        ("0", "0.0001"),
        ("0.0999", "0.1"),
        ("9999999999.99", "1e10"),
    ] {
        assert!(d(a) < d(b));
    }
    assert_eq!(d("1.000"), d("1"));
    assert_eq!(d("10").coefficient().to_string(), "1");
    assert_eq!(d("10").exponent(), 1);
    assert_eq!(d("123.45").adjusted_exponent(), 2);
    assert_eq!(d("0.00456").adjusted_exponent(), -3);
    assert!(d("1e3").is_integer());
    assert!(!d("0.5").is_integer());
}

#[test]
fn lawn_application_identity_matches_package_metadata() {
    let app = lawn_calculator::APP_ID;
    assert_eq!(app, "ru.medusium.lawn.Calculator");
    let desktop = include_str!("../../ru.medusium.lawn.Calculator.desktop");
    assert!(desktop.lines().any(|line| line == format!("Exec={app}")));
    let manifest = include_str!("../../packaging/bundle.toml");
    assert!(
        manifest
            .lines()
            .any(|line| line == format!("id = \"{app}\""))
    );
    assert!(
        manifest
            .lines()
            .any(|line| line == format!("entrypoint = \"bin/{app}\""))
    );
}
