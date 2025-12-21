use std::cmp::Ordering;

use crate::rational::Rational;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExprOrigin {
    Start,
    AfterBinary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Sqrt,
    Cbrt,
    Fact,
    DoubleFact,
    Subfact,
    Gamma,
    Inv,
    Pct,
    Sqr,
    Cube,
    Dec,
    RepeatTail,
    RepeatBlock,
}

impl UnaryOp {
    pub fn op_cost(self) -> i32 {
        match self {
            Self::Sqrt => 3,
            Self::Cbrt => 4,
            Self::Fact => 6,
            Self::DoubleFact => 7,
            Self::Subfact => 7,
            Self::Gamma => 6,
            Self::Inv => 3,
            Self::Pct => 4,
            Self::Sqr => 3,
            Self::Cube => 4,
            Self::Dec => 2,
            Self::RepeatTail => 3,
            Self::RepeatBlock => 3,
        }
    }

    pub fn apply(self, inner: &Expr) -> Option<Rational> {
        match self {
            Self::Sqrt => inner.value.checked_nth_root_int(2),
            Self::Cbrt => inner.value.checked_nth_root_int(3),
            Self::Fact => factorial(inner.value),
            Self::DoubleFact => double_factorial(inner.value),
            Self::Subfact => subfactorial(inner.value),
            Self::Gamma => gamma(inner.value),
            Self::Inv => inner.value.checked_pow_int(-1),
            Self::Pct => inner.value.checked_div(Rational::from_i64(100)),
            Self::Sqr => inner.value.checked_mul(inner.value),
            Self::Cube => inner.value.checked_pow_int(3),
            Self::Dec => leading_decimal(inner),
            Self::RepeatTail => repeating_decimal_tail(inner),
            Self::RepeatBlock => repeating_decimal_block(inner),
        }
    }

    pub fn render(self, inner: &Expr) -> String {
        match self {
            Self::Sqrt => format!("sqrt({})", inner.rendered()),
            Self::Cbrt => format!("cbrt({})", inner.rendered()),
            Self::Fact => match &inner.kind {
                ExprKind::Lit { .. } => format!("{}!", inner.rendered()),
                ExprKind::Unary { .. } | ExprKind::Bin { .. } => format!("({})!", inner.rendered()),
            },
            Self::DoubleFact => match &inner.kind {
                ExprKind::Lit { .. } => format!("{}!!", inner.rendered()),
                ExprKind::Unary { .. } | ExprKind::Bin { .. } => {
                    format!("({})!!", inner.rendered())
                }
            },
            Self::Subfact => match &inner.kind {
                ExprKind::Lit { .. } => format!("!{}", inner.rendered()),
                ExprKind::Unary { .. } | ExprKind::Bin { .. } => format!("!({})", inner.rendered()),
            },
            Self::Gamma => format!("gamma({})", inner.rendered()),
            Self::Inv => format!("inv({})", inner.rendered()),
            Self::Pct => match &inner.kind {
                ExprKind::Lit { .. } => format!("{}%", inner.rendered()),
                ExprKind::Unary { .. } | ExprKind::Bin { .. } => format!("({})%", inner.rendered()),
            },
            Self::Sqr => format!("sqr({})", inner.rendered()),
            Self::Cube => format!("cube({})", inner.rendered()),
            Self::Dec => format!(".{}", inner.rendered()),
            Self::RepeatTail => format!(".{}r", inner.rendered()),
            Self::RepeatBlock => format!(".({})r", inner.rendered()),
        }
    }
}

fn leading_decimal(inner: &Expr) -> Option<Rational> {
    let digits = inner.as_lit_text()?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    let ten_pow = pow10_i64(digits.len())?;
    let denom = Rational::from_i64(ten_pow);
    inner.value.checked_div(denom)
}

fn repeating_decimal_tail(inner: &Expr) -> Option<Rational> {
    let digits = inner.as_lit_text()?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    let len = digits.len();
    let n = inner.value.to_i64_if_integer()?;

    let prefix = n / 10;
    let last = n % 10;

    let prefix_r = Rational::from_i64(prefix);
    let last_r = Rational::from_i64(last).checked_div(Rational::from_i64(9))?;
    let sum = prefix_r.checked_add(last_r)?;

    let scale = pow10_i64(len.saturating_sub(1))?;
    sum.checked_div(Rational::from_i64(scale))
}

fn repeating_decimal_block(inner: &Expr) -> Option<Rational> {
    let digits = inner.as_lit_text()?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    let ten_pow = pow10_i64(digits.len())?;
    let denom_i64 = ten_pow.checked_sub(1)?;
    if denom_i64 == 0 {
        return None;
    }
    let denom = Rational::from_i64(denom_i64);
    inner.value.checked_div(denom)
}

fn pow10_i64(len: usize) -> Option<i64> {
    let exp: u32 = len.try_into().ok()?;
    10_i64.checked_pow(exp)
}

fn factorial(value: Rational) -> Option<Rational> {
    const MAX_N: i64 = 20;

    let n = value.to_i64_if_integer()?;
    if !(0..=MAX_N).contains(&n) {
        return None;
    }

    let mut acc: i128 = 1;
    for k in 2..=n {
        acc = acc.checked_mul(k as i128)?;
    }

    let acc = i64::try_from(acc).ok()?;
    Some(Rational::from_i64(acc))
}

fn double_factorial(value: Rational) -> Option<Rational> {
    const MAX_N: i64 = 20;

    let n = value.to_i64_if_integer()?;
    if !(0..=MAX_N).contains(&n) {
        return None;
    }

    let mut acc: i128 = 1;
    let mut k = n;
    while k > 1 {
        acc = acc.checked_mul(k as i128)?;
        k -= 2;
    }

    let acc = i64::try_from(acc).ok()?;
    Some(Rational::from_i64(acc))
}

fn subfactorial(value: Rational) -> Option<Rational> {
    // Derangements, aka subfactorial: !n
    //
    // Values grow quickly; keep a small cap and stay within i64 to fit our
    // current Rational constructor.
    const MAX_N: i64 = 20;

    let n = value.to_i64_if_integer()?;
    if !(0..=MAX_N).contains(&n) {
        return None;
    }

    // Recurrence:
    // !0 = 1
    // !1 = 0
    // !n = (n-1) * (!(n-1) + !(n-2))
    let mut d0: i128 = 1;
    if n == 0 {
        return Some(Rational::from_i64(1));
    }
    let mut d1: i128 = 0;
    if n == 1 {
        return Some(Rational::from_i64(0));
    }

    for k in 2..=n {
        let next = (k as i128 - 1).checked_mul(d1.checked_add(d0)?)?;
        d0 = d1;
        d1 = next;
    }

    let out = i64::try_from(d1).ok()?;
    Some(Rational::from_i64(out))
}

fn gamma(value: Rational) -> Option<Rational> {
    // For positive integers: Γ(n) = (n - 1)!
    let n = value.to_i64_if_integer()?;
    if n <= 0 {
        return None;
    }

    factorial(Rational::from_i64(n - 1))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Root,
}

impl BinOp {
    pub fn is_commutative(self) -> bool {
        matches!(self, Self::Add | Self::Mul)
    }

    pub fn precedence(self) -> u8 {
        match self {
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
            Self::Pow => 3,
            Self::Root => 4,
        }
    }

    pub fn op_cost(self) -> i32 {
        match self {
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
            Self::Pow => 4,
            Self::Root => 5,
        }
    }

    pub fn symbol(self) -> char {
        match self {
            Self::Add => '+',
            Self::Sub => '-',
            Self::Mul => '*',
            Self::Div => '/',
            Self::Pow => '^',
            Self::Root => '?',
        }
    }

    pub fn apply(self, left: Rational, right: Rational) -> Option<Rational> {
        match self {
            Self::Add => left.checked_add(right),
            Self::Sub => left.checked_sub(right),
            Self::Mul => left.checked_mul(right),
            Self::Div => left.checked_div(right),
            Self::Pow => {
                const MAX_ABS_POW_EXP: i64 = 12;
                let exp = right.to_i64_if_integer()?;
                if exp.abs() > MAX_ABS_POW_EXP {
                    return None;
                }
                left.checked_pow_int(exp)
            }
            Self::Root => {
                const MAX_ROOT_DEGREE: i64 = 12;
                let n = left.to_i64_if_integer()?;
                if !(2..=MAX_ROOT_DEGREE).contains(&n) {
                    return None;
                }
                right.checked_nth_root_int(n)
            }
        }
    }
}

#[derive(Clone, Debug)]
enum ExprKind {
    Lit {
        text: String,
    },
    Unary {
        op: UnaryOp,
        inner: Box<Expr>,
    },
    Bin {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

#[derive(Clone, Debug)]
pub struct Expr {
    kind: ExprKind,
    value: Rational,
    op_cost: i32,
    rendered: String,
    origin: ExprOrigin,
}

impl Expr {
    pub fn lit(text: String, value: Rational) -> Self {
        Self {
            kind: ExprKind::Lit { text: text.clone() },
            value,
            op_cost: 0,
            rendered: text,
            origin: ExprOrigin::Start,
        }
    }

    pub fn unary(op: UnaryOp, inner: Expr, value: Rational, origin: ExprOrigin) -> Self {
        let rendered = op.render(&inner);
        let op_cost = inner.op_cost + op.op_cost();
        Self {
            kind: ExprKind::Unary {
                op,
                inner: Box::new(inner),
            },
            value,
            op_cost,
            rendered,
            origin,
        }
    }

    pub fn bin(op: BinOp, left: Expr, right: Expr, value: Rational) -> Self {
        let rendered = render_bin(op, &left, &right);
        let op_cost = left.op_cost + right.op_cost + op.op_cost();
        Self {
            kind: ExprKind::Bin {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            value,
            op_cost,
            rendered,
            origin: ExprOrigin::AfterBinary,
        }
    }

    pub fn value(&self) -> Rational {
        self.value
    }

    pub fn op_cost(&self) -> i32 {
        self.op_cost
    }

    pub fn rendered(&self) -> &str {
        &self.rendered
    }

    pub fn origin(&self) -> ExprOrigin {
        self.origin
    }

    pub fn as_lit_text(&self) -> Option<&str> {
        match &self.kind {
            ExprKind::Lit { text } => Some(text),
            ExprKind::Unary { .. } | ExprKind::Bin { .. } => None,
        }
    }

    pub fn as_bin(&self) -> Option<(BinOp, &Expr, &Expr)> {
        match &self.kind {
            ExprKind::Bin { op, left, right } => Some((*op, left, right)),
            ExprKind::Lit { .. } | ExprKind::Unary { .. } => None,
        }
    }

    pub fn as_unary(&self) -> Option<(UnaryOp, &Expr)> {
        match &self.kind {
            ExprKind::Unary { op, inner } => Some((*op, inner)),
            ExprKind::Lit { .. } | ExprKind::Bin { .. } => None,
        }
    }

    pub fn sort_key(&self) -> (i32, usize, &str, ExprOrigin) {
        (
            self.op_cost,
            self.rendered.len(),
            self.rendered.as_str(),
            self.origin,
        )
    }

    pub fn cmp_score_then_render(&self, other: &Self) -> Ordering {
        self.sort_key().cmp(&other.sort_key())
    }
}

fn render_bin(op: BinOp, left: &Expr, right: &Expr) -> String {
    if op == BinOp::Root {
        return format!("root({},{})", left.rendered(), right.rendered());
    }

    let mut out = String::new();

    let l = render_child(left, op, ChildSide::Left);
    let r = render_child(right, op, ChildSide::Right);

    out.push_str(&l);
    out.push(op.symbol());
    out.push_str(&r);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChildSide {
    Left,
    Right,
}

fn precedence(expr: &Expr) -> u8 {
    match &expr.kind {
        ExprKind::Lit { .. } => 5,
        ExprKind::Unary { .. } => 5,
        ExprKind::Bin { op, .. } => op.precedence(),
    }
}

fn render_child(child: &Expr, parent_op: BinOp, side: ChildSide) -> String {
    let child_prec = precedence(child);
    let parent_prec = parent_op.precedence();

    let needs_parens = match parent_op {
        BinOp::Pow => match side {
            // Exponentiation is right-associative, so `(a^b)^c` must be parenthesized,
            // while `a^(b^c)` can be printed as `a^b^c`.
            ChildSide::Left => child_prec <= parent_prec,
            ChildSide::Right => child_prec < parent_prec,
        },
        _ => match side {
            ChildSide::Left => child_prec < parent_prec,
            ChildSide::Right => {
                child_prec < parent_prec
                    || (child_prec == parent_prec && matches!(parent_op, BinOp::Sub | BinOp::Div))
            }
        },
    };

    if needs_parens {
        format!("({})", child.rendered())
    } else {
        child.rendered().to_string()
    }
}
