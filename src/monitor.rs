//! Time-series monitoring of fleet health.
//!
//! [`MonitoringStream`] tracks [`FleetSymphony`] health
//! over time, producing [`HealthSnapshot`]s and emitting [`HealthAlert`]s when
//! health drops below a configurable threshold.

// ═══════════════════════════════════════════════════════════════════════════════
// Imports
// ═══════════════════════════════════════════════════════════════════════════════

use crate::chord::ChordQuality;
use crate::symphony::FleetSymphony;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════════════════════════════════════════
// HealthSnapshot
// ═══════════════════════════════════════════════════════════════════════════════

/// A single point-in-time snapshot of fleet health.
///
/// Produced by [`MonitoringStream::tick`] on every observation. Captures the
/// key metrics so you can reconstruct the fleet's health history without
/// holding onto the full [`FleetSymphony`] objects.
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::{MonitoringStream, FleetSymphony, ConservationVoice};
///
/// let mut monitor = MonitoringStream::new(0.7);
/// let fleet = FleetSymphony::new(vec![
///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
/// ], 0.5, 0.01);
///
/// let snap = monitor.tick(&fleet);
/// assert!(snap.health > 0.9);
/// assert!(snap.unhealthy_agents.is_empty());
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct HealthSnapshot {
    /// Fleet health score (0.0–1.0).
    pub health: f64,
    /// Chord quality at this tick.
    pub chord_quality: ChordQuality,
    /// Dissonance score (0.0–1.0).
    pub dissonance: f64,
    /// IDs of agents that were unhealthy at this tick.
    pub unhealthy_agents: Vec<String>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// HealthAlert
// ═══════════════════════════════════════════════════════════════════════════════

/// Alert triggered when fleet health drops below the monitoring threshold.
///
/// Carries the severity of the violation so downstream consumers can decide
/// how urgently to respond.
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::{MonitoringStream, FleetSymphony, ConservationVoice};
///
/// let mut monitor = MonitoringStream::new(0.9);
///
/// // Healthy fleet — no alert
/// let good = FleetSymphony::new(vec![
///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
/// ], 0.5, 0.01);
/// monitor.tick(&good);
/// assert!(monitor.alert().is_none());
///
/// // Unhealthy fleet — alert fires
/// let bad = FleetSymphony::new(vec![
///     ConservationVoice::new("a", 0, 0.9, 0.8, 0.5),
/// ], 0.5, 0.01);
/// monitor.tick(&bad);
/// assert!(monitor.alert().is_some());
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct HealthAlert {
    /// Current fleet health at the time of the alert.
    pub health: f64,
    /// Configured threshold that was breached.
    pub threshold: f64,
    /// Human-readable severity level.
    pub severity: AlertSeverity,
}

/// Severity level for a [`HealthAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AlertSeverity {
    /// Health dropped below threshold but above 50%.
    Warning,
    /// Health dropped below 50%.
    Critical,
}

impl std::fmt::Display for AlertSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertSeverity::Warning => write!(f, "WARNING"),
            AlertSeverity::Critical => write!(f, "CRITICAL"),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// MonitoringStream
// ═══════════════════════════════════════════════════════════════════════════════

/// Time-series tracker for fleet health with threshold-based alerting.
///
/// On each call to [`tick`](Self::tick) the monitor:
/// 1. Computes a [`HealthSnapshot`] from the current fleet state.
/// 2. Stores the snapshot in an internal history buffer.
/// 3. Compares health against the configured threshold and updates the
///    current alert state.
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::{MonitoringStream, FleetSymphony, ConservationVoice};
///
/// let mut monitor = MonitoringStream::new(0.8);
///
/// for i in 0..5 {
///     let fleet = FleetSymphony::new(vec![
///         ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
///     ], 0.5, 0.01);
///     let snap = monitor.tick(&fleet);
/// }
///
/// assert_eq!(monitor.history().len(), 5);
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MonitoringStream {
    /// Health threshold (0.0–1.0). Alerts fire when health < threshold.
    threshold: f64,
    /// Historical snapshots.
    history: Vec<HealthSnapshot>,
    /// Current alert, if any.
    current_alert: Option<HealthAlert>,
}

impl MonitoringStream {
    /// Create a new monitoring stream with the given health threshold.
    ///
    /// An alert will be emitted whenever the latest `health` reading drops
    /// below this value.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::MonitoringStream;
    ///
    /// let monitor = MonitoringStream::new(0.7);
    /// ```
    pub fn new(threshold: f64) -> Self {
        Self {
            // NaN would never alert, so it counts as the strictest threshold.
            threshold: if threshold.is_nan() {
                1.0
            } else {
                threshold.clamp(0.0, 1.0)
            },
            history: Vec::new(),
            current_alert: None,
        }
    }

    /// Record one tick of fleet health.
    ///
    /// Computes a snapshot from the symphony, appends it to history, and
    /// updates the alert state.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{MonitoringStream, FleetSymphony, ConservationVoice};
    ///
    /// let mut monitor = MonitoringStream::new(0.5);
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    ///
    /// let snap = monitor.tick(&fleet);
    /// assert!((snap.health - 1.0).abs() < 0.01);
    /// ```
    pub fn tick(&mut self, symphony: &FleetSymphony) -> HealthSnapshot {
        let snapshot = HealthSnapshot {
            health: symphony.health(),
            chord_quality: symphony.chord_quality(),
            dissonance: symphony.dissonance(),
            unhealthy_agents: symphony.unhealthy_agents(),
        };

        // ── Update alert state ──
        if snapshot.health < self.threshold {
            let severity = if snapshot.health < 0.5 {
                AlertSeverity::Critical
            } else {
                AlertSeverity::Warning
            };
            self.current_alert = Some(HealthAlert {
                health: snapshot.health,
                threshold: self.threshold,
                severity,
            });
        } else {
            // Health recovered — clear the alert.
            self.current_alert = None;
        }

        self.history.push(snapshot.clone());
        snapshot
    }

    /// Return the full history of snapshots recorded so far.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{MonitoringStream, FleetSymphony, ConservationVoice};
    ///
    /// let mut monitor = MonitoringStream::new(0.5);
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    ///
    /// monitor.tick(&fleet);
    /// monitor.tick(&fleet);
    /// assert_eq!(monitor.history().len(), 2);
    /// ```
    pub fn history(&self) -> &[HealthSnapshot] {
        &self.history
    }

    /// Return the current alert, if health is below threshold.
    ///
    /// Returns `None` when the fleet is healthy.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{MonitoringStream, FleetSymphony, ConservationVoice};
    ///
    /// let mut monitor = MonitoringStream::new(0.5);
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    ///
    /// monitor.tick(&fleet);
    /// assert!(monitor.alert().is_none());
    /// ```
    pub fn alert(&self) -> Option<&HealthAlert> {
        self.current_alert.as_ref()
    }

    /// Return the configured health threshold.
    pub fn threshold(&self) -> f64 {
        self.threshold
    }
}
