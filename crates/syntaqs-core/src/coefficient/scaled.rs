//! A coefficient with a separately accumulated power of two.
use super::{
    Conjugate, Divide,
    binary_scale::{BinaryExponent, BinaryScale},
};
use core::ops::{Add, Mul, Neg, Sub};
use num_traits::{One, Zero};

/// Represents `mantissa * 2^exponent` at the original mantissa precision.
///
/// A complex mantissa shares one exponent across both components.
/// Aligning widely separated values may still round away small components.
/// Exponent arithmetic saturates at the limits of `i64`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scaled<C> {
    mantissa: C,
    exponent: i64,
}

impl<C: BinaryScale> Scaled<C> {
    /// Separates the binary exponent of a coefficient.
    pub fn new(value: C) -> Self {
        Self::normalize(value, 0)
    }

    fn normalize(value: C, exponent: i64) -> Self {
        match value.binary_exponent() {
            BinaryExponent::Finite(shift) => Self {
                mantissa: value.scale_pow2(shift.saturating_neg()),
                exponent: exponent.saturating_add(shift),
            },
            BinaryExponent::Zero | BinaryExponent::Unscaled => Self {
                mantissa: value,
                exponent: 0,
            },
        }
    }

    /// Applies the accumulated power of two. The result can overflow or underflow.
    pub fn into_inner(self) -> C {
        if self.exponent == 0 {
            self.mantissa
        } else {
            self.mantissa.scale_pow2(self.exponent)
        }
    }
}

impl<C: BinaryScale + Zero> Zero for Scaled<C> {
    fn zero() -> Self {
        Self::new(C::zero())
    }
    fn is_zero(&self) -> bool {
        self.mantissa.is_zero()
    }
}

impl<C: BinaryScale + One> One for Scaled<C> {
    fn one() -> Self {
        Self::new(C::one())
    }
}

impl<C: BinaryScale + Zero> Add for Scaled<C> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        if self.is_zero() {
            return rhs;
        }
        if rhs.is_zero() {
            return self;
        }
        let (a, b) = if self.exponent >= rhs.exponent {
            (self, rhs)
        } else {
            (rhs, self)
        };
        let delta = b.exponent.saturating_sub(a.exponent);
        let small = if delta == 0 {
            b.mantissa
        } else {
            b.mantissa.scale_pow2(delta)
        };
        Self::normalize(a.mantissa + small, a.exponent)
    }
}

impl<C: BinaryScale + Zero + Neg<Output = C>> Sub for Scaled<C> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl<C: BinaryScale + Mul<Output = C>> Mul for Scaled<C> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self::normalize(
            self.mantissa * rhs.mantissa,
            self.exponent.saturating_add(rhs.exponent),
        )
    }
}
impl<C: Neg<Output = C>> Neg for Scaled<C> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            mantissa: -self.mantissa,
            exponent: self.exponent,
        }
    }
}
impl<C: Conjugate<Output = C>> Conjugate for Scaled<C> {
    type Output = Self;
    fn conjugate(&self) -> Self {
        Self {
            mantissa: self.mantissa.conjugate(),
            exponent: self.exponent,
        }
    }
}
impl<C: BinaryScale + Divide<Output = C>> Divide for Scaled<C> {
    type Output = Self;
    fn divide(self, rhs: Self) -> Self {
        Self::normalize(
            self.mantissa.divide(rhs.mantissa),
            self.exponent.saturating_sub(rhs.exponent),
        )
    }
}
