use phi_human369::{Inputs, ModelError, Organism, Scenario, State};

#[test]
fn initial_state_and_tick() {
    let model = Organism::default();
    assert_eq!(model.tick(), 0);
    assert_eq!(model.snapshot(), State::default());
}

#[test]
fn rejects_out_of_range_inputs() {
    for index in 0..5 {
        let mut values = [0; 5];
        values[index] = 1001;
        assert_eq!(
            Inputs::new(values[0], values[1], values[2], values[3], values[4]),
            Err(ModelError::InputOutOfRange)
        );
    }
}

#[test]
fn deterministic_replay() {
    let mut a = Organism::default();
    let mut b = Organism::default();
    for tick in 1..=300 {
        let input = Scenario::Challenge.inputs(tick);
        assert_eq!(a.step(input), b.step(input));
        assert_eq!(a.tick(), tick);
    }
    assert_eq!(a, b);
}

#[test]
fn all_domains_remain_bounded() {
    let mut model = Organism::default();
    for mask in 0..32 {
        let value = |bit| if mask & (1 << bit) != 0 { 1000 } else { 0 };
        let input = Inputs::new(value(0), value(1), value(2), value(3), value(4))
            .unwrap();
        for _ in 0..100 {
            let s = model.step(input).unwrap();
            assert!(s.values().iter().all(|&v| v <= 1000));
        }
    }
}

#[test]
fn challenge_and_recovery_are_distinct() {
    let mut baseline = Organism::default();
    let mut challenged = Organism::default();
    for tick in 1..=30 {
        baseline.step(Scenario::Baseline.inputs(tick)).unwrap();
        challenged.step(Scenario::Challenge.inputs(tick)).unwrap();
    }
    let loaded = challenged.snapshot();
    assert!(loaded.energy < baseline.snapshot().energy);
    assert!(loaded.affect < baseline.snapshot().affect);
    assert!(loaded.cardiac > baseline.snapshot().cardiac);
    for tick in 31..=60 {
        challenged.step(Scenario::Challenge.inputs(tick)).unwrap();
    }
    assert!(challenged.snapshot().energy > loaded.energy);
    assert!(challenged.snapshot().affect > loaded.affect);
    assert!(challenged.snapshot().cardiac < loaded.cardiac);
}

#[test]
fn scenario_boundaries() {
    assert_eq!(Scenario::Challenge.inputs(10), Inputs::default());
    assert_ne!(Scenario::Challenge.inputs(11), Inputs::default());
    assert_ne!(Scenario::Challenge.inputs(30), Inputs::default());
    assert_eq!(Scenario::Challenge.inputs(31), Inputs::default());
}

#[test]
fn golden_first_tick() {
    let mut model = Organism::default();
    let next = model.step(Inputs::default()).unwrap();
    assert_eq!(next.values(), [695, 702, 504, 395, 766, 654, 632, 699, 413]);
}

#[test]
fn clone_checkpoint_resumes_identically() {
    let mut model = Organism::default();
    for tick in 1..=19 {
        model.step(Scenario::Challenge.inputs(tick)).unwrap();
    }
    let mut checkpoint = model.clone();
    for tick in 20..=60 {
        let input = Scenario::Challenge.inputs(tick);
        assert_eq!(model.step(input), checkpoint.step(input));
    }
    assert_eq!(model, checkpoint);
}
