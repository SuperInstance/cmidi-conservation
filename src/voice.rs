//! Per-agent budget → musical parameter mapping.
//!
//! [`ConservationVoice`] represents a single fleet agent whose conservation-law
//! state (γ, η, budget) is mapped to MIDI parameters:
//!
//! - **Pitch** — deviation from root (C4) encodes utilization error.
//! - **Velocity** — total load (γ + η) controls loudness.
//! - **Tension CC** — conservation error drives a continuous controller.

// ═══════════════════════════════════════════════════════════════════════════════
// Imports
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════════════════
// ConservationVoice
// ═══════════════════════════════════════════════════════════════════════════════

/// `error` as a share of `budget`, at most 1. No error is 0; an error against an
/// empty or impossible budget, or a number that cannot be compared, is 1.
pub(crate) fn relative(error: f64, budget: f64) -> f64 {
    if error == 0.0 {
        return 0.0;
    }
    let share = error / budget.abs();
    if share.is_nan() {
        1.0
    } else {
        share.min(1.0)
    }
}

/// A fleet agent's budget state mapped to musical parameters.
///
/// Each voice corresponds to one agent in the fleet. The agent has two
/// conservation quantities — **γ** (gamma, e.g. compute spend) and **η**
/// (eta, e.g. memory usage) — plus an individual **budget** that should
/// equal γ + η when conservation holds.
///
/// # Mapping to MIDI
///
/// | Conservation metric | Musical parameter | MIDI encoding |
/// |---------------------|-------------------|---------------|
/// | Utilization ratio | Pitch | MIDI note number (C4 = 60 = balanced) |
/// | Total load (γ + η) | Velocity | 0–127 (louder = more load) |
/// | Conservation error | Tension CC#102 | 0–127 (higher = more tension) |
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::ConservationVoice;
///
/// // Balanced agent: γ + η exactly equals budget
/// let voice = ConservationVoice::new("worker-0", 0, 0.3, 0.2, 0.5);
///
/// assert!(voice.is_healthy(0.01));  // within tolerance
/// assert_eq!(voice.pitch(), 60);    // C4 — root, balanced
/// assert!((voice.utilization() - 1.0).abs() < 0.01);
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ConservationVoice {
    /// Agent identifier (e.g. "worker-3", "gpu-scheduler").
    pub agent_id: String,

    /// **γ** (gamma) — first conservation quantity (e.g. compute spend).
    pub gamma: f64,

    /// **η** (eta) — second conservation quantity (e.g. memory usage).
    pub eta: f64,

    /// Individual budget that should equal `gamma + eta` when conservation holds.
    pub budget: f64,

    /// MIDI channel (0–15) this voice transmits on.
    pub midi_channel: u8,
}

impl ConservationVoice {
    /// Create a new voice with the given conservation state.
    ///
    /// # Arguments
    ///
    /// * `id` — Human-readable agent identifier.
    /// * `channel` — MIDI channel (0–15).
    /// * `gamma` — First conservation quantity (γ).
    /// * `eta` — Second conservation quantity (η).
    /// * `budget` — Expected total (γ + η) when conservation holds.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::ConservationVoice;
    ///
    /// let v = ConservationVoice::new("agent-0", 0, 0.4, 0.1, 0.5);
    /// assert!(v.is_healthy(0.01));
    /// ```
    pub fn new(id: &str, channel: u8, gamma: f64, eta: f64, budget: f64) -> Self {
        Self {
            agent_id: id.into(),
            gamma,
            eta,
            budget,
            midi_channel: channel,
        }
    }

    // ═════════════════════════════════════════════════════════════════════════
    // Conservation metrics
    // ═════════════════════════════════════════════════════════════════════════

    /// Conservation error: **|γ + η − budget|**.
    ///
    /// This is the absolute deviation from the conservation law.
    /// Zero means the agent is perfectly respecting its budget.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::ConservationVoice;
    ///
    /// let v = ConservationVoice::new("a", 0, 0.3, 0.2, 0.5);
    /// assert!((v.error() - 0.0).abs() < 1e-10);
    /// ```
    pub fn error(&self) -> f64 {
        (self.gamma + self.eta - self.budget).abs()
    }

    /// Utilization ratio: **(γ + η) / budget**.
    ///
    /// - `1.0` = perfectly balanced.
    /// - `> 1.0` = overspending.
    /// - `< 1.0` = underspending.
    ///
    /// Returns `0.0` when budget is near zero to avoid division by zero.
    pub fn utilization(&self) -> f64 {
        let spent = self.gamma + self.eta;
        if self.budget.abs() < 1e-12 {
            // Nothing to spend: on budget only if nothing is spent.
            return if spent.abs() < 1e-12 {
                1.0
            } else if spent > 0.0 {
                f64::INFINITY
            } else {
                f64::NAN
            };
        }
        spent / self.budget
    }

    /// Check whether this agent is healthy within `tolerance`.
    ///
    /// An agent is healthy when `|γ + η − budget| ≤ tolerance`.
    pub fn is_healthy(&self, tolerance: f64) -> bool {
        self.error() <= tolerance
    }

    // ═════════════════════════════════════════════════════════════════════════
    // Musical mappings
    // ═════════════════════════════════════════════════════════════════════════

    /// Map utilization to a MIDI pitch (note number).
    ///
    /// # Algorithm
    ///
    /// 1. Compute deviation = `utilization − 1.0`.
    /// 2. Each **10% deviation** maps to **1 semitone**.
    /// 3. Root pitch is **C4 (MIDI 60)** — the "balanced" note.
    /// 4. Result is clamped to valid MIDI range (0–127).
    ///
    /// | Utilization | Deviation | Semitones | Note |
    /// |-------------|-----------|-----------|------|
    /// | 0.80 | −20% | −2 | B♭3 |
    /// | 1.00 | 0% | 0 | **C4** |
    /// | 1.20 | +20% | +2 | D4 |
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::ConservationVoice;
    ///
    /// let balanced = ConservationVoice::new("a", 0, 0.3, 0.2, 0.5);
    /// assert_eq!(balanced.pitch(), 60); // C4
    ///
    /// let overspent = ConservationVoice::new("a", 0, 0.5, 0.4, 0.5);
    /// assert!(overspent.pitch() > 60);  // sharp
    /// ```
    pub fn pitch(&self) -> u8 {
        let deviation = self.utilization() - 1.0;
        // NaN, from impossible input, sounds as the highest note.
        if deviation.is_nan() {
            return 127;
        }
        (60.0 + (deviation * 10.0).round()).clamp(0.0, 127.0) as u8
    }

    /// Map total load to MIDI velocity (loudness).
    ///
    /// Higher load → louder note. The raw sum (γ + η) is clamped to [0, 1]
    /// then scaled to [0, 127].
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::ConservationVoice;
    ///
    /// let heavy = ConservationVoice::new("a", 0, 0.8, 0.2, 1.0);
    /// let light = ConservationVoice::new("b", 1, 0.1, 0.1, 1.0);
    /// assert!(heavy.velocity() > light.velocity());
    /// ```
    pub fn velocity(&self) -> u8 {
        let spent = self.gamma + self.eta;
        if spent.is_nan() {
            return 127;
        }
        (spent.clamp(0.0, 1.0) * 127.0) as u8
    }

    /// Map conservation error to a MIDI tension CC value (controller #102).
    ///
    /// The error is normalised by the agent's budget (so a 0.1 error on a 1.0
    /// budget is smaller than on a 0.1 budget) then scaled to [0, 127].
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::ConservationVoice;
    ///
    /// let balanced = ConservationVoice::new("a", 0, 0.3, 0.2, 0.5);
    /// let overspent = ConservationVoice::new("a", 0, 0.6, 0.3, 0.5);
    /// assert!(balanced.tension_cc() < overspent.tension_cc());
    /// ```
    pub fn tension_cc(&self) -> u8 {
        (relative(self.error(), self.budget) * 127.0) as u8
    }
}
