//! R0.3 closed-loop synthetic physiology. All quantities are dimensionless proxies.
use crate::{approach, cellular::{CoupledOrganism, Ledger as CellularLedger}, Inputs, ModelError, State};

pub const MODEL_ID: &str = "phi-human369.homeostasis.r03";
pub const EVIDENCE_LEVEL: &str = "SYNTHETIC";
pub const OXYGEN_CAPACITY: u32 = 1000;
pub const WASTE_CAPACITY: u32 = 2000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Environment {
    oxygen: u16,
    ambient: u16,
}

impl Environment {
    pub fn new(oxygen: u16, ambient: u16) -> Result<Self, ModelError> {
        if oxygen > 1000 || ambient > 1000 {
            return Err(ModelError::InputOutOfRange);
        }
        Ok(Self { oxygen, ambient })
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self { oxygen: 900, ambient: 500 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrganState {
    pub oxygen: u32,
    pub waste: u32,
    pub ventilation: u16,
    pub perfusion: u16,
    pub temperature: u16,
    pub cooling: u16,
    pub heating: u16,
    pub endocrine: u16,
}

impl Default for OrganState {
    fn default() -> Self {
        Self {
            oxygen: 650,
            waste: 300,
            ventilation: 400,
            perfusion: 400,
            temperature: 500,
            cooling: 0,
            heating: 0,
            endocrine: 100,
        }
    }
}

/// Oxygen and waste tokens are separate ledgers; delivery generates one waste
/// token per delivered oxygen token by model definition, not real stoichiometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GasLedger {
    pub oxygen_before: u32,
    pub offered: u32,
    pub accepted: u32,
    pub rejected: u32,
    pub demand: u32,
    pub delivered: u32,
    pub unmet: u32,
    pub oxygen_after: u32,
    pub waste_before: u32,
    pub removed: u32,
    pub generated: u32,
    pub waste_after: u32,
}

impl GasLedger {
    pub fn conserved(self) -> bool {
        u64::from(self.offered) == u64::from(self.accepted) + u64::from(self.rejected)
            && u64::from(self.oxygen_before) + u64::from(self.accepted)
                == u64::from(self.oxygen_after) + u64::from(self.delivered)
            && u64::from(self.demand) == u64::from(self.delivered) + u64::from(self.unmet)
            && self.generated == self.delivered
            && u64::from(self.waste_before) + u64::from(self.generated)
                == u64::from(self.waste_after) + u64::from(self.removed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickReport {
    pub gas: GasLedger,
    pub cellular: CellularLedger,
    pub organs: OrganState,
    pub organism: State,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Homeostasis {
    organs: OrganState,
    coupled: CoupledOrganism,
}

impl Homeostasis {
    pub fn organs(&self) -> OrganState { self.organs }

    pub fn organism(&self) -> State { self.coupled.snapshot() }

    pub fn tick(&self) -> u64 { self.coupled.network().tick() }

    /// Stage all updates before committing, preserving atomicity of the coupled state.
    pub fn step(&mut self, input: Inputs, environment: Environment) -> Result<TickReport, ModelError> {
        let s = self.organs;
        let activity = u32::from(input.activity);
        let stress = u32::from(input.stress);
        let deficit = 650_u32.saturating_sub(s.oxygen);
        let excess_waste = s.waste.saturating_sub(300);

        // Controllers read prior state. New commands actuate within this tick.
        let ventilation = approach(s.ventilation,
            (250 + activity / 4 + deficit + excess_waste / 2) as i32, 3);
        let perfusion = approach(s.perfusion,
            (250 + activity / 2 + deficit / 2 + u32::from(s.endocrine) / 4) as i32, 4);
        let cooling = approach(s.cooling,
            (u32::from(s.temperature).saturating_sub(500) * 5) as i32, 3);
        let heating = approach(s.heating,
            (500_u32.saturating_sub(u32::from(s.temperature)) * 5) as i32, 3);
        let endocrine = approach(s.endocrine,
            (stress + deficit / 2 + u32::from(s.temperature.abs_diff(500)) / 2) as i32, 6);

        let offered = u32::from(environment.oxygen) * u32::from(ventilation) / 4000;
        let accepted = offered.min(OXYGEN_CAPACITY - s.oxygen);
        let removed = s.waste.min((u32::from(ventilation) + u32::from(perfusion)) / 18);
        let waste_remaining = s.waste - removed;
        let demand = 30 + activity / 10;
        let delivered = demand
            .min(s.oxygen + accepted)
            .min(20 + u32::from(perfusion) / 4)
            .min(WASTE_CAPACITY - waste_remaining);
        let gas = GasLedger {
            oxygen_before: s.oxygen, offered, accepted, rejected: offered - accepted,
            demand, delivered, unmet: demand - delivered, oxygen_after: s.oxygen + accepted - delivered,
            waste_before: s.waste, removed, generated: delivered, waste_after: waste_remaining + delivered,
        };
        debug_assert!(gas.conserved());

        // Oxygen delivery gates the offered nutrient proxy; not a conversion of
        // gas tokens to energy tokens. Cellular energy has its own ledger.
        let nutrition = u32::from(input.nutrition) * delivered / demand;
        let effective_stress = (stress + gas.unmet * 4 + u32::from(endocrine) / 4
            + u32::from(s.temperature.abs_diff(500)) / 2).min(1000);
        let effective = Inputs::new(effective_stress as u16, input.activity,
            nutrition as u16, input.rest, input.stimulus)?;
        let mut coupled = self.coupled.clone();
        let cellular = coupled.step(effective)?;

        // Signed thermal index balance; not an energy or thermodynamic ledger.
        let thermal = i32::from(s.temperature) + (activity / 25) as i32
            + (cellular.consumed / 90) as i32
            + (i32::from(environment.ambient) - i32::from(s.temperature)) / 12
            - i32::from(cooling) / 20 + i32::from(heating) / 20;
        let organs = OrganState {
            oxygen: gas.oxygen_after, waste: gas.waste_after, ventilation, perfusion,
            temperature: thermal.clamp(0, 1000) as u16, cooling, heating, endocrine,
        };
        let organism = coupled.snapshot();
        self.organs = organs;
        self.coupled = coupled;
        Ok(TickReport { gas, cellular, organs, organism })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disturbance { Baseline, Hypoxia, Heat, Cold }

impl Disturbance {
    pub fn environment(self, tick: u64) -> Environment {
        if !(11..=70).contains(&tick) { return Environment::default(); }
        match self {
            Self::Baseline => Environment::default(),
            Self::Hypoxia => Environment { oxygen: 100, ambient: 500 },
            Self::Heat => Environment { oxygen: 900, ambient: 950 },
            Self::Cold => Environment { oxygen: 900, ambient: 50 },
        }
    }
}
