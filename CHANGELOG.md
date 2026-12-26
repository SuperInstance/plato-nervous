# Changelog

## 0.2.0

Release date: see crates.io.

### Fixed
- The licence is MIT everywhere.
- The deadband filter no longer hides a reading that breaks a rule. Rules are judged first.
- NaN and infinite readings are no longer reported as normal. A NaN normal range is not "in range".
- Deadband memory is kept per sensor inside `RoomNervousSystem`.
- `RateOfChange` rules are now judged. Rules that cannot be judged escalate and say so.
- The real nano model escalates NaN readings, unknown answers, and a STATUS answer for an out-of-range reading.
- `JepaNano` learns from the previous state instead of the target, and no longer diverges. A NaN state is surprising and changes no weights.
- Odd model replies are parse errors instead of panics.
- The default nano prompt now includes the examples.

### Changed
- `RoomNervousSystem` and `JepaNano` have new private fields, so they can no longer be built with a struct literal. Use `new`.
- `Rule::evaluate` returns an `Escalation` tile when it cannot judge.
- `RoomNervousSystem::process` no longer updates `deadband_filters[..].last_value`.
