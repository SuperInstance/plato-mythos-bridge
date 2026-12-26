# plato-mythos-bridge

> Six cultural math traditions, as small tools for monitoring, health and routing

## What This Does

plato-mythos-bridge borrows names from mathematical traditions around the world for six small, separate tools: graph pathfinding, exponential decay memory, consensus by averaging, digit encoding, symmetry detection and a health score. It is a library on its own; it does not connect to PLATO or to anything else.

This isn't decorative. The cultural framing makes code intent legible at a glance. A room that remembers history with exponential decay could be called `ExponentialDecayEventStore`. Calling it `GriotMemory` — after West African storytellers who preserve oral history across generations — tells you memory decays but traditions persist.

## The Key Idea

Every module maps a cultural metaphor to a concrete algorithm:

| Tradition | Culture | PLATO Problem | Algorithm |
|---|---|---|---|
| **Kintsugi** | Japanese | Fault tolerance | Mean health of a set of reports |
| **Quipu** | Incan | Tile encoding | Knot-encoding with hierarchical checksum |
| **Songline** | Aboriginal Australian | Pathfinding | Graph routing that prefers well-traveled edges |
| **Griot** | West African | Event memory | Exponential-decay recall with tradition scoring |
| **Palaver** | African | Config consensus | Multi-round convergence toward mean |
| **Islamic Geometry** | Islamic | Pattern detection | Finds repeating patterns in a series |

The cultural framing isn't decoration — it's compression. `GriotMemory` communicates "exponential decay + tradition persistence" faster than `ExponentialDecayEventStoreWithRecurringEventScoring`.

## Install

```bash
cargo add plato-mythos-bridge
```

## Quick Start

```rust
use plato_mythos_bridge::*;

use plato_mythos_bridge::kintsugi_health::HealthReport;

// Kintsugi: faults are golden repairs, not failures
let mut kintsugi = KintsugiHealth::new();
let seam = kintsugi.health_as_repair(&HealthReport {
    component: "room-A".into(),
    status: kintsugi_health::HealthStatus::Faulted,
    message: "Disk failure".into(),
    metric_value: None,
});
println!("Beauty: {:.2}", seam.beauty());

// Griot: rooms remember events, traditions score health
let mut griot = GriotMemory::new(0.1);
griot.record("room-A", "health_check".into());
griot.record("room-A", "health_check".into());
if let Some(health) = griot.system_health() {
    println!("Health: {health:.2}");
}
```

## API Reference

### Kintsugi Health — Errors as Golden Seams

| Type | Description |
|---|---|
| `GoldenSeam { severity, position, repair_quality, ... }` | A repaired fault. `beauty()` = 0.4×severity + 0.6×quality, which is not a health measure |
| `HealthReport { component, status, message }` | PLATO health report input |
| `HealthStatus` | `Healthy` / `Degraded` / `Faulted` / `Unknown` |
| `KintsugiHealth` | Analyzer. `health_as_repair()`, `system_beauty()`, `severity_distribution()` |

### Quipu Tile — Incan Knot Encoding

| Type | Description |
|---|---|
| `Knot::Digit(u8)` / `Knot::Branch(CordTree)` | Hierarchical digit encoding |
| `CordTree { knots, checksum }` | Knot sequence with corruption detection |
| `QuipuTile` | Encoder/decoder with configurable decimal precision |

```rust
# use plato_mythos_bridge::*;
let q = QuipuTile::new(2);
let cord = q.encode_tiles(&[1.23, -4.56]).unwrap();
assert!(cord.validate());
let decoded = q.decode_tiles(&cord).unwrap();
```

### Songline Navigation — Aboriginal Pathfinding

| Type | Description |
|---|---|
| `SonglineGraph` | Bidirectional room graph with traversal counts and latency |
| `SonglineNavigation` | Pathfinding that prefers well-traveled routes (cost = latency / traversal_count) |

### Griot Memory — West African Oral History

| Type | Description |
|---|---|
| `RoomMemory` | Per-room event memory with exponential decay. `tradition_score()` checks if event types recur. |
| `GriotMemory` | Multi-room manager. `system_health()` = avg tradition score. |

### Palaver Consensus — African Negotiation

| Type | Description |
|---|---|
| `RoomConfig` | Key-value config proposal |
| `RoomConsensus` | Negotiation engine (50% convergence per round toward mean) |
| `PalaverConsensus::create_consensus(threshold)` | Factory |

### Symmetry Detection — Islamic Geometry

| Type | Description |
|---|---|
| `SymmetryGroup` | `None` / `Mirror` / `Translational` / `Rotational` / `Combined` |
| `SymmetryDetection` | `detect_metric_symmetry()`; `symmetry_health_score()` is its strength, or `None` for a series it cannot examine |

## How It Works

**Kintsugi Health**: Each `HealthReport` becomes a `GoldenSeam`. Nothing is repaired; the seam records the report. `system_beauty()` is the mean of `1 - severity` (Healthy 0, Degraded 0.4, Unknown 0.6, Faulted 0.9), so faults lower it. With no reports it is `None`.

**Quipu Tile**: Each value is rounded to the chosen precision and stored as one cord of `Knot::Digit`s, with `Knot::Minus` first if negative. A checksum over every knot in order catches accidental changes; it is not tamper proof. A value that cannot be kept exactly is an error.

**Songline Navigation**: A `SonglineGraph` stores rooms as nodes with bidirectional edges carrying `traversal_count` and `latency_ms`. Pathfinding uses cost = `latency_ms / traversal_count` — well-traveled edges have lower effective cost, mimicking how Aboriginal songlines make frequently-sung routes more navigable.

**Griot Memory**: Each `RoomMemory` stores events with timestamps. Recall uses exponential decay: weight = e^(-λ × age). `tradition_score()` checks if certain event types recur (like griots preserving oral traditions across generations). `system_health()` averages tradition scores across rooms.

**Palaver Consensus**: Each round, every value moves half way to the mean of the rooms that have that key. A value that is not a finite number is an error.

**Symmetry Detection**: Compares a series with its reverse, with itself a period later, and with itself turned round. It takes 4 to 10,000 finite points.

## The Math

- **Kintsugi system score**: mean of 1 - severity.
- **Exponential Decay (Griot)**: w(t) = e^(-λΔt) where λ is the decay rate and Δt is age. Events older than ~10/λ contribute negligibly.
- **Tradition Score**: 0.7 × (share of events whose type recurs) + 0.3 × (mean recency of the recurring types), at most 1.
- **Songline Edge Cost**: cost(e) = latency_ms / traversal_count. Effective cost decreases with use — a reinforcement signal.
- **Palaver Convergence**: v_{t+1} = v_t + 0.5 × (μ - v_t) where μ is the group mean. Converges geometrically: error halves each round.
- **Difference of two points**: d(a, b) = |a - b| / (|a| + |b|), and 0 if both are 0.
- **Mirror Symmetry**: 1 - mean of d(x[i], x[N-1-i]).
- **Translational Symmetry**: the best over periods p ≥ 2 of 1 - mean of d(x[i], x[i+p]).
- **Rotational Symmetry**: the best over shifts s ≥ 1 of 1 - mean of d(x[i], x[(i+s) mod N]).

## Testing

`cargo test` runs the tests, including comparisons with brute force on random inputs.

## License

MIT
