# plato-nervous

> The full PLATO signal chain: Sensor → Deadband → Nano → LoRA → Fleet → Cloud

## What This Does

plato-nervous implements PLATO's tiered intelligence pipeline. Sensor readings come in at the bottom and each layer resolves what it can, escalating only the hard problems upward. The design has five layers. Today `RoomNervousSystem::process` runs the rules, the deadband filters and a simulated nano-model; anything else is returned as `Escalated` for you to handle. No LoRA, fleet or cloud model is called.

This is the nervous system: fast local reflexes, slower centralized reasoning.

## The Key Idea

Your spinal cord pulls your hand from a hot stove before your brain knows what happened. PLATO works the same way: Layer 0 (rules and deadband) handles the quiet readings, Layer 1 (nano-model) catches anomalies in milliseconds, Layer 2 (room LoRA) handles room-specific patterns, Layer 3 (fleet coordinator) sees cross-room effects, and Layer 4 (cloud) handles genuinely novel situations.

Each resolution produces a "tile" — a resolved observation that records what was found and who resolved it. As tiles accumulate per room, they become training data for distilling room-specific LoRA adapters.

## Install

```bash
cargo add plato-nervous
```

## Quick Start

```rust
use plato_nervous::*;

// Create a sensor reading
let reading = SensorReading {
    sensor_id: "temp-001".into(),
    room_id: "kitchen".into(),
    value: 22.5,
    unit: "celsius".into(),
    timestamp_ms: 1700000000000,
    normal_min: 15.0,
    normal_max: 30.0,
};

// Layer 0: Deadband filter (most readings stop here)
let mut room = RoomNervousSystem::new("kitchen", "Kitchen")
    .with_deadband(0.5)
    .with_rule(Rule {
        name: "hot".into(),
        condition: RuleCondition::AboveThreshold {
            sensor_id: "temp-001".into(),
            threshold: 28.0,
        },
        tile_content: "Kitchen is hot".into(),
    });

match room.process(reading) {
    SignalResolution::Escalated(tile, why) => println!("{why}: {}", tile.content),
    SignalResolution::Algorithmic(tile) | SignalResolution::NanoModel(tile, _) => {
        println!("{:?}: {}", tile.tile_type, tile.content)
    }
    _ => {}
}
```

## API Reference

### Core Types

| Type | Description |
|---|---|
| `SensorReading { sensor_id, room_id, value, unit, timestamp_ms, normal_min, normal_max }` | Raw sensor data with normal range |
| `Tile { id, room_id, tile_type, content, confidence, resolved_by, ... }` | A resolved observation |
| `TileType` | `Status` / `Alert` / `Prediction` / `Anomaly` / `Coordination` / `Escalation` |
| `ResolutionLayer` | `Algorithmic` → `NanoModel` → `RoomLora` → `FleetCoord` → `CloudEscalation` |
| `TileExample { input, output, quality, layer }` | Training example for distillation |

### Resolution Layers

| Layer | What | When |
|---|---|---|
| 0 Algorithmic | Deadband, thresholds | Value changed > deadband |
| 1 NanoModel | 350M parameter anomaly detection | Pattern looks unusual |
| 2 RoomLora | 350M + LoRA room-specific adapter | Room-specific reasoning needed |
| 3 FleetCoord | 1.2B cross-room coordinator | Multi-room correlation |
| 4 CloudEscalation | Full LLM API call | Novel situation |

### DeadbandFilter

`check` returns a `Status` tile for a quiet reading inside its normal range, and `None` when the reading needs a closer look.

```rust,ignore
let mut filter = DeadbandFilter::new(0.5);
filter.check(&reading(22.5)); // Some: first value, in range
filter.check(&reading(22.6)); // Some: quiet
filter.check(&reading(23.2)); // None: moved more than 0.5
```

A filter used on its own remembers one value, so use one per sensor. `RoomNervousSystem` keeps the memory per sensor for you.

## Fail-safe behaviour

- Rules are judged before the deadband, on every reading.
- A NaN or infinite reading is never called normal. It raises a rule alert or escalates.
- A rule that cannot be judged (NaN value or limit, or a rate rule with no earlier reading) escalates and says so. `Rule::evaluate` returns an `Escalation` tile in that case.
- A rate rule (`RateOfChange`) is judged by `RoomNervousSystem::process`, using the previous reading of that sensor.
- This crate cannot notice a sensor that stops sending. Watch for that yourself.

### Ollama Integration (`ollama` module)

Integration with local Ollama for nano-model and LoRA inference.

## Testing

`cargo test`. The Ollama tests use a local mock; no real model is tested.

## Version history

- 0.2.0: fail-safe alarms; see CHANGELOG.md. Release date: see crates.io.
- 0.1.0: first release.

## License

Apache-2.0
