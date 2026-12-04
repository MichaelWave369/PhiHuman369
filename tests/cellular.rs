use phi_human369::cellular::{CoupledOrganism, Network, CELL_CAPACITY, RESERVOIR_CAPACITY, MODEL_ID, EVIDENCE_LEVEL};
use phi_human369::{Inputs, ModelError, Scenario};

#[test]
fn first_tick_accounting() {
    let mut n = Network::default();
    let l = n.step(Inputs::default(), 400).unwrap();
    assert_eq!((l.before, l.accepted, l.transferred, l.consumed, l.after),
        (7200, 150, 360, 234, 7116));
    assert_eq!(n.reservoir(), 1590);
    assert_eq!(n.mean_energy(), 614);
    assert_eq!(n.cells()[0].signal, 200);
    assert!(l.conserved());
}

#[test]
fn signals_propagate_one_edge_per_tick_and_decay() {
    let mut n = Network::default();
    let stimulus = Inputs::new(0, 0, 1000, 1000, 1000).unwrap();
    let quiet = Inputs::new(0, 0, 1000, 1000, 0).unwrap();
    n.step(stimulus, 0).unwrap();
    assert_eq!(n.cells()[0].signal, 500);
    assert_eq!(n.cells()[1].signal, 0);
    n.step(quiet, 0).unwrap();
    assert_eq!(n.cells()[1].signal, 125);
    assert_eq!(n.cells()[8].signal, 125);
    assert_eq!(n.cells()[2].signal, 0);
    for _ in 0..80 {
        n.step(quiet, 0).unwrap();
    }
    assert_eq!(n.mean_signal(), 0);
}

#[test]
fn extreme_inputs_conserve_and_bound_energy() {
    let mut n = Network::default();
    for mask in 0..32 {
        let bit = |i| if mask & (1 << i) == 0 { 0 } else { 1000 };
        let input = Inputs::new(bit(0), bit(1), bit(2), bit(3), bit(4)).unwrap();
        for _ in 0..200 {
            let l = n.step(input, bit(0)).unwrap();
            assert!(l.conserved());
            assert_eq!(n.total(), l.after);
            assert!(n.reservoir() <= RESERVOIR_CAPACITY);
            assert!(n.cells().iter().all(|c| c.energy <= CELL_CAPACITY && c.signal <= 1000));
        }
    }
}

#[test]
fn starvation_records_unmet_demand_and_recovery() {
    let mut n = Network::default();
    let scarce = Inputs::new(1000, 1000, 0, 0, 0).unwrap();
    for _ in 0..300 {
        n.step(scarce, 1000).unwrap();
    }
    let l = n.step(scarce, 1000).unwrap();
    assert_eq!(n.total(), 0);
    assert!(l.unmet > 0);
    let recovery = Inputs::new(0, 0, 1000, 1000, 0).unwrap();
    for _ in 0..90 {
        n.step(recovery, 0).unwrap();
    }
    assert!(n.mean_energy() > 0);
}

#[test]
fn invalid_cardiac_is_atomic() {
    let mut n = Network::default();
    let before = n.clone();
    assert_eq!(n.step(Inputs::default(), 1001), Err(ModelError::InputOutOfRange));
    assert_eq!(n, before);
}

#[test]
fn coupled_replay_and_challenge() {
    let mut a = CoupledOrganism::default();
    let mut b = a.clone();
    let mut baseline = a.clone();
    for tick in 1..=30 {
        let input = Scenario::Challenge.inputs(tick);
        assert_eq!(a.step(input), b.step(input));
        baseline.step(Scenario::Baseline.inputs(tick)).unwrap();
    }
    assert_eq!(a, b);
    assert!(a.network().mean_energy() < baseline.network().mean_energy());
    assert!(a.snapshot().energy < baseline.snapshot().energy);
    for tick in 31..=60 {
        let input = Scenario::Challenge.inputs(tick);
        assert_eq!(a.step(input), b.step(input));
    }
    assert_eq!(a, b);
    assert_eq!(a.network().tick(), 60);
}

#[test]
fn provenance_never_claims_validation() {
    assert_eq!(MODEL_ID, "phi-human369.cellular.r02");
    assert_eq!(EVIDENCE_LEVEL, "SYNTHETIC");
    assert!(include_str!("../docs/cellular-model.md").contains(MODEL_ID));
}
