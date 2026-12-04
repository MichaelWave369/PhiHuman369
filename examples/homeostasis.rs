use phi_human369::{Inputs, homeostasis::{Disturbance, Homeostasis}};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let scenario = match args.next().as_deref() {
        None | Some("baseline") => Disturbance::Baseline,
        Some("hypoxia") => Disturbance::Hypoxia,
        Some("heat") => Disturbance::Heat,
        Some("cold") => Disturbance::Cold,
        _ => return Err("usage: homeostasis [baseline|hypoxia|heat|cold]".into()),
    };
    if args.next().is_some() {
        return Err("usage: homeostasis [baseline|hypoxia|heat|cold]".into());
    }
    let mut h = Homeostasis::default();
    let mut out = io::stdout().lock();
    writeln!(out, "tick,oxygen_before,oxygen_offered,oxygen_accepted,oxygen_rejected,demand,delivered,unmet,oxygen_after,waste_before,waste_removed,waste_generated,waste_after,ventilation,perfusion,temperature,cooling,heating,endocrine,cell_energy_before,cell_energy_offered,cell_energy_accepted,cell_energy_rejected,cell_energy_consumed,cell_energy_after,cognition")?;
    for tick in 1..=150 {
        let r = h.step(Inputs::default(), scenario.environment(tick)).map_err(|e| format!("{e:?}"))?;
        let g = r.gas;
        let s = r.organs;
        let c = r.cellular;
        let values = [g.oxygen_before,g.offered,g.accepted,g.rejected,g.demand,g.delivered,g.unmet,g.oxygen_after,
            g.waste_before,g.removed,g.generated,g.waste_after,u32::from(s.ventilation),u32::from(s.perfusion),
            u32::from(s.temperature),u32::from(s.cooling),u32::from(s.heating),u32::from(s.endocrine),
            c.before,c.offered,c.accepted,c.rejected,c.consumed,c.after,u32::from(r.organism.cognition)];
        write!(out, "{tick}")?;
        for value in values { write!(out, ",{value}")?; }
        writeln!(out)?;
    }
    out.flush()?;
    Ok(())
}
