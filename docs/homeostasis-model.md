# R0.3 Homeostasis model and provenance

Model ID: phi-human369.homeostasis.r03
Evidence level: SYNTHETIC
Parameters: authored illustrative constants, no empirical calibration or reference dataset. All indices, gas tokens, energy tokens and ticks are abstract and dimensionless. Temperature is an index, not degrees; gas tokens are not molecules, concentrations or partial pressures. No clinical interpretation.

## State and order

The R0.2 cellular and R0.1 organism states are retained. The new state contains oxygen (capacity 1000, initial 650), waste (capacity 2000, initial 300), ventilation and perfusion (initial 400), temperature (initial 500), cooling/heating (initial zero), endocrine stress (initial 100). All actuator and index values are bounded 0–1000.

Each controller reads prior organ state, computes a clamped target, and relaxes toward it by integer division with truncation toward zero. Ventilation responds to oxygen deficit, excess waste and activity; perfusion responds to oxygen deficit, activity and prior endocrine state. Heating/cooling respond to deviations from 500; endocrine responds to external stress, oxygen deficit and thermal deviation. Exact constants and divisors are in src/homeostasis.rs. New actuators operate in the same tick. No explicit anatomy, hormone species or fluid dynamics are modeled.

## Accounting and coupling

1. Environmental oxygen offers floor(oxygen availability * ventilation / 4000), limited by free oxygen storage.
2. Waste removal is limited by existing waste and floor((ventilation + perfusion)/18).
3. Demand is 30 + floor(activity/10). Delivery is bounded by demand, available oxygen, perfusion capacity and remaining waste capacity. A delivered oxygen token generates one waste token by definition. Unmet demand is recorded, not silently discarded.
4. Offered oxygen = accepted + rejected; oxygen before + accepted = oxygen after + delivered; demand = delivered + unmet; waste before + generated = waste after + removed. Gas and cellular energy ledgers are separate. There is no physical stoichiometry or energy conversion claim.
5. The cellular nutrition input is gated by delivered/demand; effective stress adds oxygen shortage, endocrine and thermal proxies. R0.2 computes its own conserved token ledger and couples to the R0.1 organism.
6. Temperature is updated from prior temperature, activity, consumed cellular energy proxy, signed ambient exchange, heating and cooling, then clamped. This is not a thermodynamic energy balance. All states commit after successful updates.

## Verification and limitations

The example provides baseline, low-oxygen, hot and cold environments; disturbances occur on ticks 11–70 followed by baseline to tick 150. Tests cover exact first tick, conservation, extreme inputs, bounded states, controller response and recovery, oxygen deprivation, replay and scenario boundaries. Software verification does not establish biological validity. R0.3 has no blood pressure, real respiratory kinetics, real endocrine dynamics, calibrated physiology, medical device functionality or evidence of consciousness. Future empirical modules require sources, licenses, real units, calibration and independent validation.
