use std::process::Command;

#[test]
fn offline_csv_contract() {
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_phi-human369"))
            .arg("challenge")
            .output()
            .unwrap()
    };
    let a = run();
    let b = run();
    assert!(a.status.success());
    assert_eq!(a.stdout, b.stdout);
    let text = String::from_utf8(a.stdout).unwrap();
    let rows: Vec<_> = text.lines().collect();
    assert_eq!(rows.len(), 62);
    assert_eq!(rows[0].split(',').count(), 10);
    for (tick, row) in rows[1..].iter().enumerate() {
        let fields: Vec<_> = row.split(',').collect();
        assert_eq!(fields.len(), 10);
        assert_eq!(fields[0].parse::<usize>().unwrap(), tick);
        assert!(fields[1..].iter().all(|v| v.parse::<u16>().unwrap() <= 1000));
    }
}

#[test]
fn unknown_scenario_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_phi-human369"))
        .arg("unknown")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}
