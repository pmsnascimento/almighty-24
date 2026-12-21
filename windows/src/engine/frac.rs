//! Exact fraction. Always reduced, denominator always positive.
use std::cmp::Ordering;
use std::fmt;

/// An exact fraction. It is always reduced and the bottom number is positive.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Frac {
    pub num: i64,
    pub den: i64,
}

/// The biggest number that divides both numbers.
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Fraction math: make, add, subtract, multiply and divide.
impl Frac {
    pub const ZERO: Frac = Frac { num: 0, den: 1 };

    /// Makes a reduced fraction. The bottom number must not be zero.
    pub fn new(n: i64, d: i64) -> Frac {
        assert!(d != 0, "zero denominator");
        let g = match gcd(n.abs(), d.abs()) { 0 => 1, g => g };
        let s = if d < 0 { -1 } else { 1 };
        Frac { num: s * n / g, den: s * d / g }
    }

    /// A whole number as a fraction.
    pub fn int(n: i64) -> Frac { Frac { num: n, den: 1 } }
    /// True when the fraction is a whole number.
    pub fn is_int(&self) -> bool { self.den == 1 }
    /// True when the value is below zero.
    pub fn is_negative(&self) -> bool { self.num < 0 }
    /// Sum of two fractions.
    pub fn add(self, o: Frac) -> Frac { Frac::new(self.num * o.den + o.num * self.den, self.den * o.den) }
    /// Difference of two fractions.
    pub fn sub(self, o: Frac) -> Frac { Frac::new(self.num * o.den - o.num * self.den, self.den * o.den) }
    /// Product of two fractions.
    pub fn mul(self, o: Frac) -> Frac { Frac::new(self.num * o.num, self.den * o.den) }
    /// None when dividing by zero.
    pub fn div(self, o: Frac) -> Option<Frac> {
        if o.num == 0 { None } else { Some(Frac::new(self.num * o.den, self.den * o.num)) }
    }
}

/// Fractions can be compared.
impl PartialOrd for Frac {
    /// Same as `cmp`, because every pair of fractions can be compared.
    fn partial_cmp(&self, o: &Frac) -> Option<Ordering> { Some(self.cmp(o)) }
}
/// Fractions have a full order.
impl Ord for Frac {
    /// Compares by cross multiplying, so there is no rounding.
    fn cmp(&self, o: &Frac) -> Ordering { (self.num * o.den).cmp(&(o.num * self.den)) }
}
/// Shows "3" for a whole number and "1/2" for others.
impl fmt::Display for Frac {
    /// Writes the fraction as text.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.den == 1 { write!(f, "{}", self.num) } else { write!(f, "{}/{}", self.num, self.den) }
    }
}
