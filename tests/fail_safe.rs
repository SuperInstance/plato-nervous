//! Alarms must not report "normal" when they should not.
use plato_nervous::*;

fn r(sensor: &str, value: f64, t: u64) -> SensorReading {
    SensorReading {
        sensor_id: sensor.into(),
        room_id: "room".into(),
        value,
        unit: "C".into(),
        timestamp_ms: t,
        normal_min: 0.0,
        normal_max: 100.0,
    }
}

fn above(threshold: f64) -> Rule {
    Rule {
        name: "hot".into(),
        condition: RuleCondition::AboveThreshold {
            sensor_id: "temp".into(),
            threshold,
        },
        tile_content: "HOT".into(),
    }
}

fn nano() -> ModelConfig {
    ModelConfig {
        model_type: ModelType::LiquidNano350M,
        model_path: None,
        endpoint: None,
        max_tokens: 32,
        temperature: 0.0,
        confidence_threshold: 0.7,
    }
}

fn alert(res: SignalResolution) -> bool {
    matches!(res, SignalResolution::Algorithmic(t) if t.tile_type == TileType::Alert)
}

fn escalated(res: SignalResolution) -> bool {
    matches!(res, SignalResolution::Escalated(..))
}

#[test]
fn deadband_does_not_hide_a_rule() {
    let mut ns = RoomNervousSystem::new("room", "Room")
        .with_deadband(5.0)
        .with_rule(above(80.0));
    ns.process(r("temp", 79.0, 1000));
    assert!(alert(ns.process(r("temp", 82.0, 2000))));
}

#[test]
fn non_finite_is_never_normal() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(NanoModel::new(nano(), String::new())
            .infer(&r("temp", v, 0))
            .is_none());
        let mut reading = r("temp", v, 0);
        reading.normal_max = f64::INFINITY;
        assert!(DeadbandFilter::new(5.0).check(&reading).is_none());
    }
    let mut bad_range = r("temp", 50.0, 0);
    bad_range.normal_max = f64::NAN;
    assert!(NanoModel::new(nano(), String::new())
        .infer(&bad_range)
        .is_none());
}

#[test]
fn a_rule_that_cannot_be_judged_escalates() {
    let mut ns = RoomNervousSystem::new("room", "Room")
        .with_deadband(5.0)
        .with_rule(above(f64::NAN));
    assert!(escalated(ns.process(r("temp", 50.0, 0))));
}

#[test]
fn rate_of_change_is_judged() {
    let rule = Rule {
        name: "fast".into(),
        condition: RuleCondition::RateOfChange {
            sensor_id: "temp".into(),
            max_delta_per_sec: 1.0,
        },
        tile_content: "FAST".into(),
    };
    let mut ns = RoomNervousSystem::new("room", "Room")
        .with_deadband(100.0)
        .with_rule(rule);
    // No earlier reading: it cannot be judged.
    assert!(escalated(ns.process(r("temp", 10.0, 1000))));
    assert!(!alert(ns.process(r("temp", 10.5, 2000))));
    assert!(alert(ns.process(r("temp", 20.0, 3000))));
    // Time did not advance.
    assert!(escalated(ns.process(r("temp", 20.0, 3000))));
}

#[test]
fn sensors_do_not_share_drift() {
    let mut ns = RoomNervousSystem::new("room", "Room").with_deadband(5.0);
    ns.process(r("a", 10.0, 0));
    ns.process(r("b", 90.0, 0));
    assert!(matches!(
        ns.process(r("a", 11.0, 1)),
        SignalResolution::Algorithmic(_)
    ));
}

fn state(v: f32) -> RoomStateVector {
    let mut s = [0.0f32; 16];
    s[0] = v;
    s[1] = 1.0 - v;
    RoomStateVector {
        room_id: "room".into(),
        state: s,
        confidence: 1.0,
        timestamp_ms: 0,
    }
}

#[test]
fn predictor_converges_on_two_alternating_states() {
    let mut j = JepaNano::new(JepaNanoConfig::default());
    let mut last = 0.0;
    for i in 0..3000 {
        last = j.update(&state(if i % 2 == 0 { 0.9 } else { 0.1 }));
    }
    assert!(last < 0.05, "rmse {last}");
}

#[test]
fn nan_state_is_surprising_and_does_not_poison_the_model() {
    let mut j = JepaNano::new(JepaNanoConfig::default());
    for _ in 0..50 {
        j.update(&state(0.8));
    }
    let e = j.update(&state(f32::NAN));
    assert!(j.is_surprised(e));
    assert!(state(f32::NAN).is_anomalous());
    assert!(j.avg_prediction_error.is_finite());
    assert!(j.transition_weights.iter().flatten().all(|w| w.is_finite()));
}
