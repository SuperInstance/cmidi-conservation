//! Report generation for fleet health state.
//!
//! [`Report`] wraps a [`FleetSymphony`] snapshot and
//! renders it in multiple formats: plain text, JSON, and markdown.

// ═══════════════════════════════════════════════════════════════════════════════
// Imports
// ═══════════════════════════════════════════════════════════════════════════════

use crate::symphony::FleetSymphony;

// ═══════════════════════════════════════════════════════════════════════════════
// Report
// ═══════════════════════════════════════════════════════════════════════════════

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// JSON has no NaN or infinity; they are written as `null`.
fn json_number(value: f64, places: usize) -> String {
    if value.is_finite() {
        format!("{value:.places$}")
    } else {
        "null".to_string()
    }
}

/// Multi-format health report for a fleet symphony.
///
/// Constructed from a [`FleetSymphony`] reference and rendered into text,
/// JSON, or markdown.
///
/// # Example
///
/// ```rust
/// use cmidi_conservation::{ConservationVoice, FleetSymphony, Report};
///
/// let fleet = FleetSymphony::new(vec![
///     ConservationVoice::new("worker-0", 0, 0.3, 0.2, 0.5),
///     ConservationVoice::new("worker-1", 1, 0.4, 0.1, 0.5),
/// ], 1.0, 0.01);
///
/// let report = Report::new(&fleet);
///
/// println!("{}", report.text());
/// println!("{}", report.json());
/// println!("{}", report.markdown());
/// ```
pub struct Report<'a> {
    symphony: &'a FleetSymphony,
}

impl<'a> Report<'a> {
    /// Create a new report for the given fleet symphony.
    ///
    /// The report borrows the symphony — it does not clone.
    pub fn new(symphony: &'a FleetSymphony) -> Self {
        Self { symphony }
    }

    /// One-line plain text report (same format as `FleetSymphony::report`).
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{ConservationVoice, FleetSymphony, Report};
    ///
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    ///
    /// let text = Report::new(&fleet).text();
    /// assert!(text.contains("Fleet Health"));
    /// ```
    pub fn text(&self) -> String {
        self.symphony.report()
    }

    /// JSON health report.
    ///
    /// Returns a JSON object with fleet-level metrics and per-agent details.
    /// Does **not** require the `serde` feature — this is hand-crafted JSON
    /// for zero-dependency output.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{ConservationVoice, FleetSymphony, Report};
    ///
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    ///
    /// let json = Report::new(&fleet).json();
    /// assert!(json.contains("\"health\""));
    /// assert!(json.contains("\"chord_quality\""));
    /// ```
    pub fn json(&self) -> String {
        let s = self.symphony;
        let health = s.health();
        let quality = s.chord_quality();
        let diss = s.dissonance();
        let unhealthy_count = s.unhealthy_count();
        let total = s.voices.len();

        // ── Build per-agent JSON array ──
        let agents_json: Vec<String> = s
            .voices
            .iter()
            .map(|v| {
                format!(
                    "    {{\"id\": {}, \"healthy\": {}, \"pitch\": {}, \
                     \"velocity\": {}, \"tension\": {}, \"error\": {}}}",
                    json_string(&v.agent_id),
                    v.is_healthy(s.tolerance),
                    v.pitch(),
                    v.velocity(),
                    v.tension_cc(),
                    json_number(v.error(), 6)
                )
            })
            .collect();

        format!(
            "{{\n  \
             \"health\": {},\n  \
             \"chord_quality\": \"{}\",\n  \
             \"dissonance\": {},\n  \
             \"healthy\": {},\n  \
             \"unhealthy\": \"{}/{}\",\n  \
             \"agents\": [\n{}\n  ]\n\
             }}",
            json_number(health, 4),
            quality,
            json_number(diss, 4),
            s.is_healthy(),
            unhealthy_count,
            total,
            agents_json.join(",\n"),
        )
    }

    /// Markdown health report.
    ///
    /// Produces a human-readable markdown document with tables for fleet
    /// summary and per-agent details.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cmidi_conservation::{ConservationVoice, FleetSymphony, Report};
    ///
    /// let fleet = FleetSymphony::new(vec![
    ///     ConservationVoice::new("a", 0, 0.3, 0.2, 0.5),
    /// ], 0.5, 0.01);
    ///
    /// let md = Report::new(&fleet).markdown();
    /// assert!(md.contains("# Fleet Health Report"));
    /// ```
    pub fn markdown(&self) -> String {
        let s = self.symphony;
        let health = s.health();
        let quality = s.chord_quality();
        let diss = s.dissonance();
        let unhealthy_count = s.unhealthy_count();
        let total = s.voices.len();

        let mut md = String::new();

        md.push_str("# Fleet Health Report\n\n");

        // ── Summary table ──
        md.push_str("| Metric | Value |\n");
        md.push_str("|--------|-------|\n");
        md.push_str(&format!("| Health | {:.1}% |\n", health * 100.0));
        md.push_str(&format!("| Chord Quality | {} |\n", quality));
        md.push_str(&format!("| Dissonance | {:.4} |\n", diss));
        md.push_str(&format!(
            "| Unhealthy Agents | {}/{} |\n",
            unhealthy_count, total
        ));
        md.push('\n');

        // ── Per-agent table ──
        if !s.voices.is_empty() {
            md.push_str("## Agents\n\n");
            md.push_str(
                "| Agent | γ | η | Budget | Error | Pitch | Velocity | Tension | Healthy |\n",
            );
            md.push_str(
                "|-------|---|---|--------|-------|-------|----------|---------|---------|\n",
            );
            for v in &s.voices {
                md.push_str(&format!(
                    "| {} | {:.3} | {:.3} | {:.3} | {:.4} | {} | {} | {} | {} |\n",
                    v.agent_id.replace('|', "\\|").replace(['\r', '\n'], " "),
                    v.gamma,
                    v.eta,
                    v.budget,
                    v.error(),
                    v.pitch(),
                    v.velocity(),
                    v.tension_cc(),
                    if v.is_healthy(s.tolerance) {
                        "✅"
                    } else {
                        "❌"
                    },
                ));
            }
        }

        md
    }
}
