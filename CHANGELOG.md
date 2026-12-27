# Changelog

## 0.2.0

- The parser accepted `nan`, `inf` and negative cooldowns; it refuses them. A negative cooldown panicked when added.
- `Room::new` returns `Result` instead of panicking.
- `add_alarm` returns `false` for a duplicate id or bad numbers (it did nothing silently, or panicked).
- `set_actuator` refuses NaN and infinity.
- Alarm state in `alarm list` follows the current reading (`active`, `idle`, `unknown`); it stayed `active` for ever after one firing.
- The command builders refuse names that would split a line.
- `help` showed the wrong form of `alarm set`.
