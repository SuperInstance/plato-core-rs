# plato-core

This crate is now called [si-plato-core](https://crates.io/crates/si-plato-core). Version 0.2 here is
that crate under its old name, so existing code keeps working. New code should use the new name.

```rust
use plato_core::{AlarmOp, Room};

let mut room = Room::new("engine_room", 0.2).unwrap(); // one tick every 5 seconds
room.add_sensor("coolant_temp_c", 96.0);
assert!(room.add_alarm("overheat", "coolant_temp_c", AlarmOp::Gt, 95.0, 30.0));

let (_snapshot, fired) = room.tick_and_check();
assert_eq!(fired.len(), 1);
```

## Moving from 0.1

- `Room::new` returns a `Result`. Add `?` or `.unwrap()`.
- `add_alarm` returns `false` when it refuses an alarm.
- NaN, infinity and negative cooldowns are refused.

Version 0.1 could panic on a negative cooldown, and an alarm that had fired once stayed active for
ever in `alarm list`.

MIT licence.
