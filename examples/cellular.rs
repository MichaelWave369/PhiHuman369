use phi_human369::{cellular::CoupledOrganism, Scenario};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let scenario = match args.next().as_deref() {
        None | Some("baseline") => Scenario::Baseline,
        Some("challenge") => Scenario::Challenge,
        _ => return Err("usage: cellular [baseline|challenge]".into()),
    };
    if args.next().is_some() {
        return Err("usage: cellular [baseline|challenge]".into());
    }
    let mut model = CoupledOrganism::default();
    let mut out = io::stdout().lock();
    writeln!(out, "tick,before,offered,accepted,rejected,transferred,consumed,unmet,after,reservoir,mean_energy,mean_signal,cognition,cardiac")?;
    for tick in 1..=60 {
        let l = model.step(scenario.inputs(tick)).map_err(|e| format!("{e:?}"))?;
        let n = model.network();
        let s = model.snapshot();
        writeln!(out, "{tick},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            l.before,l.offered,l.accepted,l.rejected,l.transferred,l.consumed,l.unmet,
            l.after,n.reservoir(),n.mean_energy(),n.mean_signal(),s.cognition,s.cardiac)?;
    }
    out.flush()?;
    Ok(())
}
