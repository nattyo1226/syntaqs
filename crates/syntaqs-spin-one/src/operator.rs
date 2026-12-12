//! Spin-1 dipoles, quadrupoles, and direct multiplication rules.

use crate::coefficient::{half, inverse_sqrt_three, sqrt_three, two, two_thirds};
use num_complex::Complex;
use num_traits::{Float, One, Zero};
use syntaqs_core::{
    algebra::Adjoint, algebra::Identity, algebra::Product, algebra::Trace,
    expression::parts::linear_combination::LinearCombination, space::Dimension,
    space::DimensionOverflow,
};

/// Fifteen primitives spanning the nine-dimensional spin-1 operator space.
///
/// The physical spin components satisfy `Sx² + Sy² + Sz² = 2I` with `hbar = 1`.
/// Each traceless Hermitian element has `Tr(A†A) = 2`. The ladder operators
/// use `Sp = Sx + i Sy` and `Sm = Sx - i Sy`.
/// Braces in the quadrupole definitions denote the anticommutator.
/// Primitive equality compares variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpinOneOperator {
    /// The identity.
    I,
    /// The physical x component.
    Sx,
    /// The physical y component.
    Sy,
    /// The physical z component with eigenvalues `1, 0, -1`.
    Sz,
    /// The raising operator `Sx + i Sy`.
    Sp,
    /// The lowering operator `Sx - i Sy`.
    Sm,
    /// The Cartesian quadrupole `Sx² - Sy²`.
    Dxy,
    /// The traceless diagonal quadrupole `(3 Sz² - 2I)/sqrt(3)`.
    Q0,
    /// The Cartesian quadrupole `{Sx, Sy}`.
    Qxy,
    /// The Cartesian quadrupole `{Sy, Sz}`.
    Qyz,
    /// The Cartesian quadrupole `{Sz, Sx}`.
    Qzx,
    /// The quadrupole `{Sz, Sp} = Qzx + i Qyz`.
    Q1p,
    /// The quadrupole `{Sz, Sm} = Qzx - i Qyz`.
    Q1m,
    /// The double raising operator `Sp² = Dxy + i Qxy`.
    Q2p,
    /// The double lowering operator `Sm² = Dxy - i Qxy`.
    Q2m,
}

impl core::fmt::Display for SpinOneOperator {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::I => "I",
            Self::Sx => "Sx",
            Self::Sy => "Sy",
            Self::Sz => "Sz",
            Self::Sp => "Sp",
            Self::Sm => "Sm",
            Self::Dxy => "Dxy",
            Self::Q0 => "Q0",
            Self::Qxy => "Qxy",
            Self::Qyz => "Qyz",
            Self::Qzx => "Qzx",
            Self::Q1p => "Q1p",
            Self::Q1m => "Q1m",
            Self::Q2p => "Q2p",
            Self::Q2m => "Q2m",
        })
    }
}

impl<R: Float> Product<Complex<R>> for SpinOneOperator {
    type Term = Self;
    fn product(&self, rhs: &Self) -> LinearCombination<Self, Complex<R>> {
        use LinearCombination as Lc;
        use SpinOneOperator::*;
        let half_over_sqrt_three = || half::<R>() * inverse_sqrt_three::<R>();
        let half_sqrt_three = || half::<R>() * sqrt_three::<R>();
        let real = |value| Complex::new(value, R::zero());
        let imaginary = |value| Complex::new(R::zero(), value);
        // Direct rules: analytically zero terms are omitted; each result keeps basis order.
        match (*self, *rhs) {
            (I, op) | (op, I) => Lc::primitive(op),
            (Sx, Sx) | (Qyz, Qyz) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
            }
            (Sx, Sy) => Lc::term(imaginary(half::<R>()), Sz) + Lc::term(real(half::<R>()), Qxy),
            (Sx, Sz) => Lc::term(imaginary(-half::<R>()), Sy) + Lc::term(real(half::<R>()), Qzx),
            (Sx, Dxy) | (Sy, Qxy) | (Qzx, Sz) => {
                Lc::term(real(half::<R>()), Sx) + Lc::term(imaginary(-half::<R>()), Qyz)
            }
            (Sx, Q0) => {
                Lc::term(real(-half_over_sqrt_three()), Sx)
                    + Lc::term(imaginary(-half_sqrt_three()), Qyz)
            }
            (Sx, Qxy) | (Qyz, Sz) => {
                Lc::term(real(half::<R>()), Sy) + Lc::term(imaginary(half::<R>()), Qzx)
            }
            (Sx, Qyz) => {
                Lc::term(imaginary(half::<R>()), Dxy) + Lc::term(imaginary(half_sqrt_three()), Q0)
            }
            (Sx, Qzx) | (Qyz, Sy) => {
                Lc::term(real(half::<R>()), Sz) + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Sx, Sp) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(-half::<R>()), Sz)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
                    + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Sx, Sm) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
                    + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Sx, Q1p) => {
                Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(-half_sqrt_three()), Q0)
                    + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Sx, Q1m) => {
                Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(half_sqrt_three()), Q0)
                    + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Sx, Q2p) | (Qzx, Q2p) | (Sm, Dxy) | (Q1m, Dxy) => {
                Lc::term(real(half::<R>()), Sx)
                    + Lc::term(imaginary(half::<R>()), Sy)
                    + Lc::term(imaginary(-half::<R>()), Qyz)
                    + Lc::term(real(-half::<R>()), Qzx)
            }
            (Sx, Q2m) | (Sp, Dxy) => {
                Lc::term(real(half::<R>()), Sx)
                    + Lc::term(imaginary(-half::<R>()), Sy)
                    + Lc::term(imaginary(-half::<R>()), Qyz)
                    + Lc::term(real(half::<R>()), Qzx)
            }
            (Sy, Sx) => Lc::term(imaginary(-half::<R>()), Sz) + Lc::term(real(half::<R>()), Qxy),
            (Sy, Sy) | (Qzx, Qzx) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
            }
            (Sy, Sz) | (Qyz, Dxy) => {
                Lc::term(imaginary(half::<R>()), Sx) + Lc::term(real(half::<R>()), Qyz)
            }
            (Sy, Dxy) => Lc::term(real(-half::<R>()), Sy) + Lc::term(imaginary(-half::<R>()), Qzx),
            (Sy, Q0) => {
                Lc::term(real(-half_over_sqrt_three()), Sy)
                    + Lc::term(imaginary(half_sqrt_three()), Qzx)
            }
            (Sy, Qyz) | (Qzx, Sx) => {
                Lc::term(real(half::<R>()), Sz) + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Sy, Qzx) => {
                Lc::term(imaginary(half::<R>()), Dxy) + Lc::term(imaginary(-half_sqrt_three()), Q0)
            }
            (Sy, Sp) => {
                Lc::term(imaginary(two_thirds::<R>()), I)
                    + Lc::term(imaginary(-half::<R>()), Sz)
                    + Lc::term(imaginary(-half::<R>()), Dxy)
                    + Lc::term(imaginary(-half_over_sqrt_three()), Q0)
                    + Lc::term(real(half::<R>()), Qxy)
            }
            (Sy, Sm) => {
                Lc::term(imaginary(-two_thirds::<R>()), I)
                    + Lc::term(imaginary(-half::<R>()), Sz)
                    + Lc::term(imaginary(half::<R>()), Dxy)
                    + Lc::term(imaginary(half_over_sqrt_three()), Q0)
                    + Lc::term(real(half::<R>()), Qxy)
            }
            (Sy, Q1p) => {
                Lc::term(imaginary(half::<R>()), Sz)
                    + Lc::term(imaginary(half::<R>()), Dxy)
                    + Lc::term(imaginary(-half_sqrt_three()), Q0)
                    + Lc::term(real(-half::<R>()), Qxy)
            }
            (Sy, Q1m) => {
                Lc::term(imaginary(-half::<R>()), Sz)
                    + Lc::term(imaginary(half::<R>()), Dxy)
                    + Lc::term(imaginary(-half_sqrt_three()), Q0)
                    + Lc::term(real(half::<R>()), Qxy)
            }
            (Sy, Q2p) | (Qyz, Q2p) => {
                Lc::term(imaginary(half::<R>()), Sx)
                    + Lc::term(real(-half::<R>()), Sy)
                    + Lc::term(real(half::<R>()), Qyz)
                    + Lc::term(imaginary(-half::<R>()), Qzx)
            }
            (Sy, Q2m) | (Q1p, Qxy) => {
                Lc::term(imaginary(-half::<R>()), Sx)
                    + Lc::term(real(-half::<R>()), Sy)
                    + Lc::term(real(-half::<R>()), Qyz)
                    + Lc::term(imaginary(-half::<R>()), Qzx)
            }
            (Sz, Sx) => Lc::term(imaginary(half::<R>()), Sy) + Lc::term(real(half::<R>()), Qzx),
            (Sz, Sy) | (Dxy, Qyz) => {
                Lc::term(imaginary(-half::<R>()), Sx) + Lc::term(real(half::<R>()), Qyz)
            }
            (Sz, Sz) | (Dxy, Dxy) | (Qxy, Qxy) => {
                Lc::term(real(two_thirds::<R>()), I) + Lc::term(real(inverse_sqrt_three::<R>()), Q0)
            }
            (Sz, Dxy) => Lc::term(imaginary(R::one()), Qxy),
            (Sz, Q0) | (Q0, Sz) => Lc::term(real(inverse_sqrt_three::<R>()), Sz),
            (Sz, Qxy) => Lc::term(imaginary(-R::one()), Dxy),
            (Sz, Qyz) | (Qxy, Sx) => {
                Lc::term(real(half::<R>()), Sy) + Lc::term(imaginary(-half::<R>()), Qzx)
            }
            (Sz, Qzx) | (Dxy, Sx) | (Qxy, Sy) => {
                Lc::term(real(half::<R>()), Sx) + Lc::term(imaginary(half::<R>()), Qyz)
            }
            (Sz, Sp) | (Sz, Q1p) => {
                Lc::term(real(half::<R>()), Sp) + Lc::term(real(half::<R>()), Q1p)
            }
            (Sz, Sm) => Lc::term(real(-half::<R>()), Sm) + Lc::term(real(half::<R>()), Q1m),
            (Sz, Q1m) => Lc::term(real(half::<R>()), Sm) + Lc::term(real(-half::<R>()), Q1m),
            (Sz, Q2p) | (Sp, Sp) | (Q1p, Sp) => Lc::primitive(Q2p),
            (Q0, Q2p) | (Q2p, Q0) => Lc::term(real(inverse_sqrt_three::<R>()), Q2p),
            (Sz, Q2m) | (Q1m, Sm) | (Q1m, Q1m) => Lc::term(real(-R::one()), Q2m),
            (Dxy, Sy) => Lc::term(real(-half::<R>()), Sy) + Lc::term(imaginary(half::<R>()), Qzx),
            (Dxy, Sz) => Lc::term(imaginary(-R::one()), Qxy),
            (Dxy, Q0) | (Q0, Dxy) => Lc::term(real(inverse_sqrt_three::<R>()), Dxy),
            (Dxy, Qxy) => Lc::term(imaginary(R::one()), Sz),
            (Dxy, Qzx) | (Qxy, Qyz) => {
                Lc::term(imaginary(-half::<R>()), Sy) + Lc::term(real(-half::<R>()), Qzx)
            }
            (Dxy, Sp) | (Dxy, Q1p) | (Q2m, Sx) | (Q2m, Qzx) => {
                Lc::term(real(half::<R>()), Sx)
                    + Lc::term(imaginary(-half::<R>()), Sy)
                    + Lc::term(imaginary(half::<R>()), Qyz)
                    + Lc::term(real(-half::<R>()), Qzx)
            }
            (Dxy, Sm) | (Q2p, Sx) => {
                Lc::term(real(half::<R>()), Sx)
                    + Lc::term(imaginary(half::<R>()), Sy)
                    + Lc::term(imaginary(half::<R>()), Qyz)
                    + Lc::term(real(half::<R>()), Qzx)
            }
            (Dxy, Q1m) | (Q2p, Qzx) => {
                Lc::term(real(-half::<R>()), Sx)
                    + Lc::term(imaginary(-half::<R>()), Sy)
                    + Lc::term(imaginary(-half::<R>()), Qyz)
                    + Lc::term(real(-half::<R>()), Qzx)
            }
            (Dxy, Q2p) | (Q2m, Dxy) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(-R::one()), Sz)
                    + Lc::term(real(inverse_sqrt_three::<R>()), Q0)
            }
            (Dxy, Q2m) | (Q2p, Dxy) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::primitive(Sz)
                    + Lc::term(real(inverse_sqrt_three::<R>()), Q0)
            }
            (Q0, Sx) => {
                Lc::term(real(-half_over_sqrt_three()), Sx)
                    + Lc::term(imaginary(half_sqrt_three()), Qyz)
            }
            (Q0, Sy) => {
                Lc::term(real(-half_over_sqrt_three()), Sy)
                    + Lc::term(imaginary(-half_sqrt_three()), Qzx)
            }
            (Q0, Q0) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(-inverse_sqrt_three::<R>()), Q0)
            }
            (Q0, Qxy) | (Qxy, Q0) => Lc::term(real(inverse_sqrt_three::<R>()), Qxy),
            (Q0, Qyz) => {
                Lc::term(imaginary(-half_sqrt_three()), Sx)
                    + Lc::term(real(-half_over_sqrt_three()), Qyz)
            }
            (Q0, Qzx) => {
                Lc::term(imaginary(half_sqrt_three()), Sy)
                    + Lc::term(real(-half_over_sqrt_three()), Qzx)
            }
            (Q0, Sp) => {
                Lc::term(real(-half_over_sqrt_three()), Sp) + Lc::term(real(half_sqrt_three()), Q1p)
            }
            (Q0, Sm) => {
                Lc::term(real(-half_over_sqrt_three()), Sm)
                    + Lc::term(real(-half_sqrt_three()), Q1m)
            }
            (Q0, Q1p) => {
                Lc::term(real(half_sqrt_three()), Sp) + Lc::term(real(-half_over_sqrt_three()), Q1p)
            }
            (Q0, Q1m) => {
                Lc::term(real(-half_sqrt_three()), Sm)
                    + Lc::term(real(-half_over_sqrt_three()), Q1m)
            }
            (Q0, Q2m) | (Q2m, Q0) => Lc::term(real(inverse_sqrt_three::<R>()), Q2m),
            (Sm, Sm) | (Sm, Q1m) | (Q2m, Sz) => Lc::primitive(Q2m),
            (Qxy, Sz) => Lc::term(imaginary(R::one()), Dxy),
            (Qxy, Dxy) => Lc::term(imaginary(-R::one()), Sz),
            (Qxy, Qzx) => Lc::term(imaginary(half::<R>()), Sx) + Lc::term(real(-half::<R>()), Qyz),
            (Qxy, Sp) | (Qxy, Q1p) => {
                Lc::term(imaginary(half::<R>()), Sx)
                    + Lc::term(real(half::<R>()), Sy)
                    + Lc::term(real(-half::<R>()), Qyz)
                    + Lc::term(imaginary(-half::<R>()), Qzx)
            }
            (Qxy, Sm) | (Q2p, Qyz) => {
                Lc::term(imaginary(-half::<R>()), Sx)
                    + Lc::term(real(half::<R>()), Sy)
                    + Lc::term(real(half::<R>()), Qyz)
                    + Lc::term(imaginary(-half::<R>()), Qzx)
            }
            (Qxy, Q1m) | (Q2p, Sy) => {
                Lc::term(imaginary(half::<R>()), Sx)
                    + Lc::term(real(-half::<R>()), Sy)
                    + Lc::term(real(-half::<R>()), Qyz)
                    + Lc::term(imaginary(half::<R>()), Qzx)
            }
            (Qxy, Q2p) => {
                Lc::term(imaginary(two_thirds::<R>()), I)
                    + Lc::term(imaginary(-R::one()), Sz)
                    + Lc::term(imaginary(inverse_sqrt_three::<R>()), Q0)
            }
            (Qxy, Q2m) => {
                Lc::term(imaginary(-two_thirds::<R>()), I)
                    + Lc::term(imaginary(-R::one()), Sz)
                    + Lc::term(imaginary(-inverse_sqrt_three::<R>()), Q0)
            }
            (Qyz, Sx) => {
                Lc::term(imaginary(-half::<R>()), Dxy) + Lc::term(imaginary(-half_sqrt_three()), Q0)
            }
            (Qyz, Q0) => {
                Lc::term(imaginary(half_sqrt_three()), Sx)
                    + Lc::term(real(-half_over_sqrt_three()), Qyz)
            }
            (Qyz, Qxy) | (Qzx, Dxy) => {
                Lc::term(imaginary(half::<R>()), Sy) + Lc::term(real(-half::<R>()), Qzx)
            }
            (Qyz, Qzx) => Lc::term(imaginary(-half::<R>()), Sz) + Lc::term(real(-half::<R>()), Qxy),
            (Qyz, Sp) => {
                Lc::term(imaginary(half::<R>()), Sz)
                    + Lc::term(imaginary(-half::<R>()), Dxy)
                    + Lc::term(imaginary(-half_sqrt_three()), Q0)
                    + Lc::term(real(half::<R>()), Qxy)
            }
            (Qyz, Sm) => {
                Lc::term(imaginary(-half::<R>()), Sz)
                    + Lc::term(imaginary(-half::<R>()), Dxy)
                    + Lc::term(imaginary(-half_sqrt_three()), Q0)
                    + Lc::term(real(-half::<R>()), Qxy)
            }
            (Qyz, Q1p) => {
                Lc::term(imaginary(two_thirds::<R>()), I)
                    + Lc::term(imaginary(-half::<R>()), Sz)
                    + Lc::term(imaginary(half::<R>()), Dxy)
                    + Lc::term(imaginary(-half_over_sqrt_three()), Q0)
                    + Lc::term(real(-half::<R>()), Qxy)
            }
            (Qyz, Q1m) => {
                Lc::term(imaginary(-two_thirds::<R>()), I)
                    + Lc::term(imaginary(-half::<R>()), Sz)
                    + Lc::term(imaginary(-half::<R>()), Dxy)
                    + Lc::term(imaginary(half_over_sqrt_three()), Q0)
                    + Lc::term(real(-half::<R>()), Qxy)
            }
            (Qyz, Q2m) | (Sp, Qxy) => {
                Lc::term(imaginary(half::<R>()), Sx)
                    + Lc::term(real(half::<R>()), Sy)
                    + Lc::term(real(half::<R>()), Qyz)
                    + Lc::term(imaginary(half::<R>()), Qzx)
            }
            (Qzx, Sy) => {
                Lc::term(imaginary(-half::<R>()), Dxy) + Lc::term(imaginary(half_sqrt_three()), Q0)
            }
            (Qzx, Q0) => {
                Lc::term(imaginary(-half_sqrt_three()), Sy)
                    + Lc::term(real(-half_over_sqrt_three()), Qzx)
            }
            (Qzx, Qxy) => Lc::term(imaginary(-half::<R>()), Sx) + Lc::term(real(-half::<R>()), Qyz),
            (Qzx, Qyz) => Lc::term(imaginary(half::<R>()), Sz) + Lc::term(real(-half::<R>()), Qxy),
            (Qzx, Sp) => {
                Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(-half_sqrt_three()), Q0)
                    + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Qzx, Sm) => {
                Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(half_sqrt_three()), Q0)
                    + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Qzx, Q1p) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(-half::<R>()), Sz)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
                    + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Qzx, Q1m) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
                    + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Qzx, Q2m) | (Q1p, Dxy) => {
                Lc::term(real(-half::<R>()), Sx)
                    + Lc::term(imaginary(half::<R>()), Sy)
                    + Lc::term(imaginary(half::<R>()), Qyz)
                    + Lc::term(real(-half::<R>()), Qzx)
            }
            (Sp, Sx) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
                    + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Sp, Sy) => {
                Lc::term(imaginary(two_thirds::<R>()), I)
                    + Lc::term(imaginary(half::<R>()), Sz)
                    + Lc::term(imaginary(-half::<R>()), Dxy)
                    + Lc::term(imaginary(-half_over_sqrt_three()), Q0)
                    + Lc::term(real(half::<R>()), Qxy)
            }
            (Sp, Sz) => Lc::term(real(-half::<R>()), Sp) + Lc::term(real(half::<R>()), Q1p),
            (Sp, Q0) => {
                Lc::term(real(-half_over_sqrt_three()), Sp)
                    + Lc::term(real(-half_sqrt_three()), Q1p)
            }
            (Sp, Qyz) => {
                Lc::term(imaginary(half::<R>()), Sz)
                    + Lc::term(imaginary(half::<R>()), Dxy)
                    + Lc::term(imaginary(half_sqrt_three()), Q0)
                    + Lc::term(real(-half::<R>()), Qxy)
            }
            (Sp, Qzx) => {
                Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(half_sqrt_three()), Q0)
                    + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Sp, Sm) | (Q1p, Q1m) => {
                Lc::term(real(two::<R>() * two_thirds::<R>()), I)
                    + Lc::primitive(Sz)
                    + Lc::term(real(-inverse_sqrt_three::<R>()), Q0)
            }
            (Sp, Q1p) | (Q1p, Q1p) | (Q2p, Sz) => Lc::term(real(-R::one()), Q2p),
            (Sp, Q1m) | (Q1p, Sm) => Lc::primitive(Sz) + Lc::term(real(sqrt_three::<R>()), Q0),
            (Sp, Q2p)
            | (Sm, Q2m)
            | (Q1p, Q2p)
            | (Q1m, Q2m)
            | (Q2p, Sp)
            | (Q2p, Q1p)
            | (Q2p, Q2p)
            | (Q2m, Sm)
            | (Q2m, Q1m)
            | (Q2m, Q2m) => Lc::zero(),
            (Sp, Q2m) => Lc::primitive(Sm) + Lc::primitive(Q1m),
            (Sm, Sx) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(-half::<R>()), Sz)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
                    + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Sm, Sy) => {
                Lc::term(imaginary(-two_thirds::<R>()), I)
                    + Lc::term(imaginary(half::<R>()), Sz)
                    + Lc::term(imaginary(half::<R>()), Dxy)
                    + Lc::term(imaginary(half_over_sqrt_three()), Q0)
                    + Lc::term(real(half::<R>()), Qxy)
            }
            (Sm, Sz) | (Q1m, Sz) => {
                Lc::term(real(half::<R>()), Sm) + Lc::term(real(half::<R>()), Q1m)
            }
            (Sm, Q0) => {
                Lc::term(real(-half_over_sqrt_three()), Sm) + Lc::term(real(half_sqrt_three()), Q1m)
            }
            (Sm, Qxy) | (Q1m, Qxy) => {
                Lc::term(imaginary(-half::<R>()), Sx)
                    + Lc::term(real(half::<R>()), Sy)
                    + Lc::term(real(-half::<R>()), Qyz)
                    + Lc::term(imaginary(half::<R>()), Qzx)
            }
            (Sm, Qyz) => {
                Lc::term(imaginary(-half::<R>()), Sz)
                    + Lc::term(imaginary(half::<R>()), Dxy)
                    + Lc::term(imaginary(half_sqrt_three()), Q0)
                    + Lc::term(real(half::<R>()), Qxy)
            }
            (Sm, Qzx) => {
                Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(-half_sqrt_three()), Q0)
                    + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Sm, Sp) | (Q1m, Q1p) => {
                Lc::term(real(two::<R>() * two_thirds::<R>()), I)
                    + Lc::term(real(-R::one()), Sz)
                    + Lc::term(real(-inverse_sqrt_three::<R>()), Q0)
            }
            (Sm, Q1p) | (Q1m, Sp) => Lc::primitive(Sz) + Lc::term(real(-sqrt_three::<R>()), Q0),
            (Sm, Q2p) | (Q1m, Q2p) => Lc::primitive(Sp) + Lc::term(real(-R::one()), Q1p),
            (Q1p, Sx) => {
                Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(half::<R>()), Dxy)
                    + Lc::term(real(half_sqrt_three()), Q0)
                    + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Q1p, Sy) => {
                Lc::term(imaginary(half::<R>()), Sz)
                    + Lc::term(imaginary(-half::<R>()), Dxy)
                    + Lc::term(imaginary(half_sqrt_three()), Q0)
                    + Lc::term(real(half::<R>()), Qxy)
            }
            (Q1p, Sz) => Lc::term(real(half::<R>()), Sp) + Lc::term(real(-half::<R>()), Q1p),
            (Q1p, Q0) => {
                Lc::term(real(-half_sqrt_three()), Sp)
                    + Lc::term(real(-half_over_sqrt_three()), Q1p)
            }
            (Q1p, Qyz) => {
                Lc::term(imaginary(two_thirds::<R>()), I)
                    + Lc::term(imaginary(half::<R>()), Sz)
                    + Lc::term(imaginary(half::<R>()), Dxy)
                    + Lc::term(imaginary(-half_over_sqrt_three()), Q0)
                    + Lc::term(real(-half::<R>()), Qxy)
            }
            (Q1p, Qzx) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
                    + Lc::term(imaginary(-half::<R>()), Qxy)
            }
            (Q1p, Q2m) => Lc::term(real(-R::one()), Sm) + Lc::term(real(-R::one()), Q1m),
            (Q1m, Sx) => {
                Lc::term(real(half::<R>()), Sz)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(-half_sqrt_three()), Q0)
                    + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Q1m, Sy) => {
                Lc::term(imaginary(-half::<R>()), Sz)
                    + Lc::term(imaginary(-half::<R>()), Dxy)
                    + Lc::term(imaginary(half_sqrt_three()), Q0)
                    + Lc::term(real(-half::<R>()), Qxy)
            }
            (Q1m, Q0) => {
                Lc::term(real(half_sqrt_three()), Sm) + Lc::term(real(-half_over_sqrt_three()), Q1m)
            }
            (Q1m, Qyz) => {
                Lc::term(imaginary(-two_thirds::<R>()), I)
                    + Lc::term(imaginary(half::<R>()), Sz)
                    + Lc::term(imaginary(-half::<R>()), Dxy)
                    + Lc::term(imaginary(half_over_sqrt_three()), Q0)
                    + Lc::term(real(-half::<R>()), Qxy)
            }
            (Q1m, Qzx) => {
                Lc::term(real(two_thirds::<R>()), I)
                    + Lc::term(real(-half::<R>()), Sz)
                    + Lc::term(real(-half::<R>()), Dxy)
                    + Lc::term(real(-half_over_sqrt_three()), Q0)
                    + Lc::term(imaginary(half::<R>()), Qxy)
            }
            (Q2p, Qxy) => {
                Lc::term(imaginary(two_thirds::<R>()), I)
                    + Lc::term(imaginary(R::one()), Sz)
                    + Lc::term(imaginary(inverse_sqrt_three::<R>()), Q0)
            }
            (Q2p, Sm) => Lc::primitive(Sp) + Lc::primitive(Q1p),
            (Q2p, Q1m) => Lc::term(real(-R::one()), Sp) + Lc::term(real(-R::one()), Q1p),
            (Q2p, Q2m) => {
                Lc::term(real(two::<R>() * two_thirds::<R>()), I)
                    + Lc::term(real(two::<R>()), Sz)
                    + Lc::term(real(two::<R>() * inverse_sqrt_three::<R>()), Q0)
            }
            (Q2m, Sy) | (Q2m, Qyz) => {
                Lc::term(imaginary(-half::<R>()), Sx)
                    + Lc::term(real(-half::<R>()), Sy)
                    + Lc::term(real(half::<R>()), Qyz)
                    + Lc::term(imaginary(half::<R>()), Qzx)
            }
            (Q2m, Qxy) => {
                Lc::term(imaginary(-two_thirds::<R>()), I)
                    + Lc::term(imaginary(R::one()), Sz)
                    + Lc::term(imaginary(-inverse_sqrt_three::<R>()), Q0)
            }
            (Q2m, Sp) | (Q2m, Q1p) => Lc::primitive(Sm) + Lc::term(real(-R::one()), Q1m),
            (Q2m, Q2p) => {
                Lc::term(real(two::<R>() * two_thirds::<R>()), I)
                    + Lc::term(real(-two::<R>()), Sz)
                    + Lc::term(real(two::<R>() * inverse_sqrt_three::<R>()), Q0)
            }
        }
    }
}

impl<C: One> Adjoint<C> for SpinOneOperator {
    type Term = Self;
    fn adjoint(&self) -> LinearCombination<Self, C> {
        use SpinOneOperator::*;
        LinearCombination::primitive(match self {
            Sp => Sm,
            Sm => Sp,
            Q1p => Q1m,
            Q1m => Q1p,
            Q2p => Q2m,
            Q2m => Q2p,
            I | Sx | Sy | Sz | Dxy | Q0 | Qxy | Qyz | Qzx => *self,
        })
    }
}
impl<C: Zero + One> Trace<C> for SpinOneOperator {
    fn trace(&self) -> C {
        if *self == Self::I {
            C::one() + C::one() + C::one()
        } else {
            C::zero()
        }
    }
}
impl Identity for SpinOneOperator {
    fn identity() -> Self {
        Self::I
    }
}
impl Dimension for SpinOneOperator {
    fn dim() -> Result<core::num::NonZeroUsize, DimensionOverflow> {
        Ok(core::num::NonZeroUsize::new(9).unwrap())
    }
}
impl syntaqs_core::algebra::HomogeneousParity for SpinOneOperator {
    fn parity(&self) -> syntaqs_core::algebra::Parity {
        syntaqs_core::algebra::Parity::Even
    }
}
impl syntaqs_core::algebra::ParityOperator for SpinOneOperator {
    fn parity_operator() -> Self {
        Self::I
    }
}
