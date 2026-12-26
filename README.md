# 🎵 cmidi-conservation

**Hear your budget violations as wrong notes.**

Maps fleet-level conservation-law constraints to musical harmony.
When every agent respects its budget the fleet sounds a stable, consonant chord.
When an agent drifts or violates its constraint the harmony degrades into
dissonance — and you can *literally hear* the problem.

It watches budgets and reports them. It does not enforce them.

## Install

```sh
cargo add cmidi-conservation
```

## Core Concept

A conservation law says **γ + η = C** (some quantity is conserved).
In music, a chord is *consonant* when its notes satisfy simple integer
frequency ratios and *dissonant* when they don't.

| Fleet state | Musical analogue | Feeling |
|-------------|-----------------|---------|
| All agents balanced | **Major chord** | Stable, pleasant |
| Slight drift | **Minor chord** | Cautious, melancholy |
| Significant drift | **Diminished chord** | Tense, unstable |
| Violation | **Tone cluster** | Alarming, harsh |

## Quick Start

```rust
use cmidi_conservation::{ChordQuality, ConservationVoice, FleetSymphony};

// A balanced fleet — all agents respect their budgets
let balanced = FleetSymphony::new(vec![
    ConservationVoice::new("worker-0", 0, 0.30, 0.20, 0.50),
    ConservationVoice::new("worker-1", 1, 0.25, 0.25, 0.50),
], 1.00, 0.01);
assert_eq!(balanced.chord_quality(), ChordQuality::Major);

// One agent over and one under do not cancel out
let drifting = FleetSymphony::new(vec![
    ConservationVoice::new("worker-0", 0, 0.70, 0.30, 0.50),
    ConservationVoice::new("worker-1", 1, 0.00, 0.00, 0.50),
], 1.00, 0.01);
assert_eq!(drifting.chord_quality(), ChordQuality::Cluster);
println!("{}", drifting.report());
```

Health is 1 minus the error as a share of the total budget, where the error is
the larger of the fleet's net error and the sum of each agent's own error.
"Major (balanced)" is reported only when every budget holds within the tolerance.
NaN and other impossible numbers sound as alarms.

## The Connection to the SuperInstance Fleet

This repo was built by **Forgemaster** (ProArt RTX4050) as part of the
SuperInstance mathematics research program. It connects to the MIDI fleet
(180 repos) through the shared ternary group structure:

### Direct connections




| This repo | Fleet counterpart | What they share |
|-----------|------------------|-----------------|
| Conservation→MIDI | fleet-music-theorist | MIDI analysis |
| Dissonance detection | fleet-ternary-music | Interval dissonance |
| Budget violation→sound | fleet-midi-text2midi | Text→MIDI generation |

## Version history

See [CHANGELOG.md](CHANGELOG.md).

## License

MIT

## Related Repos

- [fleet-ternary-music](https://github.com/SuperInstance/fleet-ternary-music) — Core ternary→music mapping
- [fleet-math-foundations](https://github.com/SuperInstance/fleet-math-foundations) — 10-language group theory proofs
- [fleet-science](https://github.com/SuperInstance/fleet-science) — Experiments and proofs
- [fleet-orchestra](https://github.com/SuperInstance/fleet-orchestra) — Master orchestrator

## Ensign

**Harmony** — Fleet Conservation→Audio Officer

**Summon:** `/ensign harmony analyze`
