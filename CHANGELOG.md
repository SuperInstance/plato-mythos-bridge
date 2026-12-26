# Changelog

## 0.2.0

- The Quipu codec keeps the sign, refuses values it cannot keep exactly (`encode_tiles` returns a `Result`), and its checksum depends on the order of all knots. `Knot` has a new variant `Minus`; cords saved by 0.1 do not validate.
- Mirror symmetry compares every pair; rotational symmetry now turns the series round. `symmetry_health_score` returns an `Option`; `is_significant` is renamed `reaches`.
- `system_beauty` is the mean of `1 - severity`, so faults lower it; `None` without reports.
- `system_health` returns `None` with no rooms; a decay rate of NaN no longer scores as perfect.
- `negotiate` returns an error for values that are not finite, instead of reporting convergence.
- `record_traversal` counts for both directions; `add_edge` updates an existing edge and refuses bad latencies.
- CI runs on pull requests to `master`.
