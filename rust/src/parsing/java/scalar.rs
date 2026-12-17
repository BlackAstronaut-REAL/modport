//! Conservative affine arithmetic parser for simple legacy Java callbacks.
//!
//! Expressions are represented as coefficient * variable + constant. Unsupported
//! calls, fields, casts, and nonlinear operations return None rather than guesses.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AffineScalar {
    pub coefficient: f64,
    pub constant: f64,
    integral: bool,
}

impl AffineScalar {
    fn constant(value: f64, integral: bool) -> Self {
        Self { coefficient: 0.0, constant: value, integral }
    }

    fn variable() -> Self {
        Self { coefficient: 1.0, constant: 0.0, integral: false }
    }

    fn is_finite(self) -> bool {
        self.coefficient.is_finite() && self.constant.is_finite()
    }
}

struct Parser<'a> {
    chars: Vec<char>,
    position: usize,
    variable: Option<&'a str>,
}

impl<'a> Parser<'a> {
    fn new(expression: &str, variable: Option<&'a str>) -> Self {
        Self { chars: expression.chars().collect(), position: 0, variable }
    }

    fn skip_whitespace(&mut self) {
        while self.chars.get(self.position).is_some_and(|ch| ch.is_whitespace()) {
            self.position += 1;
        }
    }

    fn parse_expression(&mut self) -> Option<AffineScalar> {
        let mut value = self.parse_term()?;
        loop {
            self.skip_whitespace();
            let Some(operator) = self.chars.get(self.position).copied() else { break };
            if operator != '+' && operator != '-' { break; }
            self.position += 1;
            let right = self.parse_term()?;
            if operator == '+' {
                value.coefficient += right.coefficient;
                value.constant += right.constant;
            } else {
                value.coefficient -= right.coefficient;
                value.constant -= right.constant;
            }
            value.integral &= right.integral;
            if !value.is_finite() { return None; }
        }
        Some(value)
    }

    fn parse_term(&mut self) -> Option<AffineScalar> {
        let mut value = self.parse_unary()?;
        loop {
            self.skip_whitespace();
            let Some(operator) = self.chars.get(self.position).copied() else { break };
            if operator != '*' && operator != '/' { break; }
            self.position += 1;
            let right = self.parse_unary()?;
            if operator == '*' {
                if value.coefficient.abs() > f64::EPSILON
                    && right.coefficient.abs() > f64::EPSILON
                {
                    return None;
                }
                value = AffineScalar {
                    coefficient: value.coefficient * right.constant
                        + right.coefficient * value.constant,
                    constant: value.constant * right.constant,
                    integral: value.integral && right.integral,
                };
            } else {
                if right.coefficient.abs() > f64::EPSILON
                    || right.constant.abs() <= f64::EPSILON
                {
                    return None;
                }
                value.coefficient /= right.constant;
                value.constant /= right.constant;
                if value.integral && right.integral {
                    value.coefficient = value.coefficient.trunc();
                    value.constant = value.constant.trunc();
                }
                value.integral &= right.integral;
            }
            if !value.is_finite() { return None; }
        }
        Some(value)
    }

    fn parse_unary(&mut self) -> Option<AffineScalar> {
        self.skip_whitespace();
        match self.chars.get(self.position).copied() {
            Some('+') => {
                self.position += 1;
                self.parse_unary()
            }
            Some('-') => {
                self.position += 1;
                let mut value = self.parse_unary()?;
                value.coefficient = -value.coefficient;
                value.constant = -value.constant;
                Some(value)
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Option<AffineScalar> {
        self.skip_whitespace();
        match self.chars.get(self.position).copied()? {
            '(' => {
                let open = self.position;
                self.position += 1;
                self.skip_whitespace();
                let type_start = self.position;
                while self.chars.get(self.position).is_some_and(|ch| ch.is_ascii_alphabetic()) {
                    self.position += 1;
                }
                let cast_name = self.chars[type_start..self.position].iter().collect::<String>();
                self.skip_whitespace();
                let is_numeric_cast = matches!(cast_name.as_str(), "float" | "double" | "int" | "long");
                if is_numeric_cast && self.chars.get(self.position) == Some(&')') {
                    self.position += 1;
                    let mut value = self.parse_unary()?;
                    match cast_name.as_str() {
                        "float" | "double" => value.integral = false,
                        "int" | "long" => {
                            if value.coefficient.abs() > f64::EPSILON { return None; }
                            value.constant = value.constant.trunc();
                            value.integral = true;
                        }
                        _ => unreachable!(),
                    }
                    Some(value)
                } else {
                    self.position = open + 1;
                    let value = self.parse_expression()?;
                    self.skip_whitespace();
                    if self.chars.get(self.position) != Some(&')') { return None; }
                    self.position += 1;
                    Some(value)
                }
            }
            ch if ch.is_ascii_alphabetic() || ch == '_' || ch == '$' => {
                let start = self.position;
                self.position += 1;
                while self.chars.get(self.position).is_some_and(|ch| {
                    ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '$'
                }) {
                    self.position += 1;
                }
                let name = self.chars[start..self.position].iter().collect::<String>();
                (self.variable == Some(name.as_str())).then_some(AffineScalar::variable())
            }
            ch if ch.is_ascii_digit() || ch == '.' => {
                let start = self.position;
                let mut digit_count = 0usize;
                while self.chars.get(self.position).is_some_and(|ch| ch.is_ascii_digit()) {
                    self.position += 1;
                    digit_count += 1;
                }
                if self.chars.get(self.position) == Some(&'.') {
                    self.position += 1;
                    while self.chars.get(self.position).is_some_and(|ch| ch.is_ascii_digit()) {
                        self.position += 1;
                        digit_count += 1;
                    }
                }
                if digit_count == 0 { return None; }
                if self.chars.get(self.position).is_some_and(|ch| *ch == 'e' || *ch == 'E') {
                    self.position += 1;
                    if self.chars.get(self.position).is_some_and(|ch| *ch == '+' || *ch == '-') {
                        self.position += 1;
                    }
                    let exponent_start = self.position;
                    while self.chars.get(self.position).is_some_and(|ch| ch.is_ascii_digit()) {
                        self.position += 1;
                    }
                    if exponent_start == self.position { return None; }
                }
                if self.chars.get(self.position).is_some_and(|ch| {
                    matches!(*ch, 'f' | 'F' | 'd' | 'D' | 'l' | 'L')
                }) {
                    self.position += 1;
                }
                let raw = self.chars[start..self.position].iter().collect::<String>();
                let integral = !raw.contains('.')
                    && !raw.contains('e')
                    && !raw.contains('E')
                    && !raw.contains('f')
                    && !raw.contains('F')
                    && !raw.contains('d')
                    && !raw.contains('D');
                let number = raw
                    .trim_end_matches(|ch| matches!(ch, 'f' | 'F' | 'd' | 'D' | 'l' | 'L'))
                    .parse::<f64>()
                    .ok()?;
                number.is_finite().then_some(AffineScalar::constant(number, integral))
            }
            _ => None,
        }
    }
}

/// Parse arithmetic as coefficient * variable + constant.
///
/// Only finite numeric literals and the requested variable are accepted.
/// Multiplying two variable expressions or dividing by a variable is rejected.
pub fn parse_java_affine_expression(
    expression: &str,
    variable: Option<&str>,
) -> Option<AffineScalar> {
    let mut parser = Parser::new(expression, variable);
    let value = parser.parse_expression()?;
    parser.skip_whitespace();
    (parser.position == parser.chars.len() && value.is_finite()).then_some(value)
}

/// Parse a callback containing exactly one return statement.
pub fn parse_java_return_expression(
    body: &str,
    variable: Option<&str>,
) -> Option<AffineScalar> {
    let statement = body.trim().strip_prefix("return")?.trim();
    let expression = statement.strip_suffix(';')?.trim();
    parse_java_affine_expression(expression, variable)
}

/// Recover a constant returned by a one-statement Java method.
pub fn parse_java_constant_return(body: &str) -> Option<f32> {
    let value = parse_java_return_expression(body, None)?;
    (value.coefficient.abs() <= f64::EPSILON
        && value.constant.is_finite()
        && value.constant.abs() <= f32::MAX as f64)
        .then_some(value.constant as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 0.000001, "expected {expected}, got {actual}");
    }

    #[test]
    fn folds_source_constants_and_java_suffixes() {
        let value = parse_java_affine_expression("(0.1F + 0.2F) * 1.0D", None).unwrap();
        assert_close(value.coefficient, 0.0);
        assert_close(value.constant, 0.3);

        let exponent = parse_java_affine_expression("1.5e-1F", None).unwrap();
        assert_close(exponent.constant, 0.15);

        let negative = parse_java_affine_expression("-0.25D", None).unwrap();
        assert_close(negative.constant, -0.25);
    }

    #[test]
    fn recovers_affine_damage_in_either_operand_order() {
        for expression in [
            "incomingDamage * (1.0F - 0.25F)",
            "(1.0F - 0.25F) * incomingDamage",
        ] {
            let value = parse_java_affine_expression(expression, Some("incomingDamage")).unwrap();
            assert_close(value.coefficient, 0.75);
            assert_close(value.constant, 0.0);
        }
    }

    #[test]
    fn preserves_java_integer_division_and_float_promotion() {
        let integer_division = parse_java_affine_expression(
            "(1 / 3) * incomingDamage",
            Some("incomingDamage"),
        ).unwrap();
        assert!((integer_division.coefficient).abs() < 0.000001);

        let float_division = parse_java_affine_expression(
            "incomingDamage / 2",
            Some("incomingDamage"),
        ).unwrap();
        assert!((float_division.coefficient - 0.5).abs() < 0.000001);

        let decimal_division = parse_java_affine_expression(
            "(1.0F / 3.0F) * incomingDamage",
            Some("incomingDamage"),
        ).unwrap();
        assert!((decimal_division.coefficient - (1.0 / 3.0)).abs() < 0.000001);
    }

    #[test]
    fn preserves_java_numeric_cast_precedence() {
        let cast_after_integer_division = parse_java_affine_expression(
            "(float) (1 / 3) * incomingDamage",
            Some("incomingDamage"),
        ).unwrap();
        assert!(cast_after_integer_division.coefficient.abs() < 0.000001);

        let cast_before_division = parse_java_affine_expression(
            "(float) 1 / 3 * incomingDamage",
            Some("incomingDamage"),
        ).unwrap();
        assert!((cast_before_division.coefficient - (1.0 / 3.0)).abs() < 0.000001);

        let casted_constant = parse_java_affine_expression("(int) 1.9F", None).unwrap();
        assert!((casted_constant.constant - 1.0).abs() < 0.000001);

        let casted_variable = parse_java_affine_expression(
            "(float) incomingDamage",
            Some("incomingDamage"),
        ).unwrap();
        assert!((casted_variable.coefficient - 1.0).abs() < 0.000001);
    }

    #[test]
    fn recovers_division_and_rejects_nonlinear_expressions() {
        let value = parse_java_affine_expression(
            "incomingDamage / (2.0D + 2.0D)",
            Some("incomingDamage"),
        ).unwrap();
        assert_close(value.coefficient, 0.25);

        assert!(parse_java_affine_expression(
            "incomingDamage * incomingDamage",
            Some("incomingDamage"),
        ).is_none());
        assert!(parse_java_affine_expression(
            "1.0F / incomingDamage",
            Some("incomingDamage"),
        ).is_none());
        assert!(parse_java_affine_expression(
            "incomingDamage * SCALE",
            Some("incomingDamage"),
        ).is_none());
        assert!(parse_java_affine_expression(
            "Math.min(incomingDamage, 1.0F)",
            Some("incomingDamage"),
        ).is_none());
    }

    #[test]
    fn only_accepts_single_return_statements_for_constant_callbacks() {
        let value = parse_java_constant_return(" return (0.1F + 0.2F) * 1.0F; ").unwrap();
        assert!((value - 0.3).abs() < 0.0001);

        assert_eq!(parse_java_constant_return("return incomingDamage;"), None);
        assert_eq!(
            parse_java_return_expression("float result = 1.0F; return result;", None),
            None,
        );
    }
}
