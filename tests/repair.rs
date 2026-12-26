use cmidi_conservation::*;

fn voice(id: &str, gamma: f64, eta: f64, budget: f64) -> ConservationVoice {
    ConservationVoice::new(id, 0, gamma, eta, budget)
}

#[test]
fn over_and_under_spending_do_not_cancel() {
    let fleet = FleetSymphony::new(
        vec![voice("a", 0.7, 0.3, 0.5), voice("b", 0.0, 0.0, 0.5)],
        1.0,
        0.01,
    );
    assert_eq!(fleet.health(), 0.0);
    assert_eq!(fleet.chord_quality(), ChordQuality::Cluster);
    let mut monitor = MonitoringStream::new(0.9);
    monitor.tick(&fleet);
    assert!(monitor.alert().is_some());
}

/// Major is heard only when every budget holds, on random fleets, seed fixed.
#[test]
fn balanced_only_when_healthy() {
    let mut seed = 11u64;
    let mut next = |k: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 33) % k) as f64
    };
    for _ in 0..3000 {
        let n = 1 + next(40) as usize;
        let mut voices = vec![voice("ok", 0.25, 0.25, 0.5); n];
        let extra = next(3) * 0.02;
        voices[0].gamma += extra;
        let total = 0.5 * n as f64 + next(2) * 0.03;
        let fleet = FleetSymphony::new(voices, total, 0.01);
        let spent: f64 = fleet.voices.iter().map(|v| v.gamma + v.eta).sum();
        let holds = extra == 0.0 && (spent - total).abs() <= 0.01;
        assert_eq!(fleet.is_healthy(), holds);
        assert_eq!(fleet.chord_quality() == ChordQuality::Major, holds);
    }
}

#[test]
fn extreme_numbers_sound_as_alarms() {
    assert_eq!(voice("a", 5.0, 5.0, 1.0).pitch(), 127);
    assert_eq!(voice("a", 1e300, 0.0, 1e-300).pitch(), 127);
    let broke = voice("a", 0.1, 0.0, 0.0);
    assert!(broke.utilization() > 1.0);
    assert_eq!(broke.pitch(), 127);
    let nan = voice("a", f64::NAN, 0.0, 1.0);
    assert_eq!(
        (nan.pitch(), nan.velocity(), nan.tension_cc()),
        (127, 127, 127)
    );
    assert_eq!(FleetSymphony::new(vec![nan], 1.0, 0.01).health(), 0.0);
    let tiny = FleetSymphony::new(vec![voice("a", 0.002, 0.0, 0.001)], 0.001, 0.0);
    assert_eq!(tiny.health(), 0.0);
    let mut monitor = MonitoringStream::new(f64::NAN);
    monitor.tick(&tiny);
    assert!(monitor.alert().is_some());
}

#[cfg(feature = "serde")]
#[test]
fn json_report_parses() {
    let id = "a \"quoted\" \\ name\n";
    let fleet = FleetSymphony::new(vec![voice(id, f64::NAN, 0.0, 1.0)], 1.0, 0.01);
    let parsed: serde_json::Value = serde_json::from_str(&Report::new(&fleet).json()).unwrap();
    assert_eq!(parsed["agents"][0]["id"], id);
    assert_eq!(parsed["unhealthy"], "1/1");
    assert!(parsed["agents"][0]["error"].is_null());
}

#[test]
fn markdown_rows_stay_whole() {
    let fleet = FleetSymphony::new(vec![voice("a|b\nc", 0.5, 0.0, 0.5)], 0.5, 0.01);
    let md = Report::new(&fleet).markdown();
    assert!(md.contains("| a\\|b c |"), "{md}");
}
