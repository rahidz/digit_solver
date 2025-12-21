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

    pub fn checked_pow_int(self, exp: i64) -> Option<Self> {
        // Avoid the ambiguous/undesirable 0^0 case.
        if exp == 0 {
            return (self.numer != 0).then_some(Self { numer: 1, denom: 1 });
        }

        if exp < 0 {
            if self.numer == 0 {
                return None;
            }
            return self.checked_inv()?.checked_pow_int(-exp);
        }

        let exp: u32 = u32::try_from(exp).ok()?;
        let numer = checked_pow_i128(self.numer, exp)?;
        let denom = checked_pow_i128(self.denom, exp)?;
        Some(Self::new(numer, denom))
    }

    pub fn checked_nth_root_int(self, n: i64) -> Option<Self> {
        let n: u32 = u32::try_from(n).ok()?;
        if n == 0 {
            return None;
        }
        if n == 1 {
            return Some(self);
        }

        let numer = int_nth_root_exact(self.numer, n)?;
        let denom = int_nth_root_exact(self.denom, n)?;
        Some(Self::new(numer, denom))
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

    fn checked_inv(self) -> Option<Self> {
        if self.numer == 0 {
            return None;
        }
        Some(Self::new(self.denom, self.numer))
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

fn checked_pow_i128(mut base: i128, exp: u32) -> Option<i128> {
    if exp == 0 {
        return Some(1);
    }

    let mut acc: i128 = 1;
    let mut e = exp;
    while e > 0 {
        if (e & 1) == 1 {
            acc = acc.checked_mul(base)?;
        }
        e >>= 1;
        if e > 0 {
            base = base.checked_mul(base)?;
        }
    }
    Some(acc)
}

fn int_nth_root_exact(value: i128, n: u32) -> Option<i128> {
    if n == 0 {
        return None;
    }
    if value == 0 {
        return Some(0);
    }
    if value == 1 {
        return Some(1);
    }

    if value < 0 {
        if n.is_multiple_of(2) {
            return None;
        }
        let r = int_nth_root_exact(-value, n)?;
        return Some(-r);
    }

    let target = value;
    let mut lo: i128 = 0;
    let mut hi: i128 = target + 1;

    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        match cmp_pow_i128(mid, n, target) {
            std::cmp::Ordering::Less => lo = mid,
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Greater => hi = mid,
        }
    }

    None
}

fn cmp_pow_i128(base: i128, exp: u32, target: i128) -> std::cmp::Ordering {
    debug_assert!(target >= 0);
    debug_assert!(base >= 0);

    let mut acc: i128 = 1;
    for _ in 0..exp {
        match acc.checked_mul(base) {
            Some(v) => {
                acc = v;
                if acc > target {
                    return std::cmp::Ordering::Greater;
                }
            }
            None => return std::cmp::Ordering::Greater,
        }
    }
    acc.cmp(&target)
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
