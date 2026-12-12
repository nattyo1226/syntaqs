// Uses the same imports, types and measurement function as probe.rs.
fn main() {
    let fresh = || Op::product((0..16).map(|_| Spin::operator(O::Sx) + Spin::operator(O::Sz)));
    assert_eq!(fresh().trace(), C::new(1. / 128., 0.));
    measure("fresh_trace_16", || black_box(fresh()).trace());

    let sites: Vec<_> = (0..6).map(HilbertSpace::factor).collect();
    let space = HilbertSpace::tensor_all(sites.iter().cloned()).unwrap();
    let neel = || {
        Spin::state_tensor_from(
            [SpinHalfState::Up, SpinHalfState::Down]
                .into_iter()
                .cycle()
                .take(6),
            &space,
        )
        .unwrap()
    };
    let hamiltonian = || {
        Spin::try_operator_sum(sites.windows(2).flat_map(|pair| {
            [O::Sx, O::Sy, O::Sz]
                .map(|axis| Spin::operator_product_from([(axis, &pair[0]), (axis, &pair[1])]))
        }))
        .unwrap()
        .scaled(-1.)
        .bind(&space)
        .unwrap()
    };
    let h = hamiltonian();
    let psi = neel();
    assert_eq!(psi.expectation(&h).unwrap(), C::new(1.25, 0.));
    measure("build_chain", || (neel(), hamiltonian()));
    measure("chain_action", || {
        psi.act(black_box(&h)).unwrap().evaluate().unwrap()
    });
    measure("chain_expectation", || {
        psi.expectation(black_box(&h)).unwrap()
    });
    assert_eq!(h.coordinates(&CartesianBasis).unwrap().len(), 15);
    measure("chain_coordinates", || {
        black_box(&h).coordinates(&CartesianBasis).unwrap()
    });
    measure("chain_total", || {
        neel().expectation(&hamiltonian()).unwrap()
    });
}
