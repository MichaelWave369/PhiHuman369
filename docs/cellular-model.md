# Cellular model and provenance

Model ID: phi-human369.cellular.r02
Evidence level: SYNTHETIC
Parameter source: authored illustrative constants; no calibration dataset or empirical reference.
Units: abstract integer energy tokens, bounded activation indices, dimensionless ticks. No conversion to joules, ATP counts or seconds is specified.

Nine cells form a ring. Initial cell energy is 600 (capacity 1000); reservoir is 1800 (capacity 9000); activation is zero. Each tick offers floor(nutrition/5) tokens to the reservoir, accepting only available capacity. Each cell consumes up to demand = 12 + floor(activity/25) + floor(stress/50) + floor(previous cardiac/100). Unmet demand is accounted separately. Reservoir transfers at most 40 tokens per cell after consumption, with rotating index priority. Transfers cannot create or destroy tokens.

Accounting invariants: offered = accepted + rejected; before + accepted = after + consumed. Rejected supply never enters the system; consumed tokens leave the modeled energy stores. The ledger is per tick, not an accumulated history. No claim is made about thermodynamic conservation outside this abstract accounting boundary.

Activation at the next tick is the sum of prior self and two neighboring activations divided by four (floor), plus half the stimulus at cell zero only and floor(max(0,300-prior cell energy)/3), capped at 1000. Activation is not a conserved quantity. Signals use the prior snapshot regardless of update order.

Coupling: the network reads the prior organism cardiac proxy; the organism receives current mean cell energy as its effective nutrition and external stress plus floor(mean signal/4) capped at 1000. The original inputs for activity, rest and stimulus are unchanged. Both states commit only after successful updates.

Validation: software accounting, boundary, signal propagation/decay, deterministic replay, shortage and recovery fixtures. No scientific calibration or clinical validation. A future empirical model must declare source citations, licenses, parameters with units, calibration datasets and independent validation. This model does not represent real cell signaling chemistry, ion transport, gene regulation, metabolism or a digital twin.
