//! Expression tree of a solution.
use super::frac::Frac;
use std::fmt;
use std::rc::Rc;

/// The four math operations.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Op { Add, Sub, Mul, Div }

/// Facts about operations and how to run them.
impl Op {
    pub const ALL: [Op; 4] = [Op::Add, Op::Sub, Op::Mul, Op::Div];
    /// The sign shown on screen.
    pub fn symbol(self) -> char { match self { Op::Add => '+', Op::Sub => '-', Op::Mul => '×', Op::Div => '÷' } }
    /// True when the order of the two numbers does not matter (add and multiply).
    pub fn commutative(self) -> bool { matches!(self, Op::Add | Op::Mul) }
    /// Reads an operation from its name in the data files, like "add".
    pub fn from_name(s: &str) -> Option<Op> {
        match s { "add" => Some(Op::Add), "sub" => Some(Op::Sub), "mul" => Some(Op::Mul), "div" => Some(Op::Div), _ => None }
    }
    /// Does the math. Returns None when dividing by zero.
    pub fn apply(self, a: Frac, b: Frac) -> Option<Frac> {
        match self { Op::Add => Some(a.add(b)), Op::Sub => Some(a.sub(b)), Op::Mul => Some(a.mul(b)), Op::Div => a.div(b) }
    }
}

/// A math expression: a card number, or two expressions joined by an operation. The value is kept with each part.
#[derive(Debug)]
pub enum Expr {
    Leaf { n: i32, value: Frac },
    Bin { op: Op, left: Rc<Expr>, right: Rc<Expr>, value: Frac },
}

pub type E = Rc<Expr>;

/// Making and reading expressions.
impl Expr {
    /// An expression that is just a card number.
    pub fn leaf(n: i32) -> E { Rc::new(Expr::Leaf { n, value: Frac::int(n as i64) }) }

    /// Joins two expressions with an operation. None when the math is not possible.
    pub fn bin(op: Op, l: &E, r: &E) -> Option<E> {
        let value = op.apply(l.value(), r.value())?;
        Some(Rc::new(Expr::Bin { op, left: l.clone(), right: r.clone(), value }))
    }

    /// The value of the expression.
    pub fn value(&self) -> Frac {
        match self { Expr::Leaf { value, .. } | Expr::Bin { value, .. } => *value }
    }

    /// Leaves in left-to-right order.
    pub fn leaves(&self) -> Vec<i32> {
        match self {
            Expr::Leaf { n, .. } => vec![*n],
            Expr::Bin { left, right, .. } => { let mut v = left.leaves(); v.extend(right.leaves()); v }
        }
    }

    /// Operation nodes, children first.
    pub fn nodes(self: &Rc<Self>) -> Vec<E> {
        match &**self {
            Expr::Leaf { .. } => vec![],
            Expr::Bin { left, right, .. } => { let mut v = left.nodes(); v.extend(right.nodes()); v.push(self.clone()); v }
        }
    }

    /// Text used to count distinct solutions: sums and products are flattened and sorted.
    pub fn canonical(&self) -> String {
        match self {
            Expr::Leaf { n, .. } => n.to_string(),
            Expr::Bin { op, left, right, .. } => {
                if op.commutative() {
                    let mut parts = Vec::new();
                    self.collect(*op, &mut parts);
                    parts.sort();
                    format!("({})", parts.join(&op.symbol().to_string()))
                } else {
                    format!("({}{}{})", left.canonical(), op.symbol(), right.canonical())
                }
            }
        }
    }

    /// Gathers the parts that are joined by the same operation `o` into one flat list, as text.
    fn collect(&self, o: Op, out: &mut Vec<String>) {
        match self {
            Expr::Bin { op, left, right, .. } if *op == o => { left.collect(o, out); right.collect(o, out); }
            _ => out.push(self.canonical()),
        }
    }

    /// The expression as text, with brackets only where the order of math needs them.
    fn wrap(&self, op: Op, is_right: bool) -> String {
        match self {
            Expr::Leaf { .. } => self.to_string(),
            Expr::Bin { op: eo, .. } => {
                let needs = match op {
                    Op::Mul | Op::Div => matches!(eo, Op::Add | Op::Sub) || (is_right && matches!(eo, Op::Mul | Op::Div)),
                    Op::Sub => is_right && matches!(eo, Op::Add | Op::Sub),
                    Op::Add => false,
                };
                if needs { format!("({})", self) } else { self.to_string() }
            }
        }
    }
}

/// Shows the expression in school style, like "(3 + 5) × 3".
impl fmt::Display for Expr {
    /// Writes the expression as text.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Expr::Leaf { n, .. } => write!(f, "{}", n),
            Expr::Bin { op, left, right, .. } => write!(f, "{} {} {}", left.wrap(*op, false), op.symbol(), right.wrap(*op, true)),
        }
    }
}
