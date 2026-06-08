//! # cmidi-conservation — Conservation Law → Musical Harmony
//!
//! Maps fleet budget constraints to harmonic tension:
//! - When γ + η = C holds → consonant major chord (peaceful)
//! - When conservation drifts → dissonance increases (uncomfortable)
//! - When violation occurs → tritone cluster (alarming)
//!
//! You can literally HEAR a budget violation.

/// A fleet agent's budget state mapped to musical parameters.
#[derive(Debug, Clone)]
pub struct ConservationVoice {
    pub agent_id: String,
    pub gamma: f64,            // e.g., compute spend
    pub eta: f64,              // e.g., memory usage
    pub budget: f64,           // individual budget
    pub midi_channel: u8,
}

impl ConservationVoice {
    pub fn new(id: &str, channel: u8, gamma: f64, eta: f64, budget: f64) -> Self {
        Self { agent_id: id.into(), gamma, eta, budget, midi_channel: channel }
    }

    /// Conservation error: |γ + η - budget|
    pub fn error(&self) -> f64 { (self.gamma + self.eta - self.budget).abs() }

    /// Utilization ratio: (γ + η) / budget
    pub fn utilization(&self) -> f64 {
        if self.budget.abs() < 1e-12 { return 0.0; }
        (self.gamma + self.eta) / self.budget
    }

    /// Is this agent healthy?
    pub fn is_healthy(&self, tolerance: f64) -> bool { self.error() <= tolerance }

    /// Map utilization to pitch. Budget met = root (C). Over = sharp. Under = flat.
    /// C4 (60) = perfectly balanced. Each 10% deviation = 1 semitone.
    pub fn pitch(&self) -> u8 {
        let deviation = self.utilization() - 1.0; // 0 = balanced
        let semitones = (deviation * 10.0).round() as i8;
        (60i8 + semitones).clamp(0, 127) as u8
    }

    /// Velocity = how much budget the agent is using (louder = more load)
    pub fn velocity(&self) -> u8 {
        ((self.gamma + self.eta).max(0.0).min(1.0) * 127.0) as u8
    }

    /// Tension CC value (102) = conservation error mapped to 0-127
    pub fn tension_cc(&self) -> u8 {
        let normalized = (self.error() / self.budget.max(0.01)).min(1.0);
        (normalized * 127.0) as u8
    }
}

/// Fleet conservation symphony — the whole fleet as a chord.
#[derive(Debug, Clone)]
pub struct FleetSymphony {
    pub voices: Vec<ConservationVoice>,
    pub total_budget: f64,
    pub tolerance: f64,
}

impl FleetSymphony {
    pub fn new(voices: Vec<ConservationVoice>, total_budget: f64, tolerance: f64) -> Self {
        Self { voices, total_budget, tolerance }
    }

    /// Fleet-wide conservation error.
    pub fn fleet_error(&self) -> f64 {
        let total_gamma: f64 = self.voices.iter().map(|v| v.gamma).sum();
        let total_eta: f64 = self.voices.iter().map(|v| v.eta).sum();
        (total_gamma + total_eta - self.total_budget).abs()
    }

    /// Fleet health: 1.0 = perfect, 0.0 = catastrophic.
    pub fn health(&self) -> f64 {
        let err = self.fleet_error() / self.total_budget.max(0.01);
        1.0 - err.min(1.0)
    }

    /// Is the whole fleet healthy?
    pub fn is_healthy(&self) -> bool {
        self.fleet_error() <= self.tolerance &&
            self.voices.iter().all(|v| v.is_healthy(self.tolerance))
    }

    /// Number of unhealthy voices.
    pub fn unhealthy_count(&self) -> usize {
        self.voices.iter().filter(|v| !v.is_healthy(self.tolerance)).count()
    }

    /// Chord quality based on fleet health.
    /// 1.0 → major chord (stable), 0.5 → minor (cautious), 0.0 → cluster (danger)
    pub fn chord_quality(&self) -> ChordQuality {
        let h = self.health();
        if h > 0.9 { ChordQuality::Major }       // Everything balanced
        else if h > 0.7 { ChordQuality::Minor }    // Some drift
        else if h > 0.4 { ChordQuality::Diminished } // Significant drift
        else { ChordQuality::Cluster }              // Violation
    }

    /// All pitches as a chord.
    pub fn chord(&self) -> Vec<u8> {
        self.voices.iter().map(|v| v.pitch()).collect()
    }

    /// Dissonance score (0 = consonant, 1 = maximally dissonant).
    /// Uses interval dissonance: minor second (1 semitone) and tritone (6 semitones) are worst.
    pub fn dissonance(&self) -> f64 {
        let pitches: Vec<u8> = self.chord();
        if pitches.len() < 2 { return 0.0; }
        let mut total_diss = 0.0;
        let mut count = 0;
        for i in 0..pitches.len() {
            for j in (i+1)..pitches.len() {
                let interval = (pitches[i] as i16 - pitches[j] as i16).abs() % 12;
                let d = match interval {
                    0 => 0.0,   // unison
                    1 | 11 => 1.0, // minor second / major seventh
                    2 | 10 => 0.6, // major second / minor seventh
                    3 | 9 => 0.3, // minor third / major sixth
                    4 | 8 => 0.2, // major third / minor sixth
                    5 | 7 => 0.1, // perfect fourth/fifth
                    6 => 0.9,   // tritone
                    _ => 0.5,
                };
                total_diss += d;
                count += 1;
            }
        }
        if count == 0 { 0.0 } else { total_diss / count as f64 }
    }

    /// Human-readable health report.
    pub fn report(&self) -> String {
        let h = self.health();
        let quality = self.chord_quality();
        let diss = self.dissonance();
        let unhealthy = self.unhealthy_count();
        format!(
            "Fleet Health: {:.1}% | Chord: {:?} | Dissonance: {:.2} | Unhealthy: {}/{}",
            h * 100.0, quality, diss, unhealthy, self.voices.len()
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordQuality {
    Major,      // Fleet balanced — stable harmony
    Minor,      // Slight drift — cautious
    Diminished, // Significant drift — tense
    Cluster,    // Violation — alarming
}

impl std::fmt::Display for ChordQuality {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ChordQuality::Major => write!(f, "Major (balanced)"),
            ChordQuality::Minor => write!(f, "Minor (drifting)"),
            ChordQuality::Diminished => write!(f, "Diminished (tense)"),
            ChordQuality::Cluster => write!(f, "Cluster (VIOLATION)"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn balanced_voice(id: &str, ch: u8) -> ConservationVoice {
        ConservationVoice::new(id, ch, 0.3, 0.2, 0.5) // γ+η = 0.5 = budget
    }

    fn overspent_voice(id: &str, ch: u8) -> ConservationVoice {
        ConservationVoice::new(id, ch, 0.6, 0.3, 0.5) // γ+η = 0.9 > 0.5
    }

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
        assert!(v.pitch() > 65, "Overspent should be sharp: {}", v.pitch());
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

    #[test]
    fn test_fleet_healthy() {
        let fleet = FleetSymphony::new(vec![
            balanced_voice("a", 0),
            balanced_voice("b", 1),
            balanced_voice("c", 2),
        ], 1.5, 0.01);
        assert!(fleet.is_healthy());
        assert!(fleet.health() > 0.9);
        assert_eq!(fleet.unhealthy_count(), 0);
    }

    #[test]
    fn test_fleet_unhealthy() {
        let fleet = FleetSymphony::new(vec![
            balanced_voice("a", 0),
            overspent_voice("b", 1),
        ], 1.0, 0.01);
        assert!(!fleet.is_healthy());
        assert!(fleet.unhealthy_count() >= 1);
    }

    #[test]
    fn test_chord_quality_major() {
        let fleet = FleetSymphony::new(vec![
            balanced_voice("a", 0),
            balanced_voice("b", 1),
        ], 1.0, 0.01);
        assert_eq!(fleet.chord_quality(), ChordQuality::Major);
    }

    #[test]
    fn test_chord_quality_cluster() {
        let fleet = FleetSymphony::new(vec![
            ConservationVoice::new("a", 0, 0.9, 0.8, 0.5), // way over
            ConservationVoice::new("b", 1, 0.1, 0.05, 0.5), // way under
        ], 1.0, 0.01);
        // Should not be Major
        assert!(fleet.health() < 0.9);
    }

    #[test]
    fn test_dissoneance_balanced() {
        let fleet = FleetSymphony::new(vec![
            balanced_voice("a", 0),
            balanced_voice("b", 1),
        ], 1.0, 0.01);
        // All balanced = all C4 = unison = 0 dissonance
        assert!(fleet.dissonance() < 0.1);
    }

    #[test]
    fn test_dissoneance_drifting() {
        let fleet = FleetSymphony::new(vec![
            ConservationVoice::new("a", 0, 0.3, 0.2, 0.5), // balanced → C4
            ConservationVoice::new("b", 1, 0.5, 0.3, 0.5), // over by 0.3 → sharp
        ], 1.0, 0.01);
        assert!(fleet.dissonance() > 0.0);
    }

    #[test]
    fn test_report_format() {
        let fleet = FleetSymphony::new(vec![
            balanced_voice("a", 0),
        ], 0.5, 0.01);
        let r = fleet.report();
        assert!(r.contains("Fleet Health"));
        assert!(r.contains("Major"));
    }

    #[test]
    fn test_chord_display() {
        assert!(ChordQuality::Major.to_string().contains("balanced"));
        assert!(ChordQuality::Cluster.to_string().contains("VIOLATION"));
    }

    #[test]
    fn test_utilization() {
        let v = ConservationVoice::new("a", 0, 0.3, 0.2, 0.5);
        assert!((v.utilization() - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_empty_fleet() {
        let fleet = FleetSymphony::new(vec![], 0.0, 0.01);
        assert!(fleet.is_healthy());
        assert_eq!(fleet.dissonance(), 0.0);
    }

    #[test]
    fn test_large_fleet_symphony() {
        let voices: Vec<ConservationVoice> = (0..20).map(|i| {
            let gamma = 0.25 + (i as f64 * 0.01);
            let eta = 0.25 - (i as f64 * 0.01);
            ConservationVoice::new(&format!("agent-{}", i), i as u8 % 16, gamma, eta, 0.5)
        }).collect();
        let fleet = FleetSymphony::new(voices, 10.0, 0.01);
        assert!(fleet.health() > 0.0);
        let report = fleet.report();
        assert!(report.contains("Fleet Health"));
    }
}
