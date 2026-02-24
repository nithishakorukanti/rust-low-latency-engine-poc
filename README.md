# Rust Low-Latency Engine POC

Role-aligned POC for Hunter Bond `Software Engineer (Rust)` (`SOFTENGLONRD0126`).

## Focus
- Rust-first backend implementation with low-overhead request paths
- Reliability and operational readiness (`/health`, structured logging)
- Foundation for low-latency trading platform components

## Run
```bash
cargo run
```

## Quick test
```bash
curl http://localhost:8080/health
curl http://localhost:8080/latency/probe
```

## Planned extension
- lock-free queue based ingestion path
- profiling baseline and throughput benchmark harness
- exchange connectivity simulation module
