# AI Flood Forecasting — method and license boundaries

## What this module is
An original, lightweight GRU rainfall-runoff concept implementation in
Rust (`src/ai_flood.rs`): fixed-reservoir GRU features (12 hidden units),
a ridge-regression readout trained on a synthetic two-store catchment,
and a mass-conservation cap (cumulative predicted outflow cannot exceed
cumulative rainfall volume plus an initial-storage allowance).

Endpoints:
- `POST /api/ai-flood/forecast` — rain series → discharge series, peak,
  exceedance depth scenario, village population/address-point impact
  estimates (missing inputs → `cannot_judge`).
- `GET /api/ai-flood/benchmark` — synthetic NSE and extreme-peak
  underestimation (see BENCHMARK.md).

## International method references (literature only, no code copied)
- Kratzert et al., "Rainfall–runoff modelling using Long Short-Term
  Memory (LSTM) networks", HESS 2019 — LSTM rainfall-runoff approach.
- Hoedt et al., mass-conserving LSTM (MC-LSTM), HESS 2021 — the
  mass-conservation constraint concept, re-implemented originally here
  as a cumulative-volume cap (not their cell equations).
- NeuralHydrology (BSD-3-Clause) and OpenHydroNet (Apache-2.0):
  referenced for context only; no code, weights, or data copied.
- UK flood benchmark / impact-based forecasting practice: warning value
  comes from impact (people/property affected), not discharge alone —
  hence the village impact layer.

## Honest limits
- Synthetic catchment only; real Taiwan catchment accuracy: cannot_judge.
- Fixed reservoir + linear readout is a concept demo, not a trained
  deep LSTM; full BPTT training is future work.
- Extreme peaks underestimated by 7.23% even on synthetic data.
- Not an official forecast or warning; official information prevails.
