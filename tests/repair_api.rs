use si_plato_core::wire::format_alarm_list;
use si_plato_core::{AlarmOp, Room};

#[test]
fn bad_numbers_are_refused_without_panic() {
    assert!(Room::new("r", 0.0).is_err());
    assert!(Room::new("r", f64::INFINITY).is_err());
    let mut room = Room::new("r", 1.0).unwrap();
    assert!(!room.add_alarm("a", "s", AlarmOp::Gt, 1.0, -1.0));
    assert!(!room.add_alarm("a", "s", AlarmOp::Gt, f64::NAN, 1.0));
    assert!(room.add_alarm("a", "s", AlarmOp::Gt, 1.0, 1.0));
    assert!(!room.add_alarm("a", "s", AlarmOp::Gt, 2.0, 1.0));
    room.add_actuator("p", 0.0);
    assert!(!room.set_actuator("p", f64::NAN));
}

#[test]
fn alarm_state_follows_the_reading() {
    let mut room = Room::new("r", 1.0).unwrap();
    room.add_alarm("a", "s", AlarmOp::Gt, 1.0, 0.0);
    let state = |r: &Room| format_alarm_list(r).to_json_line();
    assert!(state(&room).contains("\"unknown\""));
    room.add_sensor("s", 2.0);
    room.tick_and_check();
    assert!(state(&room).contains("\"active\""));
    room.set_sensor("s", 0.0);
    assert!(state(&room).contains("\"idle\""));
}
