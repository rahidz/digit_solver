use std::cmp::Ordering;

use crate::rational::Rational;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl BinOp {
    pub fn is_commutative(self) -> bool {
        matches!(self, Self::Add | Self::Mul)
    }

    pub fn precedence(self) -> u8 {
        match self {
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
        }
    }

    pub fn op_cost(self) -> i32 {
        match self {
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
        }
    }

    pub fn symbol(self) -> char {
        match self {
            Self::Add => '+',
            Self::Sub => '-',
            Self::Mul => '*',
            Self::Div => '/',
        }
    }

    pub fn apply(self, left: Rational, right: Rational) -> Option<Rational> {
        match self {
            Self::Add => left.checked_add(right),
            Self::Sub => left.checked_sub(right),
            Self::Mul => left.checked_mul(right),
            Self::Div => left.checked_div(right),
        }
    }
}

#[derive(Clone, Debug)]
enum ExprKind {
    Lit {
        text: String,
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
}

impl Expr {
    pub fn lit(text: String, value: Rational) -> Self {
        Self {
            kind: ExprKind::Lit { text: text.clone() },
            value,
            op_cost: 0,
            rendered: text,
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

    pub fn as_lit_text(&self) -> Option<&str> {
        match &self.kind {
            ExprKind::Lit { text } => Some(text),
            ExprKind::Bin { .. } => None,
        }
    }

    pub fn as_bin(&self) -> Option<(BinOp, &Expr, &Expr)> {
        match &self.kind {
            ExprKind::Bin { op, left, right } => Some((*op, left, right)),
            ExprKind::Lit { .. } => None,
        }
    }

    pub fn sort_key(&self) -> (i32, usize, &str) {
        (self.op_cost, self.rendered.len(), self.rendered.as_str())
    }

    pub fn cmp_score_then_render(&self, other: &Self) -> Ordering {
        self.sort_key().cmp(&other.sort_key())
    }
}

fn render_bin(op: BinOp, left: &Expr, right: &Expr) -> String {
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
        ExprKind::Lit { .. } => 3,
        ExprKind::Bin { op, .. } => op.precedence(),
    }
}

fn render_child(child: &Expr, parent_op: BinOp, side: ChildSide) -> String {
    let child_prec = precedence(child);
    let parent_prec = parent_op.precedence();

    let needs_parens = match side {
        ChildSide::Left => child_prec < parent_prec,
        ChildSide::Right => {
            child_prec < parent_prec
                || (child_prec == parent_prec && matches!(parent_op, BinOp::Sub | BinOp::Div))
        }
    };

    if needs_parens {
        format!("({})", child.rendered())
    } else {
        child.rendered().to_string()
    }
}
