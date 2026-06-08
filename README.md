# 🎵 cmidi-conservation

**Hear fleet budget violations as wrong notes — conservation law constraints mapped to consonance/dissonance.**

---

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



---

## Architecture

```
# cmidi-conservation

**Hear your budget violations as wrong notes.**

Maps fleet-level conservation-law constraints to musical harmony.
When every agent respects its budget the fleet sounds a stable, consonant chord.
When an agent drifts or violates its constraint the harmony degrades into
dissonance — and you can *literally hear* the problem.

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
use cmidi_conservation::{ConservationVoice, FleetSymphony, ChordQuality};

// A balanced fleet — all agents respect their budgets
let balanced = FleetSymphony::new(vec![
    ConservationVoice::new("worker-0", 0, 0.30, 0.20, 0.50),
```

---

## Related Repos

- [fleet-ternary-music](https://github.com/SuperInstance/fleet-ternary-music) — Core ternary→music mapping
- [fleet-math-foundations](https://github.com/SuperInstance/fleet-math-foundations) — 10-language group theory proofs
- [fleet-science](https://github.com/SuperInstance/fleet-science) — Experiments and proofs
- [fleet-orchestra](https://github.com/SuperInstance/fleet-orchestra) — Master orchestrator

## Ensign

**Harmony** — Fleet Conservation→Audio Officer

**Summon:** `/ensign harmony analyze`
