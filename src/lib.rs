//! Synthetic research model. No variable is a clinical measurement.
#![forbid(unsafe_code)]

pub mod cellular;
pub mod homeostasis;

/// A normalized synthetic state. Each component is bounded to 0..=1000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub cognition: u16,
    pub cellular: u16,
    pub expression: u16,
    pub cardiac: u16,
    pub energy: u16,
    pub self_model: u16,
    pub awareness: u16,
    pub affect: u16,
    pub adaptation: u16,
}

impl Default for State {
    fn default() -> Self {
        Self {
            cognition: 700,
            cellular: 700,
            expression: 500,
            cardiac: 400,
            energy: 750,
            self_model: 650,
            awareness: 650,
            affect: 700,
            adaptation: 400,
        }
    }
}

impl State {
    pub fn values(self) -> [u16; 9] {
        [
            self.cognition,
            self.cellular,
            self.expression,
            self.cardiac,
            self.energy,
            self.self_model,
            self.awareness,
            self.affect,
            self.adaptation,
        ]
    }
}

/// Abstract environmental inputs, normalized to 0..=1000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inputs {
    stress: u16,
    activity: u16,
    nutrition: u16,
    rest: u16,
    stimulus: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelError {
    InputOutOfRange,
    TickOverflow,
}

impl Inputs {
    pub fn new(
        stress: u16,
        activity: u16,
        nutrition: u16,
        rest: u16,
        stimulus: u16,
    ) -> Result<Self, ModelError> {
        if [stress, activity, nutrition, rest, stimulus]
            .iter()
            .any(|&v| v > 1000)
        {
            return Err(ModelError::InputOutOfRange);
        }
        Ok(Self {
            stress,
            activity,
            nutrition,
            rest,
            stimulus,
        })
    }
}

impl Default for Inputs {
    fn default() -> Self {
        Self {
            stress: 100,
            activity: 200,
            nutrition: 750,
            rest: 700,
            stimulus: 400,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Organism {
    state: State,
    tick: u64,
}

/// Relax toward a synthetic target. All arithmetic fits in i32.
/// Integer division intentionally truncates toward zero for replay stability.
fn approach(current: u16, target: i32, divisor: i32) -> u16 {
    let current = i32::from(current);
    let delta = (target.clamp(0, 1000) - current) / divisor;
    (current + delta).clamp(0, 1000) as u16
}

impl Organism {
    pub fn snapshot(&self) -> State {
        self.state
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Synchronous update: all domains read the same previous snapshot.
    /// The next snapshot is committed only after the tick counter is checked.
    pub fn step(&mut self, input: Inputs) -> Result<State, ModelError> {
        let tick = self.tick.checked_add(1).ok_or(ModelError::TickOverflow)?;
        let s = self.state;
        let stress = i32::from(input.stress);
        let activity = i32::from(input.activity);
        let nutrition = i32::from(input.nutrition);
        let rest = i32::from(input.rest);
        let stimulus = i32::from(input.stimulus);
        let energy = i32::from(s.energy);
        let affect = i32::from(s.affect);
        let awareness = i32::from(s.awareness);
        let cellular = i32::from(s.cellular);
        let adaptation = i32::from(s.adaptation);

        let next = State {
            cognition: approach(
                s.cognition,
                (energy + affect + awareness) / 3 - stress / 5,
                4,
            ),
            cellular: approach(
                s.cellular,
                (energy + nutrition + rest) / 3 - stress / 5,
                6,
            ),
            expression: approach(s.expression, (cellular + adaptation) / 2, 12),
            cardiac: approach(s.cardiac, 250 + activity / 2 + stress / 3, 3),
            energy: approach(
                s.energy,
                (nutrition + rest) / 2 + 200 - activity / 3 - stress / 4,
                5,
            ),
            self_model: approach(
                s.self_model,
                (i32::from(s.cognition) + awareness + affect) / 3,
                8,
            ),
            awareness: approach(s.awareness, (stimulus + energy) / 2, 4),
            affect: approach(s.affect, (rest + energy) / 2 - stress / 3, 5),
            adaptation: approach(
                s.adaptation,
                (stimulus + cellular) / 2 - stress / 6,
                10,
            ),
        };
        self.state = next;
        self.tick = tick;
        Ok(next)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Baseline,
    Challenge,
}

impl Scenario {
    pub fn inputs(self, next_tick: u64) -> Inputs {
        if self == Self::Challenge && (11..=30).contains(&next_tick) {
            Inputs {
                stress: 850,
                activity: 750,
                nutrition: 400,
                rest: 150,
                stimulus: 800,
            }
        } else {
            Inputs::default()
        }
    }
}

#[cfg(test)]
mod internal_tests {
    use super::*;

    #[test]
    fn overflow_does_not_mutate() {
        let mut model = Organism {
            tick: u64::MAX,
            ..Organism::default()
        };
        let before = model.clone();
        assert_eq!(model.step(Inputs::default()), Err(ModelError::TickOverflow));
        assert_eq!(model, before);
    }
}
