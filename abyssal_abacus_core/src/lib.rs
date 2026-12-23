//! Core calculator logic shared between the CLI and GUI front ends.
//!
//! This crate has no I/O and no UI dependencies at all, so it compiles
//! instantly and can be unit tested in isolation. Both `abyssal_abacus_cli` and
//! `abyssal_abacus_gui` depend on it, which is what "ties the two together": they
//! are two different front ends wrapping the exact same math.

/// Evaluate a simple two-operand text expression like "3+4", "10 / 2",
/// or "-5*3". This is the original CLI parser: it scans for the first
/// "real" operator (skipping unary minus signs) and evaluates
/// `left OP right`.
///
/// Also accepts the typographic operators that text copied from documents and
/// web pages tends to contain: `×`, `÷`, `−` (minus sign) and `–` (en dash).
pub fn evaluate_expr(expr: &str) -> Result<f64, String> {
    let operators = ['+', '-', '*', '/', '%'];
    let ascii = expr
        .replace('×', "*")
        .replace('÷', "/")
        .replace(['−', '–'], "-");

    for op in &operators {
        if let Some(pos) = find_operator(&ascii, *op) {
            let left_str = ascii[..pos].trim();
            let right_str = ascii[pos + 1..].trim();

            let a = parse_number(left_str)?;
            let b = parse_number(right_str)?;

            return apply_op(*op, a, b).and_then(check_size);
        }
    }

    Err(format!(
        "Invalid expression: '{}'. Use format: a+b, a-b, a*b, a/b, a%b",
        expr
    ))
}

fn parse_number(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(n) if n.is_finite() => Ok(n),
        // Rust reads "1e999" as infinity...
        Ok(_) if text.contains(|c: char| c.is_ascii_digit()) => {
            Err(format!("Number is too large: '{}'", text))
        }
        // ...and also accepts the words "inf" and "nan", which aren't numbers.
        _ => Err(format!("Invalid number: '{}'", text)),
    }
}

/// Going past the largest `f64` (about 1.8e308) gives infinity. Report that
/// instead of letting it into further sums.
fn check_size(result: f64) -> Result<f64, String> {
    if result.is_finite() {
        Ok(result)
    } else {
        Err("Too large".to_string())
    }
}

fn apply_op(op: char, a: f64, b: f64) -> Result<f64, String> {
    match op {
        '+' => Ok(a + b),
        '-' => Ok(a - b),
        '*' => Ok(a * b),
        '/' => {
            if b == 0.0 {
                Ok(0.0)
            } else {
                Ok(a / b)
            }
        }
        '%' => {
            if b == 0.0 {
                Ok(0.0)
            } else {
                Ok(a % b)
            }
        }
        _ => Err("Unknown operator".to_string()),
    }
}

/// Byte position of the first real `op` in `expr`. It has to be a byte position,
/// not a character count: the caller slices with it, and the two differ as soon
/// as the text contains something like `€`.
fn find_operator(expr: &str, op: char) -> Option<usize> {
    let mut prev = None;

    for (i, c) in expr.char_indices() {
        if c == op {
            // A leading '-' is a sign, not subtraction.
            // A '-' right after another operator makes the next number
            // negative (e.g. "5*-3"), it isn't subtraction either.
            let is_sign = op == '-' && prev.is_none_or(|p| "+-*/%".contains(p));
            if !is_sign {
                return Some(i);
            }
        }
        // Skip spaces, so "5 * -3" means the same as "5*-3".
        if !c.is_whitespace() {
            prev = Some(c);
        }
    }

    None
}

// ---------------------------------------------------------------------
// Stateful engine for button/keyboard-driven UIs (used by the GUI).
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl Op {
    fn apply(self, a: f64, b: f64) -> Result<f64, String> {
        match self {
            Op::Add => Ok(a + b),
            Op::Sub => Ok(a - b),
            Op::Mul => Ok(a * b),
            Op::Div => {
                if b == 0.0 {
                    Ok(0.0)
                } else {
                    Ok(a / b)
                }
            }
            Op::Rem => {
                if b == 0.0 {
                    Ok(0.0)
                } else {
                    Ok(a % b)
                }
            }
        }
    }

    pub fn symbol(self) -> char {
        match self {
            Op::Add => '+',
            Op::Sub => '-',
            Op::Mul => '*',
            Op::Div => '/',
            Op::Rem => '%',
        }
    }
}

/// Most digits that can be typed into one number. An `f64` holds any 15-digit
/// number exactly; beyond that the value used could differ from the one shown.
pub const MAX_DIGITS: usize = 15;

/// A small "four-function" calculator engine: it tracks the number
/// currently being typed, a pending operator, and an accumulator. This is
/// the same model a physical calculator uses (and matches the reference
/// image): press digits, press an operator, press more digits, press `=`.
#[derive(Debug, Clone)]
pub struct CalcEngine {
    display: String,
    /// The exact value behind `display` when that is a result rather than typed
    /// digits. The display is rounded, so carrying on from its text would turn
    /// 1 / 3 = × 3 = into 0.9999999999.
    result: Option<f64>,
    accumulator: Option<f64>,
    pending_op: Option<Op>,
    just_evaluated: bool,
    /// An operator was the last thing pressed, so the display still shows the
    /// left-hand value and no second number exists yet. `just_evaluated` can't
    /// tell us this: it is also set after `=` and percent, where the number on
    /// the display is one the user means to use.
    awaiting_operand: bool,
    /// Shown instead of the number. While set, only keys that start afresh
    /// (digits, `.`, clear, backspace) do anything: there is no number for the
    /// others to work on.
    pub error: Option<String>,
}

impl Default for CalcEngine {
    fn default() -> Self {
        Self {
            display: "0".to_string(),
            result: None,
            accumulator: None,
            pending_op: None,
            just_evaluated: false,
            awaiting_operand: false,
            error: None,
        }
    }
}

impl CalcEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn display(&self) -> &str {
        &self.display
    }

    /// Which operator (if any) is currently pending, for UI highlighting.
    pub fn pending_op(&self) -> Option<Op> {
        self.pending_op
    }

    pub fn input_digit(&mut self, d: char) {
        if !d.is_ascii_digit() {
            return;
        }
        self.error = None;
        self.result = None;
        self.awaiting_operand = false;
        if self.just_evaluated {
            self.display.clear();
            self.just_evaluated = false;
        }
        if self.display == "0" {
            self.display = d.to_string();
        } else if self.display == "-0" {
            self.display = format!("-{d}"); // ± was pressed before the number
        } else if self.typed_digits() < MAX_DIGITS {
            self.display.push(d);
        }
    }

    /// Digits typed so far, not counting the `0` in front of `0.5`.
    fn typed_digits(&self) -> usize {
        let number = self.display.trim_start_matches('-');
        let number = number.strip_prefix("0.").unwrap_or(number);
        number.chars().filter(char::is_ascii_digit).count()
    }

    pub fn input_dot(&mut self) {
        self.error = None;
        self.result = None;
        self.awaiting_operand = false;
        if self.just_evaluated {
            self.display = "0".to_string();
            self.just_evaluated = false;
        }
        if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    /// The number on the display, at full precision.
    fn current(&self) -> f64 {
        self.result
            .unwrap_or_else(|| self.display.parse().unwrap_or(0.0))
    }

    fn show_result(&mut self, value: f64) {
        self.display = format_number(value);
        self.result = Some(value);
    }

    pub fn input_operator(&mut self, op: Op) {
        if self.error.is_some() {
            return;
        }

        // Pressing a second operator in a row is a change of mind (5 + × 3
        // means 5 × 3), so swap it rather than calculate 5 + 5.
        if self.awaiting_operand {
            self.pending_op = Some(op);
            // Undo a ± that never got a number, so the display and the next
            // digit behave as if only the operator had been pressed.
            if let Some(acc) = self.accumulator {
                self.show_result(acc);
            }
            self.just_evaluated = true;
            return;
        }

        let current = self.current();

        if let (Some(acc), Some(pending)) = (self.accumulator, self.pending_op) {
            match calculate(pending, acc, current) {
                Ok(result) => {
                    self.accumulator = Some(result);
                    self.show_result(result);
                }
                Err(e) => {
                    self.error = Some(e);
                    self.clear_all();
                    return;
                }
            }
        } else {
            self.accumulator = Some(current);
        }

        self.pending_op = Some(op);
        self.just_evaluated = true; // next digit starts a fresh number
        self.awaiting_operand = true;
    }

    pub fn equals(&mut self) {
        if self.error.is_some() {
            return;
        }
        let current = self.current();

        if let (Some(acc), Some(op)) = (self.accumulator, self.pending_op) {
            match calculate(op, acc, current) {
                Ok(result) => self.show_result(result),
                Err(e) => {
                    self.error = Some(e);
                    self.clear_all();
                    return;
                }
            }
        }

        self.accumulator = None;
        self.pending_op = None;
        self.just_evaluated = true;
        self.awaiting_operand = false;
    }

    pub fn clear(&mut self) {
        self.error = None;
        self.clear_all();
    }

    fn clear_all(&mut self) {
        self.display = "0".to_string();
        self.result = None;
        self.accumulator = None;
        self.pending_op = None;
        self.just_evaluated = false;
        self.awaiting_operand = false;
    }

    pub fn backspace(&mut self) {
        self.error = None;
        if self.just_evaluated {
            return;
        }
        self.display.pop();
        if self.display.is_empty() || self.display == "-" {
            self.display = "0".to_string();
        }
    }

    pub fn toggle_sign(&mut self) {
        if self.error.is_some() {
            return;
        }
        // With no number to negate yet, ± starts a negative one: 5 + ± 3 is
        // 5 + -3. `awaiting_operand` stays set until a digit arrives. After
        // `=` or percent there is a number, so that gets negated instead.
        if self.display == "0" || (self.awaiting_operand && self.just_evaluated) {
            self.display = "-0".to_string();
            self.result = None;
            self.just_evaluated = false;
            return;
        }
        if let Some(rest) = self.display.strip_prefix('-') {
            self.display = rest.to_string();
        } else {
            self.display = format!("-{}", self.display);
        }
        self.result = self.result.map(|n| -n);
    }

    pub fn percent(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.show_result(self.current() / 100.0);
        // The percentage is a finished value, so the next digit starts a
        // new number instead of being tacked on (50 % 5 is 5, not 0.55).
        self.just_evaluated = true;
        self.awaiting_operand = false;
    }
}

/// `op` for the engine: the plain sum, plus an overflow check and a cleanup of
/// rounding leftovers.
fn calculate(op: Op, a: f64, b: f64) -> Result<f64, String> {
    let result = check_size(op.apply(a, b)?)?;

    // 0.1 + 0.2 - 0.3 leaves 5.55e-17, because decimals can't be stored exactly
    // in binary. What's left is noise when it is this small next to the numbers
    // that went in: two different 15-digit numbers always differ by more. Whole
    // numbers have no such noise, so their differences are left alone.
    let is_sum = matches!(op, Op::Add | Op::Sub);
    let has_decimals = a.fract() != 0.0 || b.fract() != 0.0;
    if is_sum && has_decimals && result.abs() < a.abs().max(b.abs()) * 4.0 * f64::EPSILON {
        return Ok(0.0);
    }
    Ok(result)
}

/// Format a result for text output (the CLI): rounded like the GUI's display, so
/// 0.1 + 0.2 is `0.3`, but with whole numbers written out for as long as they are
/// exact (up to 2^53). Scripts rely on those, and a terminal has the room.
pub fn format_result(n: f64) -> String {
    const LARGEST_EXACT: f64 = 9_007_199_254_740_992.0;
    if n.fract() == 0.0 && n.abs() <= LARGEST_EXACT {
        format!("{}", n as i64)
    } else {
        format_number(n)
    }
}

fn format_number(n: f64) -> String {
    if n.abs() >= 1e15 {
        // Scientific notation, since written out this could run to 300 digits.
        format!("{:e}", n)
    } else if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else if n.abs() < 1e-6 {
        // Written out, these would be mostly zeros, or round to a plain 0.
        let s = format!("{:.9e}", n);
        let (digits, exponent) = s.split_once('e').unwrap_or((&s, "0"));
        format!("{}e{}", trim_zeros(digits), exponent)
    } else {
        // Ten decimals, or ten digits after the leading zeros of a small number.
        let leading_zeros = (-n.abs().log10().floor() - 1.0).max(0.0) as usize;
        trim_zeros(&format!("{:.*}", 10 + leading_zeros, n)).to_string()
    }
}

/// Drop trailing zeros from a number with a decimal point.
fn trim_zeros(s: &str) -> &str {
    s.trim_end_matches('0').trim_end_matches('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_expr() {
        assert_eq!(evaluate_expr("3+4"), Ok(7.0));
        assert_eq!(evaluate_expr("10/2"), Ok(5.0));
        assert_eq!(evaluate_expr("-5+3"), Ok(-2.0));
        assert_eq!(evaluate_expr("5*-3"), Ok(-15.0));
    }

    #[test]
    fn typographic_operators_expr() {
        assert_eq!(evaluate_expr("−5+3"), Ok(-2.0));
        assert_eq!(evaluate_expr("5–3"), Ok(2.0));
        assert_eq!(evaluate_expr("5×−3"), Ok(-15.0));
        assert_eq!(evaluate_expr("10 ÷ 4"), Ok(2.5));
    }

    #[test]
    fn non_ascii_text_is_an_error_not_a_panic() {
        assert_eq!(
            evaluate_expr("€5+3"),
            Err("Invalid number: '€5'".to_string())
        );
        assert!(evaluate_expr("3+é").is_err());
        assert!(evaluate_expr("🧮").is_err());
    }

    #[test]
    fn random_text_never_panics() {
        // A fixed-seed generator, so a failure is repeatable and the crate
        // stays free of dependencies.
        let alphabet: Vec<char> = "0159.+-*/% e€−×÷–é🧮\u{0}\u{301}".chars().collect();
        let mut seed: u64 = 0x5eed;
        for _ in 0..200_000 {
            let mut text = String::new();
            for _ in 0..(seed >> 40) % 10 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                text.push(alphabet[(seed >> 33) as usize % alphabet.len()]);
            }
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let _ = evaluate_expr(&text);
        }
    }

    #[test]
    fn spaces_do_not_change_the_meaning_of_minus() {
        for (expr, want) in [
            ("5 * -3", -15.0),
            ("5  /  -2", -2.5),
            ("5 + -3", 2.0),
            ("5 - -3", 8.0),
            (" -5-3", -8.0),
            ("  -5 + 3  ", -2.0),
            ("5 -3", 2.0), // still a subtraction
            ("5 - 3", 2.0),
            ("5 × −3", -15.0),
        ] {
            assert_eq!(evaluate_expr(expr), Ok(want), "{expr}");
        }
    }

    #[test]
    fn format_result_rounds_noise_but_keeps_whole_numbers() {
        for (n, want) in [
            (0.1 + 0.2, "0.3"),
            (0.3 - 0.1, "0.2"),
            (1.0 / 3.0, "0.3333333333"),
            (7.0, "7"),
            (-0.0, "0"),
            (1e-11, "1e-11"),
            (2_251_799_813_685_248.0, "2251799813685248"),
            (-9_007_199_254_740_992.0, "-9007199254740992"),
            (1e20, "1e20"),
        ] {
            assert_eq!(format_result(n), want);
        }
    }

    #[test]
    fn divide_by_zero_expr() {
        assert_eq!(evaluate_expr("5/0"), Ok(0.0));
    }

    #[test]
    fn divide_by_small_decimal_is_unaffected() {
        let result = evaluate_expr("5/0.01153").unwrap();
        assert!(result > 400.0 && result < 450.0); // ~433.65, well away from 0
    }

    #[test]
    fn engine_chain() {
        let mut c = CalcEngine::new();
        c.input_digit('3');
        c.input_operator(Op::Add);
        c.input_digit('4');
        c.equals();
        assert_eq!(c.display(), "7");
    }

    #[test]
    fn engine_chained_ops() {
        // 5 + 2 * 3 evaluated left-to-right (no precedence), like a
        // simple physical calculator: (5+2)=7, then 7*3=21.
        let mut c = CalcEngine::new();
        c.input_digit('5');
        c.input_operator(Op::Add);
        c.input_digit('2');
        c.input_operator(Op::Mul);
        c.input_digit('3');
        c.equals();
        assert_eq!(c.display(), "21");
    }

    #[test]
    fn engine_divide_by_zero() {
        let mut c = CalcEngine::new();
        c.input_digit('5');
        c.input_operator(Op::Div);
        c.input_digit('0');
        c.equals();
        assert!(c.error.is_none());
        assert_eq!(c.display(), "0");
    }

    /// Press a run of keys: digits, `.`, `+-*/`, `m` (modulo), `%`, `=`,
    /// `s` (sign), `b` (backspace), `c` (clear).
    fn press(keys: &str) -> CalcEngine {
        let mut c = CalcEngine::new();
        for k in keys.chars() {
            match k {
                '.' => c.input_dot(),
                '+' => c.input_operator(Op::Add),
                '-' => c.input_operator(Op::Sub),
                '*' => c.input_operator(Op::Mul),
                '/' => c.input_operator(Op::Div),
                'm' => c.input_operator(Op::Rem),
                '%' => c.percent(),
                '=' => c.equals(),
                's' => c.toggle_sign(),
                'b' => c.backspace(),
                'c' => c.clear(),
                d => c.input_digit(d),
            }
        }
        c
    }

    #[test]
    fn engine_second_operator_replaces_the_first() {
        for (keys, want) in [
            ("5+*3=", "15"),
            ("5-+3=", "8"),
            ("5+-*/m3=", "2"),
            ("5++3=", "8"),
            ("5+b*3=", "15"),   // backspace does nothing after an operator
            ("2+3+*4=", "20"),  // the finished 2+3 is kept
            ("5+3=+*2=", "16"), // carrying on from a result
            ("9+*c5+3=", "8"),  // clear forgets the pending operator
        ] {
            assert_eq!(press(keys).display(), want, "{keys}");
        }
        assert_eq!(press("5+*").pending_op(), Some(Op::Mul));
        assert_eq!(press("5+*").display(), "5");
    }

    #[test]
    fn engine_operator_still_calculates_once_a_number_is_entered() {
        for (keys, want) in [
            ("5+2*", "7"),
            ("5+0*", "5"),
            ("5+.5*", "5.5"),
            ("200+10%+", "200.1"), // a percentage counts as an entered number
            ("5+%*", "5.05"),
            ("5+=", "10"), // `=` straight after an operator reuses the number
        ] {
            assert_eq!(press(keys).display(), want, "{keys}");
        }
    }

    #[test]
    fn engine_tiny_results_are_not_shown_as_zero() {
        for (keys, want) in [
            ("1/100000000000=", "1e-11"),
            ("1s/100000000000=", "-1e-11"),
            ("1/3000000000=", "3.333333333e-10"),
            ("1/1000000=", "0.000001"),
            ("1/30000=", "0.00003333333333"),
            ("5/100000=", "0.00005"),
            ("1/3=", "0.3333333333"),
            ("2/3=", "0.6666666667"),
            ("1/8=", "0.125"),
            ("0*5=", "0"),
            ("0*s5=", "0"),
        ] {
            assert_eq!(press(keys).display(), want, "{keys}");
        }
    }

    #[test]
    fn engine_carries_on_from_the_exact_result() {
        for (keys, want) in [
            ("1/3=*3=", "1"),
            ("2/3=*3=", "2"),
            ("1/3=s*3=", "-1"),
            ("1/3=ss*3=", "1"),
            ("1/3%=*3=", "100"),
            ("1/100000000000=*100000000000=", "1"),
            ("1/3+=*3=", "2"), // `=` reusing a running result
            ("1/3=5", "5"),    // typing forgets it
            ("1/3=5*3=", "15"),
            ("1/3=c*3=", "0"),
        ] {
            assert_eq!(press(keys).display(), want, "{keys}");
        }
    }

    #[test]
    fn engine_hides_rounding_noise_but_not_real_differences() {
        assert_eq!(press("0.1+0.2-0.3=").display(), "0");
        assert_eq!(press("0.1+0.2=-0.3=").display(), "0");
        assert_eq!(press("1.1*3-3.3=").display(), "0");

        // The closest numbers that can be typed still differ.
        for (a, b, gap) in [
            (0.123456789012346, 0.123456789012345, 1e-15),
            (99999999999999.9, 99999999999999.8, 0.1),
            (9.99999999999999, 9.99999999999998, 1e-14),
        ] {
            let result = calculate(Op::Sub, a, b).unwrap();
            assert!((result / gap - 1.0).abs() < 0.2, "{a} - {b} = {result}");
        }

        // Whole numbers are exact, even where one is a tiny part of the other.
        let big = 8999999999999991.0;
        assert_eq!(calculate(Op::Sub, big + 1.0, big), Ok(1.0));
    }

    #[test]
    fn engine_too_large_is_an_error_until_a_fresh_start() {
        // Square 1e14 until it passes the limit of about 1.8e308.
        let overflow = || {
            let mut c = press("100000000000000");
            for _ in 0..5 {
                c.input_operator(Op::Mul);
                c.equals();
            }
            c
        };
        assert_eq!(overflow().error.as_deref(), Some("Too large"));

        // Nothing here has a number to work on, so the message stays.
        let mut c = overflow();
        c.input_operator(Op::Add);
        c.equals();
        c.percent();
        c.toggle_sign();
        assert_eq!(c.error.as_deref(), Some("Too large"));
        assert_eq!(c.pending_op(), None);

        type Key = fn(&mut CalcEngine);
        let fresh: [(Key, &str); 4] = [
            (|c| c.input_digit('7'), "7"),
            (|c| c.input_dot(), "0."),
            (|c| c.clear(), "0"),
            (|c| c.backspace(), "0"),
        ];
        for (key, want) in fresh {
            let mut c = overflow();
            key(&mut c);
            assert_eq!(c.error, None);
            assert_eq!(c.display(), want);
        }
    }

    #[test]
    fn too_large_expr() {
        assert_eq!(evaluate_expr("1e308*10"), Err("Too large".to_string()));
        assert_eq!(
            evaluate_expr("1e999+1"),
            Err("Number is too large: '1e999'".to_string())
        );
        for word in ["inf+1", "nan+1", "1+infinity"] {
            assert!(evaluate_expr(word)
                .unwrap_err()
                .starts_with("Invalid number"));
        }
    }

    #[test]
    fn engine_sign_before_the_number() {
        for (keys, want) in [
            ("5+s", "-0"), // shows that the sign was taken
            ("5+s3", "-3"),
            ("5+s3=", "2"),
            ("5*s3=", "-15"),
            ("5+3s=", "2"), // sign after the number still works
            ("s5", "-5"),
            ("s5+3=", "-2"),
            ("s.5", "-0.5"),
            ("s05", "-5"),
            ("5+ss3=", "8"), // pressed twice cancels out
            ("5+sss3=", "2"),
            ("5+sb3=", "8"), // so does backspace
            ("5+s*", "5"),   // changed my mind: the sign is dropped too
            ("5+s*3=", "15"),
            ("5+3=s", "-8"), // a result gets negated
            ("5+3=s+1=", "-7"),
            ("5-5=s3", "-3"), // unless it is zero
            ("50%s", "-0.5"),
            ("5+s=", "5"),
            ("sc5", "5"),
        ] {
            assert_eq!(press(keys).display(), want, "{keys}");
        }
    }

    #[test]
    fn engine_typing_stops_at_max_digits() {
        for (keys, want) in [
            ("12345678901234567890", "123456789012345"),
            ("0.12345678901234567890", "0.123456789012345"),
            ("1234567.12345678901", "1234567.12345678"),
            ("123456789012345s6", "-123456789012345"), // the sign isn't a digit
            ("1234567890123456b7", "123456789012347"), // backspace makes room
            ("123456789012345+9", "9"),                // each number starts afresh
            ("123456789012345=9", "9"),
        ] {
            assert_eq!(press(keys).display(), want, "{keys}");
        }
    }

    #[test]
    fn engine_huge_results_use_scientific_notation() {
        assert_eq!(press("999999999999999+0=").display(), "999999999999999");
        assert_eq!(press("999999999999999+1=").display(), "1e15");
        assert_eq!(press("999999999999999s-1=").display(), "-1e15");
        // Carrying on from one must not lose precision or misread it.
        assert_eq!(press("999999999999999+1=-1=").display(), "999999999999999");
        assert_eq!(press("999999999999999+1=s").display(), "-1e15");
        assert_eq!(press("999999999999999+1=5").display(), "5");
    }

    #[test]
    fn engine_percent_then_digit_starts_a_new_number() {
        let mut c = CalcEngine::new();
        c.input_digit('5');
        c.input_digit('0');
        c.percent();
        assert_eq!(c.display(), "0.5");
        c.input_digit('5');
        assert_eq!(c.display(), "5");
    }

    #[test]
    fn engine_percent_as_second_operand() {
        // 8 * 50% = 4: the pending operator must survive the percent press.
        let mut c = CalcEngine::new();
        c.input_digit('8');
        c.input_operator(Op::Mul);
        c.input_digit('5');
        c.input_digit('0');
        c.percent();
        c.equals();
        assert_eq!(c.display(), "4");
    }

    #[test]
    fn engine_backspace_and_sign() {
        let mut c = CalcEngine::new();
        c.input_digit('1');
        c.input_digit('2');
        c.input_digit('3');
        c.backspace();
        assert_eq!(c.display(), "12");
        c.toggle_sign();
        assert_eq!(c.display(), "-12");
    }
}
