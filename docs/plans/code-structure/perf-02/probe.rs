// Appended to the test allocator by run.sh.
use std::{hint::black_box, time::Instant};
use syntaqs_core::{expression::local::LocalOperator, space::HilbertSpace};
use syntaqs_spin_half::{
    SpinHalf, basis::CartesianBasis, operator::SpinHalfOperator as O, state::SpinHalfState,
};

type C = Complex<f64>;
type Spin = SpinHalf<C>;
type Op = LocalOperator<O, C>;

fn measure<T>(name: &str, f: impl Fn() -> T) {
    ALLOCATIONS.with(|v| v.set(Some(0)));
    drop(black_box(f()));
    let count = ALLOCATIONS.with(|v| v.take().unwrap());
    let batch = |n| {
        let start = Instant::now();
        for _ in 0..n {
            drop(black_box(f()));
        }
        start.elapsed().as_secs_f64() * 1e9
    };
    let mut n = 1;
    while batch(n) < 5e6 {
        n *= 2;
    }
    let mut times = [0.; 9];
    for t in &mut times {
        *t = batch(n) / n as f64;
    }
    times.sort_by(f64::total_cmp);
    println!("{name} {:.1} {count}", times[4]);
}

fn main() {
    let site = HilbertSpace::factor(0);
    let x = Spin::operator(O::Sx);
    let a = &x + Spin::operator(O::Sz);
    let up = Spin::state(SpinHalfState::Up);
    measure("construct", || Spin::operator(black_box(O::Sx)));
    measure("primitive_trace", || black_box(&x).trace());
    measure("pair_hs", || black_box(&a).hs_inner_product(&a));
    measure("state_action", || up.act(black_box(&a)).evaluate());
    for n in [4, 8, 12, 16] {
        let p = Op::product(std::iter::repeat_n(a.clone(), n));
        let expected = C::new(2. * 0.5_f64.powi(n as i32 / 2), 0.);
        assert_eq!(p.trace(), expected);
        measure(&format!("trace_{n}"), || black_box(&p).trace());
        if n == 16 {
            let placed = p.at(&site).unwrap().bind(&site).unwrap();
            assert_eq!(placed.trace().unwrap(), expected);
            measure("placed_trace", || black_box(&placed).trace().unwrap());
            measure("collect", || black_box(&p).collect_terms());
            measure("coordinates", || {
                black_box(&p).coordinates(&CartesianBasis).unwrap()
            });
        }
    }
    let mut shared = &x * &x;
    for _ in 0..12 {
        shared = &shared + &shared;
    }
    assert_eq!(shared.trace(), C::new(2048., 0.));
    measure("shared_sum", || black_box(&shared).trace());
}
