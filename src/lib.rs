//! # cmidi-conservation — Conservation Law → Musical Harmony
//!
//! **Hear your budget violations as wrong notes.**
//!
//! This crate maps fleet-level conservation-law constraints to musical harmony.
//! When every agent respects its budget the fleet sounds a stable, consonant chord.
//! When an agent drifts or violates its constraint the harmony degrades into
//! dissonance — and you can *literally hear* the problem.
//!
//! ## Core Insight
//!
//! A conservation law says **γ + η = C** (some quantity is conserved).
//! In music, a chord is *consonant* when its notes satisfy simple integer
//! frequency ratios (4:5:6 for a major triad) and *dissonant* when they don't.
//!
//! | Fleet state | Musical analogue |
//! |-------------|-----------------|
//! | All agents balanced | **Major chord** — stable, pleasant |
//! | Slight drift | **Minor chord** — cautious, melancholy |
//! | Significant drift | **Diminished chord** — tense, unstable |
//! | Violation / catastrophic | **Tone cluster** — alarming, harsh |
//!
//! The mapping works because both systems measure *deviation from an ideal*:
//!
//! - Conservation error → **pitch deviation** (semitones from root)
//! - Agent load → **velocity** (loudness)
//! - Error magnitude → **tension CC** (MIDI continuous controller)
//!
//! ## Quick Start
//!
//! ```rust
//! use cmidi_conservation::{ConservationVoice, FleetSymphony, ChordQuality};
//!
//! // ═══ A balanced fleet — all agents respect their budgets ═══
//! let balanced = FleetSymphony::new(vec![
//!     ConservationVoice::new("worker-0", 0, 0.30, 0.20, 0.50),
//!     ConservationVoice::new("worker-1", 1, 0.25, 0.25, 0.50),
//!     ConservationVoice::new("worker-2", 2, 0.40, 0.10, 0.50),
//! ], 1.50, 0.01);
//!
//! assert!(balanced.is_healthy());
//! assert_eq!(balanced.chord_quality(), ChordQuality::Major);
//! println!("{}", balanced.report());
//! // → Fleet Health: 100.0% | Chord: Major | Dissonance: 0.00 | Unhealthy: 0/3
//!
//! // ═══ An overspending fleet — agent-1 blows its budget ═══
//! let overspent = FleetSymphony::new(vec![
//!     ConservationVoice::new("worker-0", 0, 0.30, 0.20, 0.50),
//!     ConservationVoice::new("worker-1", 1, 0.60, 0.50, 0.50), // 1.10 / 0.50 = 220%!
//! ], 1.00, 0.01);
//!
//! assert!(!overspent.is_healthy());
//! // The chord is no longer major — it sounds wrong.
//! assert_ne!(overspent.chord_quality(), ChordQuality::Major);
//! ```
//!
//! ## Architecture
//!
//! ```text
//! ┌────────────────────┐
//! │  ConservationVoice │  per-agent: γ, η, budget → pitch / velocity / tension
//! └─────────┬──────────┘
//!           │ collected into
//!           ▼
//! ┌────────────────────┐
//! │  FleetSymphony     │  whole-fleet chord: health, dissonance, chord quality
//! └─────────┬──────────┘
//!           │ fed into
//!           ▼
//! ┌────────────────────┐
//! │  MonitoringStream  │  time-series: tick, history, alerts
//! └─────────┬──────────┘
//!           │ rendered by
//!           ▼
//! ┌────────────────────┐
//! │  Report            │  text / JSON / markdown / raw MIDI bytes
//! └────────────────────┘
//! ```
//!
//! ## Mapping Tables
//!
//! ### Health → Chord Quality
//!
//! | `health()` range | Chord quality | Interpretation |
//! |-------------------|---------------|----------------|
//! | > 0.90 | Major | Fleet balanced |
//! | > 0.70 | Minor | Slight drift |
//! | > 0.40 | Diminished | Significant drift |
//! | ≤ 0.40 | Cluster | Violation |
//!
//! ### Deviation → Semitones
//!
//! Each 10% deviation from perfect utilization (1.0) maps to 1 semitone.
//!
//! | Utilization | Deviation | Semitones | Note (from C4) |
//! |-------------|-----------|-----------|-----------------|
//! | 0.80 | -20% | -2 | Bb3 |
//! | 0.90 | -10% | -1 | B3 |
//! | 1.00 | 0% | 0 | **C4** (root) |
//! | 1.10 | +10% | +1 | C#4 |
//! | 1.20 | +20% | +2 | D4 |
//!
//! ### Interval → Dissonance
//!
//! | Semitones | Interval | Dissonance |
//! |-----------|----------|------------|
//! | 0 | Unison | 0.0 |
//! | 1 / 11 | Minor 2nd / Major 7th | 1.0 |
//! | 2 / 10 | Major 2nd / Minor 7th | 0.6 |
//! | 3 / 9 | Minor 3rd / Major 6th | 0.3 |
//! | 4 / 8 | Major 3rd / Minor 6th | 0.2 |
//! | 5 / 7 | Perfect 4th / 5th | 0.1 |
//! | 6 | Tritone | 0.9 |
//!
//! ## Feature Flags
//!
//! | Feature | Default | Description |
//! |---------|---------|-------------|
//! | `serde` | off | `Serialize` / `Deserialize` for all public types |
//!
//! ## Related Crates
//!
//! - [`conservation-law`](https://crates.io/crates/conservation-law) — defines the γ + η = C invariant
//! - [`cmidi-core`](https://crates.io/crates/cmidi-core) — low-level MIDI event types

// ═══════════════════════════════════════════════════════════════════════════════
// Module declarations
// ═══════════════════════════════════════════════════════════════════════════════

pub mod chord;
pub mod monitor;
pub mod report;
pub mod symphony;
pub mod voice;

// ═══════════════════════════════════════════════════════════════════════════════
// Re-exports — flat namespace for convenience
// ═══════════════════════════════════════════════════════════════════════════════

pub use chord::ChordQuality;
pub use monitor::{HealthAlert, HealthSnapshot, MonitoringStream};
pub use report::Report;
pub use symphony::FleetSymphony;
pub use voice::ConservationVoice;

// ═══════════════════════════════════════════════════════════════════════════════
// Tests — kept at crate root to exercise the public API as consumers see it
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    // ── helpers ──────────────────────────────────────────────────────────────

    fn balanced_voice(id: &str, ch: u8) -> ConservationVoice {
        ConservationVoice::new(id, ch, 0.3, 0.2, 0.5) // γ+η = 0.5 = budget
    }

    fn overspent_voice(id: &str, ch: u8) -> ConservationVoice {
        ConservationVoice::new(id, ch, 0.6, 0.3, 0.5) // γ+η = 0.9 > 0.5
    }

    // ── ConservationVoice tests ─────────────────────────────────────────────

    #[test]
    fn test_balanced_voice_healthy() {
        let v = balanced_voice("a", 0);
        assert!(v.is_healthy(0.01));
        assert!(v.error() < 0.01);
    }

    #[test]
    fn test_overspent_voice_unhealthy() {
        let v = overspent_voice("a", 0);
        assert!(!v.is_healthy(0.01));
    }

    #[test]
    fn test_pitch_balanced() {
        let v = balanced_voice("a", 0); // utilization = 1.0
        assert_eq!(v.pitch(), 60); // C4 — balanced
    }

    #[test]
    fn test_pitch_overspent() {
        let v = overspent_voice("a", 0); // utilization = 1.8 → +8 semitones
        assert!(
            v.pitch() > 65,
            "Overspent should be sharp: {}",
            v.pitch()
        );
    }

    #[test]
    fn test_velocity_load() {
        let heavy = ConservationVoice::new("a", 0, 0.8, 0.2, 1.0);
        let light = ConservationVoice::new("b", 1, 0.1, 0.1, 1.0);
        assert!(heavy.velocity() > light.velocity());
    }

    #[test]
    fn test_tension_cc() {
        let balanced = balanced_voice("a", 0);
        let overspent = overspent_voice("a", 0);
        assert!(balanced.tension_cc() < overspent.tension_cc());
    }

    // ── FleetSymphony tests ─────────────────────────────────────────────────

    #[test]
    fn test_fleet_healthy() {
        let fleet = FleetSymphony::new(
            vec![
                balanced_voice("a", 0),
                balanced_voice("b", 1),
                balanced_voice("c", 2),
            ],
            1.5,
            0.01,
        );
        assert!(fleet.is_healthy());
        assert!(fleet.health() > 0.9);
        assert_eq!(fleet.unhealthy_count(), 0);
    }

    #[test]
    fn test_fleet_unhealthy() {
        let fleet = FleetSymphony::new(
            vec![balanced_voice("a", 0), overspent_voice("b", 1)],
            1.0,
            0.01,
        );
        assert!(!fleet.is_healthy());
        assert!(fleet.unhealthy_count() >= 1);
    }

    #[test]
    fn test_chord_quality_major() {
        let fleet = FleetSymphony::new(
            vec![balanced_voice("a", 0), balanced_voice("b", 1)],
            1.0,
            0.01,
        );
        assert_eq!(fleet.chord_quality(), ChordQuality::Major);
    }

    #[test]
    fn test_chord_quality_cluster() {
        let fleet = FleetSymphony::new(
            vec![
                ConservationVoice::new("a", 0, 0.9, 0.8, 0.5), // way over
                ConservationVoice::new("b", 1, 0.1, 0.05, 0.5), // way under
            ],
            1.0,
            0.01,
        );
        // Should not be Major
        assert!(fleet.health() < 0.9);
    }

    #[test]
    fn test_dissoneance_balanced() {
        let fleet = FleetSymphony::new(
            vec![balanced_voice("a", 0), balanced_voice("b", 1)],
            1.0,
            0.01,
        );
        // All balanced = all C4 = unison = 0 dissonance
        assert!(fleet.dissonance() < 0.1);
    }

    #[test]
    fn test_dissoneance_drifting() {
        let fleet = FleetSymphony::new(
            vec![
                ConservationVoice::new("a", 0, 0.3, 0.2, 0.5), // balanced → C4
                ConservationVoice::new("b", 1, 0.5, 0.3, 0.5), // over by 0.3 → sharp
            ],
            1.0,
            0.01,
        );
        assert!(fleet.dissonance() > 0.0);
    }

    #[test]
    fn test_report_format() {
        let fleet =
            FleetSymphony::new(vec![balanced_voice("a", 0)], 0.5, 0.01);
        let r = fleet.report();
        assert!(r.contains("Fleet Health"));
        assert!(r.contains("Major"));
    }

    // ── ChordQuality tests ──────────────────────────────────────────────────

    #[test]
    fn test_chord_display() {
        assert!(ChordQuality::Major.to_string().contains("balanced"));
        assert!(ChordQuality::Cluster.to_string().contains("VIOLATION"));
    }

    // ── Utilization test ────────────────────────────────────────────────────

    #[test]
    fn test_utilization() {
        let v = ConservationVoice::new("a", 0, 0.3, 0.2, 0.5);
        assert!((v.utilization() - 1.0).abs() < 0.01);
    }

    // ── Edge-case: empty fleet ──────────────────────────────────────────────

    #[test]
    fn test_empty_fleet() {
        let fleet = FleetSymphony::new(vec![], 0.0, 0.01);
        assert!(fleet.is_healthy());
        assert_eq!(fleet.dissonance(), 0.0);
    }

    // ── Large fleet stress test ─────────────────────────────────────────────

    #[test]
    fn test_large_fleet_symphony() {
        let voices: Vec<ConservationVoice> = (0..20)
            .map(|i| {
                let gamma = 0.25 + (i as f64 * 0.01);
                let eta = 0.25 - (i as f64 * 0.01);
                ConservationVoice::new(
                    &format!("agent-{}", i),
                    i as u8 % 16,
                    gamma,
                    eta,
                    0.5,
                )
            })
            .collect();
        let fleet = FleetSymphony::new(voices, 10.0, 0.01);
        assert!(fleet.health() > 0.0);
        let report = fleet.report();
        assert!(report.contains("Fleet Health"));
    }
}
