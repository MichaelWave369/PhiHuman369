use phi_human369::{Inputs, ModelError};
use phi_human369::homeostasis::{
    Disturbance, Environment, Homeostasis, OrganState, OXYGEN_CAPACITY, WASTE_CAPACITY,
    MODEL_ID, EVIDENCE_LEVEL,
};

#[test]
fn initial_state() {
    let model = Homeostasis::default();
    assert_eq!(model.organs(), OrganState::default());
    assert_eq!(model.tick(), 0);
}

#[test]
fn rejects_invalid_environment() {
    assert_eq!(Environment::new(1001, 500), Err(ModelError::InputOutOfRange));
    assert_eq!(Environment::new(900, 1001), Err(ModelError::InputOutOfRange));
}

#[test]
fn first_tick_golden_ledger() {
    let mut h = Homeostasis::default();
    let r = h.step(Inputs::default(), Environment::default()).unwrap();
    assert_eq!(r.organs.ventilation, 367);
    assert_eq!(r.organs.perfusion, 394);
    assert_eq!((r.gas.offered, r.gas.delivered, r.gas.removed), (82, 50, 42));
    assert_eq!((r.gas.oxygen_after, r.gas.waste_after), (682, 308));
    assert!(r.gas.conserved() && r.cellular.conserved());
}

#[test]
fn bounded_and_conserved_under_extremes() {
    let mut h = Homeostasis::default();
    for mask in 0..128 {
        let bit = |i| if mask & (1 << i) == 0 { 0 } else { 1000 };
        let input = Inputs::new(bit(0), bit(1), bit(2), bit(3), bit(4)).unwrap();
        let env = Environment::new(bit(5), bit(6)).unwrap();
        for _ in 0..100 {
            let r = h.step(input, env).unwrap();
            assert!(r.gas.conserved());
            assert!(r.cellular.conserved());
            assert!(r.organs.oxygen <= OXYGEN_CAPACITY && r.organs.waste <= WASTE_CAPACITY);
            assert!([r.organs.ventilation, r.organs.perfusion, r.organs.temperature,
                r.organs.cooling, r.organs.heating, r.organs.endocrine].iter().all(|&v| v <= 1000));
            assert!(r.organism.values().iter().all(|&v| v <= 1000));
        }
    }
    assert_eq!(h.tick(), 12800);
}

#[test]
fn hypoxia_triggers_feedback_and_recovery() {
    let mut h = Homeostasis::default();
    let mut b = h.clone();
    let mut unmet = 0;
    for tick in 1..=70 {
        let r = h.step(Inputs::default(), Disturbance::Hypoxia.environment(tick)).unwrap();
        unmet += r.gas.unmet;
        b.step(Inputs::default(), Environment::default()).unwrap();
    }
    let challenged = h.organs();
    assert!(unmet > 0);
    assert!(challenged.oxygen < b.organs().oxygen);
    assert!(challenged.ventilation > b.organs().ventilation);
    assert!(challenged.endocrine > b.organs().endocrine);
    for tick in 71..=150 {
        let r = h.step(Inputs::default(), Disturbance::Hypoxia.environment(tick)).unwrap();
        if tick == 150 { assert_eq!(r.gas.unmet, 0); }
    }
    assert!(h.organs().oxygen > challenged.oxygen);
    assert!(h.organs().ventilation < challenged.ventilation);
}

#[test]
fn thermal_controllers_respond_in_both_directions() {
    let mut hot = Homeostasis::default();
    let mut cold = hot.clone();
    for tick in 1..=70 {
        hot.step(Inputs::default(), Disturbance::Heat.environment(tick)).unwrap();
        cold.step(Inputs::default(), Disturbance::Cold.environment(tick)).unwrap();
    }
    let hot_disturbed = hot.organs();
    let cold_disturbed = cold.organs();
    assert!(hot_disturbed.temperature > 500 && hot_disturbed.cooling > 0);
    assert!(cold_disturbed.temperature < 500 && cold_disturbed.heating > 0);
    for _ in 71..=150 {
        hot.step(Inputs::default(), Environment::default()).unwrap();
        cold.step(Inputs::default(), Environment::default()).unwrap();
    }
    assert!(hot.organs().temperature < hot_disturbed.temperature);
    assert!(cold.organs().temperature > cold_disturbed.temperature);
}

#[test]
fn no_oxygen_means_unmet_demand_and_no_nutrient_supply() {
    let mut h = Homeostasis::default();
    let env = Environment::new(0, 500).unwrap();
    for _ in 0..100 {
        h.step(Inputs::default(), env).unwrap();
    }
    let r = h.step(Inputs::default(), env).unwrap();
    assert_eq!(r.gas.delivered, 0);
    assert_eq!(r.gas.unmet, r.gas.demand);
    assert_eq!(r.cellular.offered, 0);
    assert!(r.gas.conserved() && r.cellular.conserved());
}

#[test]
fn deterministic_checkpoint_replay() {
    let mut h = Homeostasis::default();
    for tick in 1..=40 {
        h.step(Inputs::default(), Disturbance::Hypoxia.environment(tick)).unwrap();
    }
    let mut checkpoint = h.clone();
    for tick in 41..=150 {
        let env = Disturbance::Hypoxia.environment(tick);
        assert_eq!(h.step(Inputs::default(), env), checkpoint.step(Inputs::default(), env));
    }
    assert_eq!(h, checkpoint);
}

#[test]
fn scenario_boundaries_and_provenance() {
    for scenario in [Disturbance::Hypoxia, Disturbance::Heat, Disturbance::Cold] {
        assert_eq!(scenario.environment(10), Environment::default());
        assert_ne!(scenario.environment(11), Environment::default());
        assert_ne!(scenario.environment(70), Environment::default());
        assert_eq!(scenario.environment(71), Environment::default());
    }
    assert_eq!(EVIDENCE_LEVEL, "SYNTHETIC");
    assert!(include_str!("../docs/homeostasis-model.md").contains(MODEL_ID));
}
