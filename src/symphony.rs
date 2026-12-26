//! Whole-fleet chord analysis.
//!
//! [`FleetSymphony`] collects all [`ConservationVoice`]s
//! into a single chord and computes fleet-wide health, dissonance, and chord quality.

// ═══════════════════════════════════════════════════════════════════════════════
// Imports
// ═══════════════════════════════════════════════════════════════════════════════

use crate::chord::{chord_quality_from_health, dissonance_of_pitches, ChordQuality};
use crate::voice::{relative, ConservationVoice};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════════════════
// FleetSymphony
// ═══════════════════════════════════════════════════════════════════════════════

/// Fleet conservation symphony — the whole fleet as a chord.
///
/// Collects individual [`ConservationVoice`]s and analyses the fleet as a
/// musical entity:
///
/// - **Fleet health** — aggregate conservation error across all agents.
/// - **Chord quality** — health mapped to Major / Minor / Diminished / Cluster.
/// - **Dissonance** — pairwise interval roughness of all agent pitches.
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::{ConservationVoice, FleetSymphony, ChordQuality};
///
/// let symphony = FleetSymphony::new(vec![
///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
///     ConservationVoice::new("b", 1, 0.25, 0.25, 0.5),
/// ], 1.0, 0.01);
///
/// assert!(symphony.is_healthy());
/// assert_eq!(symphony.chord_quality(), ChordQuality::Major);
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FleetSymphony {
    /// Individual agent voices in the fleet.
    pub voices: Vec<ConservationVoice>,
    /// Total fleet budget (sum of all individual budgets).
    pub total_budget: f64,
    /// Tolerance for declaring an agent (or the fleet) unhealthy.
    pub tolerance: f64,
}

impl FleetSymphony {
    /// Create a new fleet symphony.
    ///
    /// # Arguments
    ///
    /// * `voices` — Agent voices that make up the fleet.
    /// * `total_budget` — Aggregate budget the fleet must respect.
    /// * `tolerance` — Maximum acceptable conservation error.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{ConservationVoice, FleetSymphony};
    ///
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("w-0", 0, 0.4, 0.1, 0.5),
    ///     ConservationVoice::new("w-1", 1, 0.2, 0.3, 0.5),
    /// ], 1.0, 0.05);
    /// ```
    pub fn new(voices: Vec<ConservationVoice>, total_budget: f64, tolerance: f64) -> Self {
        Self {
            voices,
            total_budget,
            tolerance,
        }
    }

    // ═════════════════════════════════════════════════════════════════════════
    // Health metrics
    // ═════════════════════════════════════════════════════════════════════════

    /// Fleet-wide conservation error.
    ///
    /// Computes `|Σγ + Ση − total_budget|` — how far the fleet as a whole
    /// deviates from its aggregate budget.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{ConservationVoice, FleetSymphony};
    ///
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    /// assert!(fleet.fleet_error() < 0.01);
    /// ```
    pub fn fleet_error(&self) -> f64 {
        let total_gamma: f64 = self.voices.iter().map(|v| v.gamma).sum();
        let total_eta: f64 = self.voices.iter().map(|v| v.eta).sum();
        (total_gamma + total_eta - self.total_budget).abs()
    }

    /// Fleet health: **1.0** = perfect, **0.0** = catastrophic.
    ///
    /// Computed as `1.0 − (fleet_error / total_budget)`, clamped to [0, 1].
    pub fn health(&self) -> f64 {
        // Each agent's own error counts, so that one agent over its budget and
        // another under it do not cancel. `f64::max` would drop a NaN.
        let own: f64 = self.voices.iter().map(|v| v.error()).sum();
        let fleet = self.fleet_error();
        let error = if own.is_nan() || fleet.is_nan() {
            f64::NAN
        } else {
            own.max(fleet)
        };
        1.0 - relative(error, self.total_budget)
    }

    /// Is the whole fleet healthy?
    ///
    /// True when the fleet-level error is within tolerance **and** every
    /// individual voice is within tolerance.
    pub fn is_healthy(&self) -> bool {
        self.fleet_error() <= self.tolerance
            && self.voices.iter().all(|v| v.is_healthy(self.tolerance))
    }

    /// Number of unhealthy voices.
    pub fn unhealthy_count(&self) -> usize {
        self.voices
            .iter()
            .filter(|v| !v.is_healthy(self.tolerance))
            .count()
    }

    /// List of agent IDs that are currently unhealthy.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{ConservationVoice, FleetSymphony};
    ///
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("good",  0, 0.3, 0.2, 0.5),
    ///     ConservationVoice::new("bad",   1, 0.6, 0.3, 0.5),
    /// ], 1.0, 0.01);
    ///
    /// let unhealthy = fleet.unhealthy_agents();
    /// assert!(unhealthy.contains(&"bad".to_string()));
    /// ```
    pub fn unhealthy_agents(&self) -> Vec<String> {
        self.voices
            .iter()
            .filter(|v| !v.is_healthy(self.tolerance))
            .map(|v| v.agent_id.clone())
            .collect()
    }

    // ═════════════════════════════════════════════════════════════════════════
    // Musical analysis
    // ═════════════════════════════════════════════════════════════════════════

    /// Chord quality based on fleet health.
    ///
    /// Delegates to [`chord_quality_from_health`].
    pub fn chord_quality(&self) -> ChordQuality {
        match chord_quality_from_health(self.health()) {
            // "Balanced" is said only when every budget holds.
            ChordQuality::Major if !self.is_healthy() => ChordQuality::Minor,
            quality => quality,
        }
    }

    /// All pitches as a chord (one MIDI note per agent).
    pub fn chord(&self) -> Vec<u8> {
        self.voices.iter().map(|v| v.pitch()).collect()
    }

    /// Dissonance score: **0** = consonant, **1** = maximally dissonant.
    ///
    /// Delegates to [`dissonance_of_pitches`] — see that function for the
    /// interval-based algorithm.
    pub fn dissonance(&self) -> f64 {
        dissonance_of_pitches(&self.chord())
    }

    // ═════════════════════════════════════════════════════════════════════════
    // Export
    // ═════════════════════════════════════════════════════════════════════════

    /// Human-readable one-line health report.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{ConservationVoice, FleetSymphony};
    ///
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    ///
    /// println!("{}", fleet.report());
    /// // → Fleet Health: 100.0% | Chord: Major (balanced) | Dissonance: 0.00 | Unhealthy: 0/1
    /// ```
    pub fn report(&self) -> String {
        let h = self.health();
        let quality = self.chord_quality();
        let diss = self.dissonance();
        let unhealthy = self.unhealthy_count();
        format!(
            "Fleet Health: {:.1}% | Chord: {} | Dissonance: {:.2} | Unhealthy: {}/{}",
            h * 100.0,
            quality,
            diss,
            unhealthy,
            self.voices.len()
        )
    }

    /// Export the fleet health state as raw MIDI-compatible bytes.
    ///
    /// The format is a compact binary representation suitable for embedding
    /// in a MIDI SysEx message or writing to a `.mid` file:
    ///
    /// ```text
    /// Byte 0:       fleet health (0–127)
    /// Byte 1:       chord quality (0=Major, 1=Minor, 2=Diminished, 3=Cluster)
    /// Byte 2:       dissonance × 127 (clamped to 0–127)
    /// Byte 3–4:     unhealthy count as u16 BE
    /// Byte 5–6:     total voices as u16 BE
    /// Byte 7..:     per-voice: [pitch, velocity, tension_cc] (3 bytes each)
    /// ```
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{ConservationVoice, FleetSymphony};
    ///
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    ///
    /// let bytes = fleet.to_midi_health_bytes();
    /// assert!(!bytes.is_empty());
    /// assert_eq!(bytes[0], 127); // perfect health
    /// ```
    pub fn to_midi_health_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(7 + 3 * self.voices.len());

        // ── Header (7 bytes) ──
        out.push((self.health() * 127.0).round().clamp(0.0, 127.0) as u8);
        out.push(self.chord_quality() as u8);
        out.push((self.dissonance() * 127.0).round().clamp(0.0, 127.0) as u8);
        // The counts have two bytes; only that many voices are written.
        let shown = self.voices.len().min(usize::from(u16::MAX));
        let uc = self.unhealthy_count().min(shown) as u16;
        out.push((uc >> 8) as u8);
        out.push((uc & 0xFF) as u8);
        let vc = shown as u16;
        out.push((vc >> 8) as u8);
        out.push((vc & 0xFF) as u8);

        // ── Per-voice data (3 bytes each) ──
        for v in &self.voices[..shown] {
            out.push(v.pitch());
            out.push(v.velocity());
            out.push(v.tension_cc());
        }

        out
    }
}
