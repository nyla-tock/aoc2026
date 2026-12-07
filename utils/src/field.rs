use std::cmp::PartialOrd;
use std::fmt::Debug;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub trait Field:
    Copy
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
    + Neg<Output = Self>
    + Sum
    + PartialOrd
    + Debug
{
    const ZERO: Self;
    const ONE: Self;
    fn abs(self) -> Self;
    fn pow(self, n: usize) -> Self {
        let mut output = Self::ONE;
        let mut working = self;
        let mut n = n;

        while n > 0 {
            if n % 2 == 1 {
                output *= working;
            }
            n /= 2;
            working *= working;
        }

        output
    }
    fn recip(self) -> Self;
    fn approx_eq(&self, other: &Self) -> bool;
    fn is_negligible(&self) -> bool;
    fn is_normal(&self) -> bool;
}

pub trait NormedField: Field {
    // can also be thought of as a magnitude or a norm
    fn norm(self) -> f64;
}

// Overrides the
pub trait ApproximateField: Field {}

macro_rules! impl_float {
    ($t:ty) => {
        impl Field for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            fn abs(self) -> Self {
                self.abs()
            }
            fn pow(self, n: usize) -> Self {
                self.powf(n as Self)
            }
            fn recip(self) -> Self {
                self.recip()
            }

            // Replace with a near zero check instead?
            fn approx_eq(&self, other: &Self) -> bool {
                const TOL: $t = <$t>::EPSILON * 10.0;

                // Handles the case of infinity
                if self == other {
                    return true;
                }

                // Handles numbers near zero with high relative error but low absolute error
                if (self - other).abs() < TOL {
                    return true;
                }

                (self - other).abs() / (self.abs() + other.abs()) < TOL
            }
            fn is_negligible(&self) -> bool {
                const TOL: $t = <$t>::EPSILON * 10.0;

                -TOL < *self && *self < TOL
            }
            fn is_normal(&self) -> bool {
                self.is_finite() && !self.is_subnormal()
            }
        }
        impl NormedField for $t {
            fn norm(self) -> f64 {
                self as f64
            }
        }
    };
}

impl_float!(f32);
impl_float!(f64);
