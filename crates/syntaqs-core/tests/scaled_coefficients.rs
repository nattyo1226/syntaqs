//! Range, precision, and extension contracts for contraction coefficients.
use num_complex::Complex;
use num_traits::{Num, One, Zero};
use syntaqs_core::coefficient::{
    Conjugate, Divide,
    accumulate::Accumulate,
    binary_scale::{BinaryExponent, BinaryScale},
    scaled::Scaled,
};

macro_rules! precision {
    ($module:ident, $real:ty, $bits:ty) => {
        mod $module {
            use super::*;
            type R = $real;
            type C = Complex<R>;

            #[test]
            fn round_trip_samples_from_each_finite_exponent_field() {
                let tiny = R::from_bits(1);
                assert_eq!(
                    tiny.binary_exponent(),
                    BinaryExponent::Finite(
                        i64::from(R::MIN_EXP) - i64::from(R::MANTISSA_DIGITS) + 1
                    )
                );
                assert_eq!(
                    R::MAX.binary_exponent(),
                    BinaryExponent::Finite(i64::from(R::MAX_EXP))
                );
                for field in 0..(2 * R::MAX_EXP - 1) {
                    let bit = (field as $bits) << (R::MANTISSA_DIGITS - 1);
                    let fraction = (1 as $bits) << (R::MANTISSA_DIGITS - 1);
                    for low in [1, fraction / 3, fraction - 1] {
                        let x = R::from_bits(bit | low);
                        let BinaryExponent::Finite(e) = x.binary_exponent() else {
                            panic!("finite")
                        };
                        let m = x.scale_pow2(-e);
                        assert!((0.5..1.).contains(&m));
                        assert_eq!(m.scale_pow2(e), x);
                        assert_eq!(Scaled::new(-x).into_inner(), -x);
                        for shift in [-3, -1, 0, 1, 3] {
                            assert_eq!(x.scale_pow2(shift.into()), x * (2. as R).powi(shift));
                        }
                    }
                }
                assert_eq!(tiny.scale_pow2(-1), 0.);
                assert_eq!(R::from_bits(3).scale_pow2(-1), R::from_bits(2));
                assert_eq!(R::MAX.scale_pow2(i64::MIN), 0.);
                assert_eq!((-tiny).scale_pow2(i64::MAX), R::NEG_INFINITY);
                assert_eq!(tiny.scale_pow2(i64::MIN), 0.);
                assert_eq!(R::MAX.scale_pow2(i64::MAX), R::INFINITY);
            }

            #[test]
            fn zero_nonfinite_and_unrepresentable_results() {
                for x in [0. as R, -0., R::INFINITY, R::NEG_INFINITY] {
                    assert_eq!(x.scale_pow2(3000).to_bits(), x.to_bits());
                    assert_eq!(Scaled::new(x).into_inner().to_bits(), x.to_bits());
                }
                assert!(Scaled::new(R::NAN).into_inner().is_nan());
                assert!(!Scaled::new(R::NAN).is_zero());
                assert_eq!(
                    (Scaled::new(R::MAX) * Scaled::new(2.)).into_inner(),
                    R::INFINITY
                );
                let z = C::new(R::NAN, 3.);
                assert_eq!(z.binary_exponent(), BinaryExponent::Unscaled);
                assert!(Scaled::new(z).into_inner().re.is_nan());
            }

            #[test]
            fn scaled_products_sums_and_division_recover_finite_results() {
                let big = Scaled::new(R::MAX);
                let small = Scaled::new(R::from_bits(1));
                assert_eq!((big + big - big).into_inner(), R::MAX);
                assert_eq!((big - big).into_inner(), 0.);
                assert_eq!(((big * big).divide(big)).into_inner(), R::MAX);
                let squared = small * small;
                assert!(!squared.is_zero());
                assert_eq!(squared.into_inner(), 0.);
                assert_eq!(squared.divide(small).into_inner(), R::from_bits(1));
                assert_eq!((small + Scaled::zero()).into_inner(), R::from_bits(1));
                assert_eq!((big + small).into_inner(), R::MAX);
                assert_eq!(
                    (Scaled::new(3. as R) + Scaled::new(-0.25)).into_inner(),
                    2.75
                );
                let z = C::new(3., 4.);
                assert_eq!(z.binary_exponent(), BinaryExponent::Finite(3));
                assert_eq!(
                    C::new(0., -0.125).binary_exponent(),
                    BinaryExponent::Finite(-2)
                );
                let a = z.into_accumulator();
                assert_eq!(C::from_accumulator(a.conjugate() * a), C::new(25., 0.));
                assert_eq!(C::from_accumulator(a.divide(a)), C::new(1., 0.));
                assert_eq!((-a).into_inner(), -z);
            }
        }
    };
}
precision!(single, f32, u32);
precision!(double, f64, u64);

// A downstream scalar implements only BinaryScale in addition to the
// arithmetic already required by num_complex.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
struct Real<const ENABLED: bool>(f64);
macro_rules! binary_op {
    ($trait:ident,$method:ident,$op:tt) => {
        impl<const E: bool> core::ops::$trait for Real<E> {
            type Output=Self;
            fn $method(self,rhs:Self)->Self {Self(self.0 $op rhs.0)}
        }
    }
}
binary_op!(Add,add,+);
binary_op!(Sub,sub,-);
binary_op!(Mul,mul,*);
binary_op!(Div,div,/);
binary_op!(Rem,rem,%);
impl<const E: bool> core::ops::Neg for Real<E> {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
impl<const E: bool> Zero for Real<E> {
    fn zero() -> Self {
        Self(0.)
    }
    fn is_zero(&self) -> bool {
        self.0 == 0.
    }
}
impl<const E: bool> One for Real<E> {
    fn one() -> Self {
        Self(1.)
    }
}
impl<const E: bool> Num for Real<E> {
    type FromStrRadixErr = <f64 as Num>::FromStrRadixErr;
    fn from_str_radix(s: &str, radix: u32) -> Result<Self, Self::FromStrRadixErr> {
        f64::from_str_radix(s, radix).map(Self)
    }
}
impl BinaryScale for Real<true> {
    fn binary_exponent(&self) -> BinaryExponent {
        self.0.binary_exponent()
    }
    fn scale_pow2(self, e: i64) -> Self {
        Self(self.0.scale_pow2(e))
    }
}
impl BinaryScale for Real<false> {}

#[test]
fn custom_real_controls_complex_accumulation() {
    fn run<const E: bool>() -> Complex<Real<E>>
    where
        Real<E>: BinaryScale,
    {
        let z = Complex::new(Real::<E>(0.), Real::<E>(f64::MIN_POSITIVE));
        let a = z.into_accumulator();
        Complex::from_accumulator((a.clone() * a.clone()).divide(a))
    }
    assert_eq!(
        run::<true>(),
        Complex::new(Real(0.), Real(f64::MIN_POSITIVE))
    );
    assert!(run::<false>().is_zero());
}

#[test]
fn signed_integer_components_keep_native_arithmetic() {
    let x = Complex::new(2i32, 3);
    assert_eq!(x.binary_exponent(), BinaryExponent::Unscaled);
    let a = x.into_accumulator();
    assert_eq!(Complex::from_accumulator(a * a), x * x);
}
