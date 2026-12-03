# R0.1 architecture and evidence policy

The organism is an abstract synchronous dynamical system. Each tick uses one prior state and a bounded environmental input to produce the next state. Tick duration is intentionally unspecified; units are synthetic normalized integers (0–1000). The integer relaxation update is not a numerical solver for a biological ODE. No RNG, network, or external service is needed.

## Nine domains
| Domain | R0.1 proxy | Future reference |
|---|---|---|
| Cognition | energy, affect and awareness coupling | cognitive modeling |
| Cellular | energy, nutrients and rest coupling | signaling and metabolism |
| Expression | cellular/adaptation proxy | gene regulatory models |
| Cardiac | stress/activity activation | circulation/electrophysiology |
| Metabolism | abstract energy reserve | mass/energy conservation models |
| Self-model | integrated cognitive state | explicit representation, not consciousness |
| Awareness | stimulus/energy coupling | sensory/attention models |
| Affect | stress/rest/energy regulation | behavioral modeling |
| Adaptation | stimulus/cellular coupling | learning and plasticity |

Every coefficient is synthetic and subject to replacement. Evidence levels: SYNTHETIC, SOURCE_REFERENCED, CALIBRATED, INDEPENDENTLY_VALIDATED. A passing software test does not promote model evidence. Future model manifests must include citation, units, parameter provenance, intended scope, calibration data and validation results. Keep empirical physiology, computational analogues and experimental hypotheses distinct. No quantum-brain or consciousness claims are assumed.

## Integration boundaries

Proposed adapters only: PhiVital369 for synthetic telemetry; PHB for shared system concepts; Joyvein369 for affect research; PhiGenesis for lifecycle; PhiMemory9 for memory; PhiPsyche for psychology; PhiMatrix for environment/time; CIVILLAX for synthetic inhabitants. Contracts require separate source review, versioning and explicit provenance. Never treat synthetic state as personal health data or agent sentience evidence.

## Verification

Unit tests cover bounds, deterministic replay, state initialization, synchronous golden step, invalid inputs, scenario boundaries, clone checkpoint continuity and overflow. CLI tests check CSV structure and deterministic output. CI runs debug and release tests on Linux and Windows. Scientific validation is not performed in R0.1.
