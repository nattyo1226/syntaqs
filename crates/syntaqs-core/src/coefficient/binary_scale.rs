//! Base-two scaling of coefficients, independent of the contraction algorithm.

use num_complex::Complex;

/// Classification for a shared binary exponent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryExponent {
    /// Exact zero contributes no exponent when combined with another component.
    Zero,
    /// Scaling by the inverse power places the largest magnitude in [1/2, 1).
    Finite(i64),
    /// Keep the native representation (including nonfinite values).
    Unscaled,
}

/// Decomposition and multiplication by powers of two.
///
/// Implement both methods for scaled arithmetic. An empty implementation
/// explicitly selects native arithmetic, including for `Complex<Self>`.
/// In that mode the exponent stays zero and no shift is requested.
/// A finite nonzero value with exponent e must support a shift by -e.
/// Shifts should round only at the target precision and preserve signed zero.
///
/// A wrapper can delegate both operations to its underlying real type.
/// The same implementation supplies the shared exponent for complex values.
///
/// ```
/// use num_complex::Complex;
/// use syntaqs_core::coefficient::binary_scale::{BinaryExponent, BinaryScale};
///
/// struct Real(f64);
/// impl BinaryScale for Real {
///     fn binary_exponent(&self) -> BinaryExponent {
///         self.0.binary_exponent()
///     }
///     fn scale_pow2(self, exponent: i64) -> Self {
///         Self(self.0.scale_pow2(exponent))
///     }
/// }
/// let z = Complex::new(Real(3.), Real(4.));
/// assert_eq!(z.binary_exponent(), BinaryExponent::Finite(3));
/// let m = z.scale_pow2(-3);
/// assert_eq!((m.re.0, m.im.0), (0.375, 0.5));
/// ```
pub trait BinaryScale: Sized {
    /// Returns the exponent of the largest absolute component.
    fn binary_exponent(&self) -> BinaryExponent {
        BinaryExponent::Unscaled
    }

    /// Multiplies by 2 raised to the supplied exponent for scaled types.
    /// The default leaves unscaled types unchanged.
    fn scale_pow2(self, _exponent: i64) -> Self {
        self
    }
}

impl<R: BinaryScale> BinaryScale for Complex<R> {
    fn binary_exponent(&self) -> BinaryExponent {
        use BinaryExponent::*;
        match (self.re.binary_exponent(), self.im.binary_exponent()) {
            (Unscaled, _) | (_, Unscaled) => Unscaled,
            (Zero, other) | (other, Zero) => other,
            (Finite(a), Finite(b)) => Finite(a.max(b)),
        }
    }

    fn scale_pow2(self, exponent: i64) -> Self {
        Self::new(self.re.scale_pow2(exponent), self.im.scale_pow2(exponent))
    }
}

macro_rules! binary_float {
    ($real:ty, $bits:ty) => {
        impl BinaryScale for $real {
            fn binary_exponent(&self) -> BinaryExponent {
                if *self == 0.0 {
                    return BinaryExponent::Zero;
                }
                if !self.is_finite() {
                    return BinaryExponent::Unscaled;
                }
                const FRACTION: u32 = <$real>::MANTISSA_DIGITS - 1;
                let bits = self.abs().to_bits();
                let biased = bits >> FRACTION;
                let exponent = if biased == 0 {
                    // A subnormal's leading one is in the fraction field.
                    let shift = FRACTION - bits.ilog2();
                    <$real>::MIN_EXP as i64 - i64::from(shift)
                } else {
                    biased as i64 - (<$real>::MAX_EXP as i64 - 2)
                };
                BinaryExponent::Finite(exponent)
            }

            fn scale_pow2(self, exponent: i64) -> Self {
                if exponent == 0 || self == 0.0 || !self.is_finite() {
                    return self;
                }
                const DIGITS: u32 = <$real>::MANTISSA_DIGITS;
                const FRACTION: u32 = DIGITS - 1;
                const LIMIT: i64 = 2 * <$real>::MAX_EXP as i64 - 1;
                const MASK: $bits = (LIMIT as $bits) << FRACTION;
                let mut bits = self.to_bits();
                let mut field = ((bits & MASK) >> FRACTION) as i64;
                if field == 0 {
                    // Normalize a subnormal exactly before adjusting its exponent.
                    bits = (self * ((1 as $bits) << DIGITS) as $real).to_bits();
                    field = ((bits & MASK) >> FRACTION) as i64 - i64::from(DIGITS);
                }
                let target = field.saturating_add(exponent);
                let with_field =
                    |e: i64| <$real>::from_bits((bits & !MASK) | ((e as $bits) << FRACTION));
                if target >= LIMIT {
                    self.signum() * <$real>::INFINITY
                } else if target > 0 {
                    with_field(target)
                } else if target < -i64::from(FRACTION) {
                    self.signum() * 0.0
                } else {
                    // A single final rounding handles subnormals and ties to zero.
                    with_field(target + i64::from(DIGITS)) / (((1 as $bits) << DIGITS) as $real)
                }
            }
        }
    };
}
binary_float!(f32, u32);
binary_float!(f64, u64);

// Preserve native arithmetic for existing Complex<signed integer> callers.
// Downstream crates cannot implement this trait for those foreign types.
impl BinaryScale for i8 {}
impl BinaryScale for i16 {}
impl BinaryScale for i32 {}
impl BinaryScale for i64 {}
impl BinaryScale for i128 {}
impl BinaryScale for isize {}
