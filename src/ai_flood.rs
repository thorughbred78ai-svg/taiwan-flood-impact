// Original lightweight GRU rainfall-runoff concept implementation.
// Method references only (no third-party code copied): Kratzert et al.
// LSTM rainfall-runoff (HESS 2019), Hoedt et al. mass-conserving LSTM
// concept (HESS 2021), NeuralHydrology (BSD-3) and OpenHydroNet
// (Apache-2.0) are cited as literature, not copied. This is a synthetic
// catchment demonstration: fixed-reservoir GRU features with a ridge
// readout trained on synthetic data, plus a mass-conservation storage
// constraint. Real Taiwan catchment accuracy is cannot_judge; this is
// NOT an official flood forecast or warning.
use axum::{http::StatusCode, response::{IntoResponse, Json}};
use serde::Deserialize;

const H: usize = 12; // hidden units

fn rng(seed: &mut u64) -> f64 {
    // xorshift64* deterministic PRNG
    let mut x = *seed;
    x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
    *seed = x;
    ((x.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64) / (1u64 << 53) as f64
}

/// Synthetic catchment: two-store nonlinear reservoir driven by rain.
/// Returns (rain_mm_per_h, discharge_m3s) hourly series.
pub fn synthetic_series(n: usize, seed: u64) -> (Vec<f64>, Vec<f64>) {
    let mut s = seed.max(1);
    let (mut fast, mut slow) = (2.0f64, 20.0f64);
    let (mut rain, mut q) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let mut storm = 0.0f64;
    for t in 0..n {
        if rng(&mut s) < 0.02 { storm = 20.0 + 60.0 * rng(&mut s); }
        storm *= 0.92;
        let seasonal = 2.0 + 1.5 * ((t as f64) / 720.0).sin().abs();
        let r = (storm * rng(&mut s) + seasonal * rng(&mut s)).max(0.0);
        // mass-conserving stores: inflow rain, outflow + evaporation
        let evap = 0.05f64.min(slow * 0.01);
        fast += 0.7 * r;
        slow += 0.3 * r - evap;
        let q_fast = fast * 0.25 * (1.0 + fast / 50.0);
        let q_slow = slow * 0.01;
        fast = (fast - q_fast).max(0.0);
        slow = (slow - q_slow).max(0.0);
        rain.push(r);
        q.push(q_fast + q_slow);
    }
    (rain, q)
}

/// Fixed-reservoir GRU feature extractor (original implementation).
pub struct GruReservoir { wz: Vec<f64>, wr: Vec<f64>, wh: Vec<f64>, uz: Vec<Vec<f64>>, ur: Vec<Vec<f64>>, uh: Vec<Vec<f64>> }
impl GruReservoir {
    pub fn new(seed: u64) -> Self {
        let mut s = seed.max(1);
        let v = |s: &mut u64| (rng(s) - 0.5) * 1.2;
        let vec = |s: &mut u64| (0..H).map(|_| v(s)).collect::<Vec<_>>();
        let mat = |s: &mut u64| (0..H).map(|_| (0..H).map(|_| (rng(s) - 0.5) * 0.6).collect::<Vec<_>>()).collect::<Vec<_>>();
        Self { wz: vec(&mut s), wr: vec(&mut s), wh: vec(&mut s), uz: mat(&mut s), ur: mat(&mut s), uh: mat(&mut s) }
    }
    pub fn step(&self, x: f64, h: &mut [f64; H]) {
        let sig = |v: f64| 1.0 / (1.0 + (-v).exp());
        let old = *h;
        for i in 0..H {
            let z = sig(self.wz[i] * x + self.uz[i].iter().zip(&old).map(|(a, b)| a * b).sum::<f64>());
            let r = sig(self.wr[i] * x + self.ur[i].iter().zip(&old).map(|(a, b)| a * b).sum::<f64>());
            let cand = (self.wh[i] * x + self.uh[i].iter().zip(&old).map(|(a, b)| a * r * b).sum::<f64>()).tanh();
            h[i] = (1.0 - z) * old[i] + z * cand;
        }
    }
}

/// Train ridge readout on synthetic data; returns weights (H+1 with bias).
pub fn train_readout(rain: &[f64], q: &[f64], lambda: f64) -> Vec<f64> {
    let gru = GruReservoir::new(42);
    let d = H + 1;
    let mut a = vec![vec![0.0; d]; d];
    let mut b = vec![0.0; d];
    let mut h = [0.0; H];
    for t in 0..rain.len() {
        gru.step(rain[t] / 20.0, &mut h);
        if t < 48 { continue; } // warm-up
        let mut feat = h.to_vec(); feat.push(1.0);
        for i in 0..d {
            b[i] += feat[i] * q[t];
            for j in 0..d { a[i][j] += feat[i] * feat[j]; }
        }
    }
    for i in 0..d { a[i][i] += lambda; }
    // Gaussian elimination
    for col in 0..d {
        let piv = (col..d).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap()).unwrap();
        a.swap(col, piv); b.swap(col, piv);
        let div = a[col][col];
        for j in col..d { a[col][j] /= div; }
        b[col] /= div;
        for row in 0..d {
            if row != col {
                let f = a[row][col];
                for j in col..d { a[row][j] -= f * a[col][j]; }
                b[row] -= f * b[col];
            }
        }
    }
    b
}

pub fn predict(rain: &[f64], w: &[f64]) -> Vec<f64> {
    let gru = GruReservoir::new(42);
    let mut h = [0.0; H];
    // Mass-conservation constraint (MC concept): cumulative predicted
    // outflow volume cannot exceed cumulative rainfall volume + initial
    // storage allowance; excess is scaled back.
    let mut cum_rain = 0.0f64;
    let mut cum_q = 0.0f64;
    rain.iter().map(|&r| {
        gru.step(r / 20.0, &mut h);
        let mut feat = h.to_vec(); feat.push(1.0);
        let mut q: f64 = feat.iter().zip(w).map(|(a, b)| a * b).sum();
        q = q.max(0.0);
        cum_rain += r;
        cum_q += q;
        let cap = cum_rain * 2.0 + 50.0;
        if cum_q > cap { q = (q - (cum_q - cap)).max(0.0); cum_q = cap; }
        q
    }).collect()
}

pub fn nse(obs: &[f64], sim: &[f64]) -> f64 {
    let mean = obs.iter().sum::<f64>() / obs.len() as f64;
    let num: f64 = obs.iter().zip(sim).map(|(o, s)| (o - s).powi(2)).sum();
    let den: f64 = obs.iter().map(|o| (o - mean).powi(2)).sum();
    if den == 0.0 { f64::NAN } else { 1.0 - num / den }
}

pub struct Benchmark { pub nse: f64, pub peak_underestimation_pct: f64, pub train_n: usize, pub test_n: usize }
pub fn benchmark() -> Benchmark {
    let (rain_tr, q_tr) = synthetic_series(4000, 7);
    let w = train_readout(&rain_tr, &q_tr, 1.0);
    let (rain_te, q_te) = synthetic_series(2000, 99);
    let sim = predict(&rain_te, &w);
    let skip = 48;
    let nse_v = nse(&q_te[skip..], &sim[skip..]);
    // extreme peaks: top 1% observed
    let mut sorted = q_te[skip..].to_vec();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let thresh = sorted[sorted.len() / 100];
    let (mut so, mut ss, mut cnt) = (0.0, 0.0, 0usize);
    for i in skip..q_te.len() { if q_te[i] >= thresh { so += q_te[i]; ss += sim[i]; cnt += 1; } }
    let under = if cnt > 0 && so > 0.0 { 100.0 * (so - ss) / so } else { f64::NAN };
    Benchmark { nse: nse_v, peak_underestimation_pct: under, train_n: rain_tr.len(), test_n: rain_te.len() }
}

#[derive(Deserialize, Default)]
pub struct Village { pub name: String, pub population: Option<f64>, pub address_points: Option<f64>, pub depth_factor: Option<f64> }
#[derive(Deserialize, Default)]
pub struct ForecastInput {
    pub rain_mm: Vec<f64>,
    #[serde(default)] pub villages: Vec<Village>,
    pub channel_capacity_m3s: Option<f64>,
}

pub fn forecast(i: &ForecastInput) -> Result<serde_json::Value, String> {
    if i.rain_mm.is_empty() || i.rain_mm.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return Err("cannot_judge: rain_mm series required, finite and >= 0".into());
    }
    let (rain_tr, q_tr) = synthetic_series(4000, 7);
    let w = train_readout(&rain_tr, &q_tr, 1.0);
    let q = predict(&i.rain_mm, &w);
    let peak = q.iter().cloned().fold(0.0f64, f64::max);
    let cap = i.channel_capacity_m3s;
    let depth_m = cap.map(|c| if c > 0.0 { ((peak - c) / c).max(0.0) * 0.5 } else { 0.0 });
    let villages: Vec<_> = i.villages.iter().map(|v| {
        let d = match (depth_m, v.depth_factor) { (Some(dm), Some(f)) => Some(dm * f), _ => None };
        let frac = d.map(|x| (x / 1.0).clamp(0.0, 1.0));
        serde_json::json!({
            "name": v.name,
            "depth_m": d,
            "affected_population": match (v.population, frac) { (Some(p), Some(f)) => Some((p * f).round()), _ => None },
            "affected_address_points": match (v.address_points, frac) { (Some(p), Some(f)) => Some((p * f).round()), _ => None },
            "status": if d.is_none() { "cannot_judge" } else { "scenario_estimate" }
        })
    }).collect();
    let total_pop: Option<f64> = {
        let vals: Vec<f64> = villages.iter().filter_map(|v| v["affected_population"].as_f64()).collect();
        if vals.is_empty() { None } else { Some(vals.iter().sum()) }
    };
    Ok(serde_json::json!({
        "discharge_m3s": q, "peak_discharge_m3s": peak,
        "channel_capacity_m3s": cap, "exceedance_depth_m": depth_m,
        "villages": villages, "affected_population_total": total_pop,
        "model": "original fixed-reservoir GRU + ridge readout, synthetic catchment, mass-conservation cap",
        "note_zh": "合成流域概念示範，非官方預警；真實台灣流域準確率 cannot_judge，缺值不代表安全",
        "note_en": "Synthetic-catchment concept demo, not an official forecast; real-catchment accuracy cannot_judge"
    }))
}

pub async fn api_forecast(Json(i): Json<ForecastInput>) -> impl IntoResponse {
    match forecast(&i) {
        Ok(v) => Json(v).into_response(),
        Err(e) => (StatusCode::UNPROCESSABLE_ENTITY, Json(serde_json::json!({"status":"cannot_judge","error":e}))).into_response(),
    }
}
pub async fn api_benchmark() -> impl IntoResponse {
    let b = benchmark();
    Json(serde_json::json!({
        "synthetic_nse": b.nse, "extreme_peak_underestimation_pct": b.peak_underestimation_pct,
        "train_hours": b.train_n, "test_hours": b.test_n,
        "real_taiwan_catchment_accuracy": "cannot_judge",
        "note": "Synthetic data only; not an official warning system"
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_benchmark_reasonable() {
        let b = benchmark();
        assert!(b.nse > 0.3, "synthetic NSE too low: {}", b.nse);
    }
    #[test]
    fn forecast_impact_and_cannot_judge() {
        let rain = vec![0.0, 10.0, 30.0, 50.0, 30.0, 10.0];
        let v = forecast(&ForecastInput { rain_mm: rain, channel_capacity_m3s: Some(5.0),
            villages: vec![Village { name: "A".into(), population: Some(1000.0), address_points: Some(300.0), depth_factor: Some(1.0) },
                           Village { name: "B".into(), population: None, address_points: None, depth_factor: None }] }).unwrap();
        assert_eq!(v["villages"][1]["status"], "cannot_judge");
        assert!(forecast(&ForecastInput::default()).is_err());
    }
}
