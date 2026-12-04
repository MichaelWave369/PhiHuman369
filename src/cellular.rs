//! R0.2 synthetic cellular model. Energy tokens are not physical units.
use crate::{Inputs, ModelError, Organism, State};

pub const CELL_COUNT: usize = 9;
pub const CELL_CAPACITY: u32 = 1000;
pub const RESERVOIR_CAPACITY: u32 = 9000;
pub const MODEL_ID: &str = "phi-human369.cellular.r02";
pub const EVIDENCE_LEVEL: &str = "SYNTHETIC";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub energy: u32,
    pub signal: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ledger {
    pub before: u32,
    pub offered: u32,
    pub accepted: u32,
    pub rejected: u32,
    pub transferred: u32,
    pub consumed: u32,
    pub unmet: u32,
    pub after: u32,
}

impl Ledger {
    pub fn conserved(self) -> bool {
        u64::from(self.offered) == u64::from(self.accepted) + u64::from(self.rejected)
            && u64::from(self.before) + u64::from(self.accepted)
                == u64::from(self.after) + u64::from(self.consumed)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    cells: [Cell; CELL_COUNT],
    reservoir: u32,
    tick: u64,
}

impl Default for Network {
    fn default() -> Self {
        Self {
            cells: [Cell { energy: 600, signal: 0 }; CELL_COUNT],
            reservoir: 1800,
            tick: 0,
        }
    }
}

impl Network {
    pub fn cells(&self) -> &[Cell; CELL_COUNT] {
        &self.cells
    }

    pub fn reservoir(&self) -> u32 {
        self.reservoir
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn total(&self) -> u32 {
        self.reservoir + self.cells.iter().map(|c| c.energy).sum::<u32>()
    }

    pub fn mean_energy(&self) -> u16 {
        (self.cells.iter().map(|c| c.energy).sum::<u32>() / CELL_COUNT as u32) as u16
    }

    pub fn mean_signal(&self) -> u16 {
        (self.cells.iter().map(|c| u32::from(c.signal)).sum::<u32>() / CELL_COUNT as u32) as u16
    }

    pub fn step(&mut self, input: Inputs, cardiac: u16) -> Result<Ledger, ModelError> {
        if cardiac > 1000 {
            return Err(ModelError::InputOutOfRange);
        }
        let tick = self.tick.checked_add(1).ok_or(ModelError::TickOverflow)?;
        let before = self.total();
        let offered = u32::from(input.nutrition) / 5;
        let accepted = offered.min(RESERVOIR_CAPACITY - self.reservoir);
        let mut reservoir = self.reservoir + accepted;
        let mut next = self.cells;
        let demand = 12 + u32::from(input.activity) / 25 + u32::from(input.stress) / 50
            + u32::from(cardiac) / 100;
        let mut consumed = 0;
        let mut unmet = 0;
        let mut transferred = 0;

        // Consumption precedes replenishment. Rotate priority to avoid fixed-index bias.
        for cell in &mut next {
            let used = demand.min(cell.energy);
            cell.energy -= used;
            consumed += used;
            unmet += demand - used;
        }
        let start = (self.tick % CELL_COUNT as u64) as usize;
        for offset in 0..CELL_COUNT {
            let i = (start + offset) % CELL_COUNT;
            let amount = 40_u32.min(reservoir).min(CELL_CAPACITY - next[i].energy);
            next[i].energy += amount;
            reservoir -= amount;
            transferred += amount;
        }
        // Synchronous ring signaling: neighbor values always come from prior state.
        // A signal is a bounded activation proxy, not conserved energy or molecule count.
        for (i, cell) in next.iter_mut().enumerate() {
            let left = self.cells[(i + CELL_COUNT - 1) % CELL_COUNT].signal;
            let right = self.cells[(i + 1) % CELL_COUNT].signal;
            let own = self.cells[i].signal;
            let local = if i == 0 { u32::from(input.stimulus) / 2 } else { 0 };
            let distress = 300_u32.saturating_sub(self.cells[i].energy) / 3;
            let signal = (u32::from(left) + u32::from(right) + u32::from(own)) / 4
                + local + distress;
            cell.signal = signal.min(1000) as u16;
        }

        let after = reservoir + next.iter().map(|c| c.energy).sum::<u32>();
        let ledger = Ledger {
            before, offered, accepted, rejected: offered - accepted,
            transferred, consumed, unmet, after,
        };
        debug_assert!(ledger.conserved());
        self.cells = next;
        self.reservoir = reservoir;
        self.tick = tick;
        Ok(ledger)
    }
}

/// Two-way synthetic coupling; the original R0.1 API remains unchanged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoupledOrganism {
    network: Network,
    organism: Organism,
}

impl CoupledOrganism {
    pub fn network(&self) -> &Network {
        &self.network
    }

    pub fn snapshot(&self) -> State {
        self.organism.snapshot()
    }

    pub fn step(&mut self, input: Inputs) -> Result<Ledger, ModelError> {
        let mut network = self.network.clone();
        let mut organism = self.organism.clone();
        let ledger = network.step(input, organism.snapshot().cardiac)?;
        let effective = Inputs::new(
            (u32::from(input.stress) + u32::from(network.mean_signal()) / 4).min(1000) as u16,
            input.activity,
            network.mean_energy(),
            input.rest,
            input.stimulus,
        )?;
        organism.step(effective)?;
        self.network = network;
        self.organism = organism;
        Ok(ledger)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_overflow_is_atomic() {
        let mut n = Network { tick: u64::MAX, ..Network::default() };
        let old = n.clone();
        assert_eq!(n.step(Inputs::default(), 400), Err(ModelError::TickOverflow));
        assert_eq!(old, n);
    }

    #[test]
    fn full_reservoir_rejects_external_supply() {
        let mut n = Network { reservoir: RESERVOIR_CAPACITY, ..Network::default() };
        let l = n.step(Inputs::default(), 400).unwrap();
        assert_eq!(l.accepted, 0);
        assert_eq!(l.rejected, 150);
        assert!(l.conserved());
    }

    #[test]
    fn rotating_priority_with_one_token() {
        let mut n = Network {
            cells: [Cell { energy: 0, signal: 0 }; CELL_COUNT],
            reservoir: 1,
            tick: 4,
        };
        let l = n.step(Inputs::new(0, 0, 0, 0, 0).unwrap(), 0).unwrap();
        assert_eq!(n.cells[4].energy, 1);
        assert_eq!(l.transferred, 1);
        assert_eq!(l.unmet, 108);
        assert!(l.conserved());
    }
}
