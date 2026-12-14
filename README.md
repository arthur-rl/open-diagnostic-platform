# Torque Desk

A native desktop diagnostic workstation prototype built with Rust and GPUI.

## Included in this prototype

- Multi-brand workspace selector (BMW, Mercedes-Benz, VAG, Ford, Vauxhall, Toyota, JLR, Universal OBD)
- Vehicle overview and ECU status dashboard
- Full-scan interaction with illustrative DTC results
- Live-data page with illustrative PIDs
- Placeholder workspaces for actuator tests, service functions and reports
- Dark, workshop-oriented interface with a compact navigation rail

> **Important:** This is a UI prototype. It does not communicate with a vehicle, VCI, OBD adapter, J2534 device, CAN bus, DoIP gateway or OEM server. All vehicle details, faults and live values are simulated. Do not use demo values to diagnose or repair a vehicle.

## Requirements

- Current stable Rust toolchain (`rustup update stable`)
- Git
- Platform dependencies required by GPUI / Zed for your operating system

GPUI is pre-1.0 and changes frequently. This project tracks the upstream Zed repository for both `gpui` and `gpui_platform` so their APIs stay aligned.

## Run

```bash
cargo run
```

The first build can take some time because GPUI and its native dependencies must be compiled.

## Suggested next architecture step

Keep the UI independent from hardware. Add a `diagnostics` crate with traits such as `VehicleInterface`, `Transport`, `Protocol`, `EcuSession` and `DiagnosticService`. Implement simulated transport first, then add adapters for ELM327 / STN, J2534, CAN, DoIP and OEM-specific workflows. Brand coverage should be capability-driven rather than a collection of hard-coded brand screens.
