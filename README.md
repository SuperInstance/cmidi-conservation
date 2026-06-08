# cmidi-conservation

> **Hear your budget violations as wrong notes.** Conservation law enforcement through harmonic tension.

## The Insight

The conservation law γ + η = C maps naturally to musical harmony:
- **Balanced** → consonant major chord (sounds good = healthy)
- **Drifting** → minor/diminished (sounds uneasy = caution)
- **Violated** → dissonant cluster (sounds wrong = alarm)

Humans evolved to detect wrong notes instantly. This crate makes budget violations audible.

## What It Does

- Maps each agent's budget utilization to a **pitch** (C4 = balanced, sharp = over, flat = under)
- Maps load to **velocity** (louder = more budget used)
- Maps conservation error to **tension CC** (MIDI CC#102)
- Computes **fleet-wide dissonance** from the resulting chord
- Reports chord quality: Major → Minor → Diminished → Cluster

## Usage

```rust
use cmidi_conservation::*;

let fleet = FleetSymphony::new(vec![
    ConservationVoice::new("api-server", 0, 0.3, 0.2, 0.5),   // balanced
    ConservationVoice::new("db-worker", 1, 0.6, 0.3, 0.5),    // overspent!
], 1.0, 0.01);

println!("{}", fleet.report());
// "Fleet Health: 80.0% | Chord: Minor (drifting) | Dissonance: 0.45 | Unhealthy: 1/2"
```

## Connection to Conservation Law

From `si-noether-agent`: symmetries → conserved quantities. From `si-variational-agent`: Euler-Lagrange with constraint γ+η=C. From `si-conservation-diffusion`: constrained diffusion on the manifold. This crate makes all of that **audible**.

## Tests: 17

## License

MIT
