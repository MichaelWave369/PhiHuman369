use phi_human369::{Organism, Scenario};
use std::io::{self, Write};
use std::process::ExitCode;

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let scenario = match args.next().as_deref() {
        Some("baseline") | None => Scenario::Baseline,
        Some("challenge") => Scenario::Challenge,
        _ => return Err("usage: phi-human369 [baseline|challenge]".into()),
    };
    if args.next().is_some() {
        return Err("usage: phi-human369 [baseline|challenge]".into());
    }
    let mut model = Organism::default();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    writeln!(
        out,
        "tick,cognition,cellular,expression,cardiac,energy,self_model,awareness,affect,adaptation"
    )
    .map_err(|e| e.to_string())?;
    for tick in 0..=60 {
        if tick > 0 {
            model
                .step(scenario.inputs(tick))
                .map_err(|e| format!("{e:?}"))?;
        }
        write!(out, "{}", model.tick()).map_err(|e| e.to_string())?;
        for value in model.snapshot().values() {
            write!(out, ",{value}").map_err(|e| e.to_string())?;
        }
        writeln!(out).map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
