use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug)]
pub struct Rational {
    numer: i128,
    denom: i128,
}

impl Rational {
    pub fn from_i64(n: i64) -> Self {
        Self {
            numer: n as i128,
            denom: 1,
        }
    }

    pub fn numer(&self) -> i128 {
        self.numer
    }

    pub fn denom(&self) -> i128 {
        self.denom
    }

    pub fn abs_numer(&self) -> i128 {
        self.numer.abs()
    }

    pub fn abs_denom(&self) -> i128 {
        self.denom
    }

    pub fn is_integer(&self) -> bool {
        self.denom == 1
    }

    pub fn to_i64_if_integer(&self) -> Option<i64> {
        if self.denom != 1 {
            return None;
        }
        i64::try_from(self.numer).ok()
    }

    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        let a = self;
        let b = rhs;
        let numer = a
            .numer
            .checked_mul(b.denom)?
            .checked_add(b.numer.checked_mul(a.denom)?)?;
        let denom = a.denom.checked_mul(b.denom)?;
        Some(Self::new(numer, denom))
    }

    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        let a = self;
        let b = rhs;
        let numer = a
            .numer
            .checked_mul(b.denom)?
            .checked_sub(b.numer.checked_mul(a.denom)?)?;
        let denom = a.denom.checked_mul(b.denom)?;
        Some(Self::new(numer, denom))
    }

    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        let a = self;
        let b = rhs;
        Some(Self::new(
            a.numer.checked_mul(b.numer)?,
            a.denom.checked_mul(b.denom)?,
        ))
    }

    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.numer == 0 {
            return None;
        }
        let a = self;
        let b = rhs;
        Some(Self::new(
            a.numer.checked_mul(b.denom)?,
            a.denom.checked_mul(b.numer)?,
        ))
    }

    fn new(mut numer: i128, mut denom: i128) -> Self {
        debug_assert!(denom != 0);
        if denom < 0 {
            numer = -numer;
            denom = -denom;
        }
        if numer == 0 {
            return Self { numer: 0, denom: 1 };
        }
        let g = gcd(numer.abs(), denom);
        Self {
            numer: numer / g,
            denom: denom / g,
        }
    }
}

impl PartialEq for Rational {
    fn eq(&self, other: &Self) -> bool {
        self.numer == other.numer && self.denom == other.denom
    }
}

impl Eq for Rational {}

impl Hash for Rational {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.numer.hash(state);
        self.denom.hash(state);
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare a/b and c/d by cross-multiplying.
        // This might overflow, but our solver prunes to manageable values, and
        // i128 gives plenty of headroom for MVP.
        let left = self.numer.saturating_mul(other.denom);
        let right = other.numer.saturating_mul(self.denom);
        left.cmp(&right)
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.denom == 1 {
            write!(f, "{}", self.numer)
        } else {
            write!(f, "{}/{}", self.numer, self.denom)
        }
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.abs()
}
