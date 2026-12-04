# Φ PhiHuman369

**The Human Systems Architecture | PHI369 Labs**

An offline-first, Rust-based research laboratory for coupled human-inspired systems.

R0.1 implements a deterministic synthetic organism with nine state domains: cognition, cellular signaling, gene expression proxy, cardiac activation proxy, metabolism, self-model coherence proxy, awareness, affect regulation and adaptation. These are normalized computational variables, NOT physiological measurements, intelligence scores or evidence of consciousness.

## Run

Install stable Rust (edition 2021).

```sh
cargo test --locked
cargo run --locked -- baseline
cargo run --locked -- challenge
```

The CLI emits CSV (including tick zero), suitable for offline analysis. Challenge applies a synthetic stress/activity load for ticks 11–30, followed by recovery. The simulation uses no network, randomness, personal data or dependencies.

See [architecture](docs/architecture.md) and [roadmap](docs/roadmap.md). All current model coefficients are invented, not empirically calibrated. This is not medical software; do not use it to assess or predict human health.

License selection is pending founder approval.

## R0.2 cellular laboratory

```sh
cargo run --locked --example cellular -- challenge
cargo run --locked --example cellular -- baseline
```

Nine synthetic cells exchange bounded signals over a ring, receive energy from a shared reservoir and record offered, accepted, rejected, consumed and unmet energy per tick. The coupled organism receives cell-derived nutrition and stress proxies, and prior cardiac activation influences cellular demand. R0.1 CLI behavior is preserved. See [model specification and provenance](docs/cellular-model.md). These are invented normalized quantities, not measured cell biology.
