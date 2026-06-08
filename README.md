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
    ConservationVoice::new("worker-1", 1, 0.25, 0.25, 0.50),
    ConservationVoice::new("worker-2", 2, 0.40, 0.10, 0.50),
], 1.50, 0.01);

assert!(balanced.is_healthy());
assert_eq!(balanced.chord_quality(), ChordQuality::Major);

// An overspending fleet — agent-1 blows its budget
let overspent = FleetSymphony::new(vec![
    ConservationVoice::new("worker-0", 0, 0.30, 0.20, 0.50),
    ConservationVoice::new("worker-1", 1, 0.60, 0.50, 0.50), // 220% utilization!
], 1.00, 0.01);

assert!(!overspent.is_healthy());
assert_ne!(overspent.chord_quality(), ChordQuality::Major);
```

## Mapping Tables

### Health → Chord Quality

| `health()` range | Chord quality | Interpretation |
|-------------------|---------------|----------------|
| > 0.90 | Major | Fleet balanced |
| > 0.70 | Minor | Slight drift |
| > 0.40 | Diminished | Significant drift |
| ≤ 0.40 | Cluster | Violation |

### Deviation → Semitones

Each 10% deviation from perfect utilization (1.0) maps to 1 semitone.

| Utilization | Deviation | Semitones | Note (from C4) |
|-------------|-----------|-----------|-----------------|
| 0.80 | −20% | −2 | Bb3 |
| 0.90 | −10% | −1 | B3 |
| 1.00 | 0% | 0 | **C4** (root) |
| 1.10 | +10% | +1 | C#4 |
| 1.20 | +20% | +2 | D4 |

### Interval → Dissonance

| Semitones | Interval | Dissonance |
|-----------|----------|------------|
| 0 | Unison | 0.0 |
| 1 / 11 | Minor 2nd / Major 7th | 1.0 |
| 2 / 10 | Major 2nd / Minor 7th | 0.6 |
| 3 / 9 | Minor 3rd / Major 6th | 0.3 |
| 4 / 8 | Major 3rd / Minor 6th | 0.2 |
| 5 / 7 | Perfect 4th / 5th | 0.1 |
| 6 | Tritone | 0.9 |

## Monitoring

Track fleet health over time with `MonitoringStream`:

```rust
use cmidi_conservation::{MonitoringStream, FleetSymphony, ConservationVoice};

let mut monitor = MonitoringStream::new(0.8); // alert below 80%

for _ in 0..10 {
    let fleet = FleetSymphony::new(vec![
        ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    ], 0.5, 0.01);
    monitor.tick(&fleet);
}

println!("History: {} snapshots", monitor.history().len());
if let Some(alert) = monitor.alert() {
    println!("Alert! {} — health {:.1}%", alert.severity, alert.health * 100.0);
}
```

## Reports

Generate reports in multiple formats:

```rust
use cmidi_conservation::{ConservationVoice, FleetSymphony, Report};

let fleet = FleetSymphony::new(vec![
    ConservationVoice::new("worker-0", 0, 0.3, 0.2, 0.5),
], 0.5, 0.01);

let report = Report::new(&fleet);
println!("{}", report.text());     // one-line summary
println!("{}", report.json());     // structured JSON
println!("{}", report.markdown()); // full markdown document
```

## MIDI Export

Export fleet health as raw bytes suitable for SysEx or `.mid` files:

```rust
let bytes = fleet.to_midi_health_bytes();
// Header: health, chord_quality, dissonance, counts
// Then 3 bytes per agent: pitch, velocity, tension
```

## Feature Flags

| Feature | Default | Description |
|---------|---------|-------------|
| `serde` | off | `Serialize` / `Deserialize` for all public types |

## API Reference

See [docs.rs/cmidi-conservation](https://docs.rs/cmidi-conservation) for full API docs.

## Related Crates

- [`conservation-law`](https://crates.io/crates/conservation-law) — defines the γ + η = C invariant
- [`cmidi-core`](https://crates.io/crates/cmidi-core) — low-level MIDI event types

## License

MIT
