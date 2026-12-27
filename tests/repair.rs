use si_plato_core::wire::*;
use si_plato_core::AlarmOp;

#[test]
fn non_finite_and_negative_numbers_are_refused() {
    assert!(parse_command("actuator pump nan").is_err());
    assert!(parse_command("actuator pump inf").is_err());
    assert!(parse_command("alarm set a s > nan 1").is_err());
    assert!(parse_command("alarm set a s > 1 -1").is_err());
    assert!(parse_command("alarm set a s > 1 1").is_ok());
}

#[test]
fn builders_do_not_split_a_line() {
    assert!(!cmd_actuator("a 1\nquit", 1.0).contains('\n'));
    assert!(!cmd_alarm_set("a\nquit", "s", AlarmOp::Gt, 1.0, 1.0).contains('\n'));
}

#[test]
fn help_shows_the_form_the_parser_takes() {
    assert!(format_help()
        .to_json_line()
        .contains("alarm set <id> <sensor> <op> <threshold> <cooldown>"));
}

#[test]
fn infinity_equals_infinity() {
    assert!(AlarmOp::Eq.evaluate(f64::INFINITY, f64::INFINITY));
    assert!(!AlarmOp::Ne.evaluate(f64::INFINITY, f64::INFINITY));
}
