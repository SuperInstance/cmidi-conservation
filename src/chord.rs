//! Chord quality classification and dissonance calculation.
//!
//! This module defines the [`ChordQuality`] enum that classifies fleet health
//! into four musical categories, and provides the interval-based dissonance
//! algorithm used by [`FleetSymphony`](crate::FleetSymphony).

// ═══════════════════════════════════════════════════════════════════════════════
// Imports
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════════════════
// ChordQuality
// ═══════════════════════════════════════════════════════════════════════════════

/// Musical chord quality representing fleet health state.
///
/// The mapping from fleet health score to chord quality mirrors the emotional
/// character of each chord type in Western music theory:
///
/// | Health range | Quality | Feeling |
/// |--------------|---------|---------|
/// | > 0.90 | Major | Stable, resolved |
/// | > 0.70 | Minor | Cautious, melancholy |
/// | > 0.40 | Diminished | Tense, unstable |
/// | ≤ 0.40 | Cluster | Alarming, chaotic |
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::ChordQuality;
///
/// assert_eq!(ChordQuality::Major.to_string(), "Major (balanced)");
/// assert_eq!(ChordQuality::Cluster.to_string(), "Cluster (VIOLATION)");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ChordQuality {
    /// Fleet balanced — stable, consonant harmony.
    Major,
    /// Slight drift — cautious, watchful.
    Minor,
    /// Significant drift — tense, requires attention.
    Diminished,
    /// Violation — alarming, immediate intervention needed.
    Cluster,
}

impl std::fmt::Display for ChordQuality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChordQuality::Major => write!(f, "Major (balanced)"),
            ChordQuality::Minor => write!(f, "Minor (drifting)"),
            ChordQuality::Diminished => write!(f, "Diminished (tense)"),
            ChordQuality::Cluster => write!(f, "Cluster (VIOLATION)"),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Dissonance calculation
// ═══════════════════════════════════════════════════════════════════════════════

/// Compute the average pairwise dissonance of a set of MIDI pitches.
///
/// # Algorithm
///
/// For every unique pair of pitches we:
/// 1. Compute the **pitch-class interval** — the absolute difference modulo 12.
///    This normalises octave displacements (a C4 and C5 are unison = interval 0).
/// 2. Look up the interval in a **dissonance table** derived from
///    psychoacoustic roughness measurements:
///
/// | Interval (semitones) | Name | Dissonance |
/// |----------------------|------|-----------|
/// | 0 | Unison | 0.0 |
/// | 1 / 11 | Minor 2nd / Major 7th | 1.0 |
/// | 2 / 10 | Major 2nd / Minor 7th | 0.6 |
/// | 3 / 9 | Minor 3rd / Major 6th | 0.3 |
/// | 4 / 8 | Major 3rd / Minor 6th | 0.2 |
/// | 5 / 7 | Perfect 4th / 5th | 0.1 |
/// | 6 | Tritone | 0.9 |
///
/// 3. Average over all pairs → `0.0` = perfectly consonant, `1.0` = maximally
///    dissonant.
///
/// # Edge cases
///
/// - Empty slice or single pitch → `0.0` (no intervals to judge).
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::chord::dissonance_of_pitches;
///
/// // Unison — zero dissonance
/// assert!((dissonance_of_pitches(&[60, 60, 60]) - 0.0).abs() < 0.01);
///
/// // Tritone — high dissonance
/// assert!(dissonance_of_pitches(&[60, 66]) > 0.8);
/// ```
pub fn dissonance_of_pitches(pitches: &[u8]) -> f64 {
    if pitches.len() < 2 {
        return 0.0;
    }

    let mut total_diss = 0.0;
    let mut count = 0usize;

    for i in 0..pitches.len() {
        for j in (i + 1)..pitches.len() {
            // ── Pitch-class interval: |a - b| mod 12 ──
            // This collapses octave-equivalent intervals so C4–G4 (7 semitones)
            // and C4–G5 (19 semitones) both map to "perfect fifth" (interval 7).
            let interval = (pitches[i] as i16 - pitches[j] as i16).unsigned_abs() % 12;

            // ── Dissonance lookup ──
            // Values based on Hutchinson & Knopoff (1978) roughness curves,
            // simplified to a single float per interval class.
            let d = match interval {
                0 => 0.0,           // unison — perfect consonance
                1 | 11 => 1.0,      // minor 2nd / major 7th — maximum roughness
                2 | 10 => 0.6,      // major 2nd / minor 7th
                3 | 9 => 0.3,       // minor 3rd / major 6th
                4 | 8 => 0.2,       // major 3rd / minor 6th
                5 | 7 => 0.1,       // perfect 4th / perfect 5th — near-consonant
                6 => 0.9,           // tritone — the "devil's interval"
                _ => 0.5,           // fallback (unreachable for mod-12)
            };

            total_diss += d;
            count += 1;
        }
    }

    // ── Average over all pairs ──
    // This prevents larger fleets from automatically having higher dissonance.
    if count == 0 {
        0.0
    } else {
        total_diss / count as f64
    }
}

/// Classify fleet health (0.0–1.0) into a [`ChordQuality`].
///
/// Thresholds are chosen so that minor perturbations (< 10 % error) stay
/// `Major`, while anything below 40 % health is already catastrophic.
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::chord::{chord_quality_from_health, ChordQuality};
///
/// assert_eq!(chord_quality_from_health(0.95), ChordQuality::Major);
/// assert_eq!(chord_quality_from_health(0.75), ChordQuality::Minor);
/// assert_eq!(chord_quality_from_health(0.50), ChordQuality::Diminished);
/// assert_eq!(chord_quality_from_health(0.20), ChordQuality::Cluster);
/// ```
pub fn chord_quality_from_health(health: f64) -> ChordQuality {
    if health > 0.9 {
        ChordQuality::Major
    } else if health > 0.7 {
        ChordQuality::Minor
    } else if health > 0.4 {
        ChordQuality::Diminished
    } else {
        ChordQuality::Cluster
    }
}
