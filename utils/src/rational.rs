use crate::field::{Field, NormedField};
use std::cmp::Ordering;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

fn gcd(a: i64, b: i64) -> i64 {
    let mut a = a.abs();
    let mut b = b.abs();
    let mut r = a % b;

    while r != 0 {
        a = b;
        b = r;
        r = a % b;
    }
    return b;
}

#[derive(Debug, Clone, Copy)]
pub struct Rational {
    numerator: i64,
    denominator: i64, // should always be positive, but mixing i64 and u64 felt wrong
}

impl Rational {
    pub fn new(numerator: i64, denominator: i64) -> Self {
        if denominator == 0 {
            panic!("Cannot make a fraction with 0 denominator");
        }
        let mut output = Self {
            numerator: numerator * if denominator < 0 { -1 } else { 1 },
            denominator: denominator.abs(),
        };
        output.simplify();

        output
    }

    fn simplify(&mut self) {
        if self.numerator == 0 {
            self.denominator = 1;
            return;
        }
        let gcd = gcd(self.numerator, self.denominator);

        self.numerator /= gcd;
        self.denominator /= gcd;
    }

    pub fn get_numerator(&self) -> i64 {
        self.numerator
    }

    pub fn get_denominator(&self) -> i64 {
        self.denominator
    }
}

impl Eq for Rational {}
impl PartialEq for Rational {
    fn eq(&self, other: &Self) -> bool {
        self.numerator == other.numerator && self.denominator == other.denominator
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (self.numerator as i128 * other.denominator as i128)
            .partial_cmp(&(other.numerator as i128 * self.numerator as i128))
    }
}

impl Neg for Rational {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            numerator: self.numerator * -1,
            denominator: self.denominator,
        }
    }
}

impl Add for Rational {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        let gcd = gcd(self.denominator, rhs.denominator);
        let lhs_scale = rhs.denominator / gcd;
        let rhs_scale = self.denominator / gcd;
        let lcm = rhs_scale.strict_mul(rhs.denominator);
        let mut output = Self {
            numerator: self
                .numerator
                .strict_mul(lhs_scale)
                .strict_add(rhs.numerator.strict_mul(rhs_scale)),
            denominator: lcm,
        };
        output.simplify();
        output
    }
}

impl Sub for Rational {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        self + (-rhs)
    }
}

impl Mul for Rational {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        if self.numerator == 0 || rhs.numerator == 0 {
            return Self::ZERO;
        }
        let gcd1 = gcd(self.numerator, rhs.denominator);
        let gcd2 = gcd(rhs.numerator, self.denominator);

        Self {
            numerator: (self.numerator / gcd1).strict_mul(rhs.numerator / gcd2),
            denominator: (self.denominator / gcd2).strict_mul(rhs.denominator / gcd1),
        }
    }
}

impl Div for Rational {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        self * rhs.recip()
    }
}

impl AddAssign for Rational {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs
    }
}

impl SubAssign for Rational {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs
    }
}

impl MulAssign for Rational {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs
    }
}

impl DivAssign for Rational {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs
    }
}

impl Sum for Rational {
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = Self>,
    {
        iter.fold(Self::ZERO, |acc, x| acc + x)
    }
}

impl Field for Rational {
    const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };
    const ONE: Self = Self {
        numerator: 1,
        denominator: 1,
    };

    fn abs(self) -> Self {
        Self {
            numerator: self.numerator.abs(),
            denominator: self.denominator,
        }
    }

    fn recip(self) -> Self {
        if self.numerator == 0 {
            panic!("Tried to take the reciprocal of 0");
        }

        Self {
            numerator: self.denominator * if self.numerator < 0 { -1 } else { 1 },
            denominator: self.numerator.abs(),
        }
    }

    fn approx_eq(&self, other: &Self) -> bool {
        self == other
    }

    fn is_negligible(&self) -> bool {
        self == &Rational::ZERO
    }

    fn is_normal(&self) -> bool {
        // Positive denominator is guaranteed
        // Panics will be thrown on any overflow
        // There is no way for an abnormal state rational to exist
        true
    }
}

impl NormedField for Rational {
    fn norm(self) -> f64 {
        self.numerator as f64 / self.denominator as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialization_normal() {
        let fraction = Rational::new(1, 2);
        assert_eq!(fraction.numerator, 1);
        assert_eq!(fraction.denominator, 2);

        let fraction = Rational::new(2, 4);
        assert_eq!(fraction.numerator, 1);
        assert_eq!(fraction.denominator, 2);

        let fraction = Rational::new(-1, -2);
        assert_eq!(fraction.numerator, 1);
        assert_eq!(fraction.denominator, 2);
    }

    #[test]
    #[should_panic(expected = "Cannot make a fraction with 0 denominator")]
    fn initialization_fail() {
        let _ = Rational::new(1, 0);
    }

    #[test]
    fn equality() {
        let initial = Rational::new(5, 3);
        let target = Rational::new(505, 303);

        assert_eq!(initial, target);
    }

    #[test]
    fn constants() {
        let zero = Rational::new(0, 10);
        let one = Rational::new(5, 5);

        assert_eq!(zero, Rational::ZERO);
        assert_eq!(one, Rational::ONE);
    }

    #[test]
    fn neg() {
        let five = Rational::new(5, 1);
        let minus_five = Rational::new(-5, 1);
        assert_eq!(-five, minus_five);
        assert_eq!(-minus_five, five);
    }

    #[test]
    fn abs() {
        let five = Rational::new(5, 1);
        assert_eq!(five.abs(), five);

        let minus_five = -five;
        assert_eq!(minus_five.abs(), five);
    }

    #[test]
    fn pow() {
        let fraction = Rational::new(3, 2);
        assert_eq!(fraction.pow(0), Rational::ONE);
        assert_eq!(fraction.pow(1), fraction);
        assert_eq!(fraction.pow(2), Rational::new(9, 4));
        assert_eq!(fraction.pow(3), Rational::new(27, 8));
        assert_eq!(fraction.pow(4), Rational::new(81, 16));
        assert_eq!(fraction.pow(5), Rational::new(243, 32));
    }

    #[test]
    fn recip_success() {
        let fraction = Rational::new(3, 2);
        assert_eq!(fraction.recip(), Rational::new(2, 3));
        assert_eq!(fraction.recip().recip(), fraction);
    }

    #[test]
    #[should_panic(expected = "Tried to take the reciprocal of 0")]
    fn recip_fail() {
        let fraction = Rational::new(0, 2);
        _ = fraction.recip();
    }

    #[test]
    fn tolerant_eq() {
        let half = Rational::new(1, 2);
        let close_to_half = Rational::new(1000000000, 2000000001);

        assert_ne!(half, close_to_half);
        assert_eq!(half, Rational::new(-2, -4));
    }

    #[test]
    fn addition() {
        let half = Rational::new(1, 2);
        let third = Rational::new(1, 3);

        assert_eq!(half + third, Rational::new(5, 6));

        let half = Rational::new(1, 2);
        let quarter = Rational::new(1, 4);

        assert_eq!(half + quarter, Rational::new(3, 4));

        let big_num = Rational::new(i64::MAX / 2, i64::MAX);
        assert_eq!(big_num + big_num, Rational::new(i64::MAX - 1, i64::MAX));
    }

    #[test]
    #[should_panic]
    fn addition_overflow_numerator() {
        let big_num = Rational::new(i64::MAX - 1, i64::MAX);
        _ = big_num + big_num;
    }

    #[test]
    #[should_panic]
    fn addition_overflow_denominator() {
        let big_num_1 = Rational::new(1, (u32::MAX - 1) as i64);
        let big_num_2 = Rational::new(1, u32::MAX as i64);

        _ = big_num_1 + big_num_2
    }

    #[test]
    fn subtraction() {
        let half = Rational::new(1, 2);
        let third = Rational::new(1, 3);

        assert_eq!(half - third, Rational::new(1, 6));
    }

    #[test]
    fn multiplication() {
        let frac1 = Rational::new((u32::MAX as i64) - 1, u32::MAX as i64);
        let frac2 = Rational::new(u32::MAX as i64, (u32::MAX - 1) as i64);
        assert_eq!(frac1 * frac2, Rational::ONE);
    }

    #[test]
    #[should_panic]
    fn multiplication_overflow_numerator() {
        let frac1 = Rational::new(u32::MAX as i64, i32::MAX as i64);
        let frac2 = Rational::new(u32::MAX as i64, i32::MAX as i64);
        _ = frac1 * frac2;
    }

    #[test]
    #[should_panic]
    fn multiplication_overflow_denominator() {
        let frac1 = Rational::new(i32::MAX as i64, u32::MAX as i64);
        let frac2 = Rational::new(i32::MAX as i64, u32::MAX as i64);
        _ = frac1 * frac2;
    }

    #[test]
    fn divide() {
        let half = Rational::new(1, 2);
        let third = Rational::new(1, 3);
        assert_eq!(half / third, Rational::new(3, 2));
    }

    #[test]
    fn sum() {
        let nums = [
            Rational::new(1, 2),
            Rational::new(1, 3),
            Rational::new(1, 6),
        ];

        assert_eq!(nums.into_iter().sum::<Rational>(), Rational::ONE);
    }
}
