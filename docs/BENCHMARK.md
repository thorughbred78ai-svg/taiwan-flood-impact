# Benchmark — AI flood forecasting module

Measured 2027-01-02 on Omarchy (localhost, synthetic data only).

| Metric | Value |
|---|---|
| Synthetic test NSE | 0.980 |
| Extreme peak (top 1%) underestimation | 7.23% |
| Train / test hours (synthetic) | 4000 / 2000 |
| Real Taiwan catchment accuracy | cannot_judge |

The synthetic catchment is a two-store nonlinear reservoir, deliberately
learnable; NSE 0.980 on synthetic data does NOT imply real-world skill.
Extreme peaks are still underestimated (7.23%), consistent with the
literature finding that ML rainfall-runoff models underpredict extremes.
Not an official warning system; missing data is not safety.

Reproduce: `GET /api/ai-flood/benchmark`.
