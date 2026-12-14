# Open Diagnostic Platform

A native desktop diagnostic workstation prototype built with Rust and GPUI.

## Project goals

Open Diagnostic Platform exists for two reasons:

1. **Better free access to automotive diagnostics.** Capable diagnostic tools are often locked behind expensive subscriptions, dealer-only software or proprietary hardware. The aim of this project is to build an open, free diagnostic workstation that works with standard J2534 pass-thru interfaces, so that independent technicians, enthusiasts and owners can get meaningful access to their vehicles without that cost barrier.
2. **Learning.** This is also a personal learning project, built away from my day-to-day workshop role. It is how I am learning:
   - **Rust** - writing a real, non-trivial desktop application in the language.
   - **GPUI** - building a native, GPU-accelerated UI with the framework behind the Zed editor.
   - **J2534** - understanding the SAE J2534 pass-thru API from the software side: loading vendor DLLs, opening devices, connecting channels, filters and message handling.
   - **Diagnostic protocols in general** - OBD-II, UDS, KWP2000, CAN/ISO-TP and DoIP, and how manufacturers build on top of them.

Because of the learning focus, expect the code and architecture to change as my understanding improves.

## Roadmap

- [ ] Manufacturer-specific communication (OEM diagnostic sessions, security access, manufacturer-specific DIDs and routines)
- [ ] Test with a proper J2534 interface on a real vehicle
- [ ] Add more manufacturers
- [ ] Add coding options (variant coding / adaptations per manufacturer)
- [ ] Live data (real-time PID / DID streaming from the vehicle, replacing the simulated values)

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

