# Assignment R001 — Linux hardware sensor discovery

**Placement:** Weeks 1–2. **Prerequisite:** Updated Rust toolchain. **Deliverable:** Synchronous Rust CLI and tests, forming the foundation of Project A.

## Objective

Discover Linux hardware temperature sensors dynamically through `/sys/class/hwmon`, read measurements and report them in human-readable and JSON formats. Practice ownership, filesystem traversal, typed modeling, parsing, error handling and testable design.

## Requirements

1. Enumerate `hwmon*` directories (including directory symlinks) without assuming stable numeric indices.
2. Read each device's `name` and discover `tempN_input` attributes. Pair each input with `tempN_label` when present; use `tempN` as the fallback.
3. Parse signed integer millidegrees Celsius and convert to degrees Celsius. Preserve device identity and sensor identity, including distinct devices with identical names.
4. Handle missing labels, unreadable or malformed inputs and devices disappearing during discovery. Report recoverable errors to stderr and continue; return nonzero for an inaccessible root or no successfully acquired measurements.
5. Provide a human-readable default output and `--json` output containing only valid JSON on stdout. Support `--root PATH` for fixtures, defaulting to `/sys/class/hwmon`.
6. Use deterministic output ordering. Do not write to sysfs or change fan/power settings.

Example (illustrative values):

```text
DEVICE     SENSOR    VALUE
k10temp    Tctl      48.2 °C
k10temp    Tccd1     42.5 °C
amdgpu     edge      52.0 °C
```

Example JSON shape (field names may be refined):

```json
[{"device":"k10temp","device_id":"hwmon2","sensor":"Tctl","attribute":"temp1","celsius":48.2}]
```

`device_id` is a per-discovery identifier, not a persistent hardware identity.

## Order of operations

1. Inspect actual sysfs names, labels and input values using shell tools.
2. Create a Cargo binary project, either standalone or within an existing practice workspace.
3. Define a measurement struct and choose an error representation. Keep discovery separate from formatting and CLI handling.
4. Implement single-device discovery, then root enumeration and recovery behavior.
5. Add human-readable output, argument handling and JSON serialization.
6. Create temporary fixture directories and test without requiring specific hardware.
7. Run formatting, linting and tests; run the program on the development host and compare against shell readings (allow for sampling variation).
8. Write README with build/run instructions, assumptions, design decisions and limitations.

## Acceptance checklist

- [ ] Discovers multiple devices and nonconsecutive sensor indices.
- [ ] Supports missing labels and duplicate device names without losing identity.
- [ ] Correctly parses positive, zero and negative temperatures.
- [ ] Handles malformed data and missing files without panic; reports partial failure.
- [ ] Supports a fixture root and tests normal, empty and failure cases.
- [ ] Human-readable and JSON modes work; diagnostics do not contaminate JSON stdout.
- [ ] Formatting, Clippy and tests pass.
- [ ] README and sample output included; Cargo.lock committed.

## Constraints and review

Use synchronous safe Rust; avoid `unsafe`, Tokio, databases and HTTP at this stage. Standard library plus argument parsing/serialization crates (e.g. clap, serde, serde_json) are sufficient. A small test-only fixture dependency is acceptable if justified. Avoid excessive cloning or premature abstractions. No production implementation is supplied: the exercise is intended to assess independent competency.

Explain during review: ownership of strings and paths; handling `Option` vs `Result`; why hwmon numbering is unstable; error policy; how fixture-based tests enable CI without real sensors.

References: [Rust Book](https://doc.rust-lang.org/book/), [std::fs](https://doc.rust-lang.org/std/fs/), [Linux hwmon sysfs interface](https://docs.kernel.org/hwmon/sysfs-interface.html).

**Deferred:** fan speeds, voltage/power measurements, persistent device identity, polling, telemetry service, async drivers and hardware controls.
