// Taiwan flood-impact assessment engine (taiwan-flood-impact).
//
// A generic, county-switchable impact engine generalised from the
// taoyuan-impact platform: given a flood extent (user-drawn polygon /
// rectangle / circle, or an imported GeoJSON polygon) and a depth model
// (uniform depth scenario, or a simplified "bathtub" water-level model),
// it estimates affected address points, village-level population
// (area-weighted), shelters / rescue resources inside the extent, and a
// depth-damage-curve loss estimate with fully adjustable parameters.
//
// Design references only -- no code copied: SFINCS and LISFLOOD-FP
// (GPL-3.0), Delft3D and TELEMAC (GPL), HEC-RAS / HEC-FIA (USACE freeware,
// not open source). This tool is NOT a hydrodynamic model: the bathtub
// scenario is a static water-level-minus-ground approximation with no
// flow routing, connectivity, drainage or defence representation. Flood
// potential (WMS) layers are for preparedness only, not realtime flood
// forecasting. Loss figures are illustrative auxiliary estimates, not
// official assessments.

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    extract::State,
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

const INDEX: &str = include_str!("index.html");
type Pt = (f64, f64); // (lon, lat) WGS84

fn err(msg: &str, msg_zh: &str) -> axum::response::Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": msg, "error_zh": msg_zh })),
    )
        .into_response()
}

// ---------- Geometry helpers (local equirectangular projection) ----------

fn kx(lat: f64) -> f64 {
    111_320.0 * lat.to_radians().cos() // metres per degree longitude
}
const KY: f64 = 110_800.0; // metres per degree latitude near 25N (approx.)

fn dist_m(a: Pt, b: Pt) -> f64 {
    let dx = (a.0 - b.0) * kx((a.1 + b.1) / 2.0);
    let dy = (a.1 - b.1) * KY;
    (dx * dx + dy * dy).sqrt()
}

fn ring_area_m2(ring: &[Pt]) -> f64 {
    if ring.len() < 3 {
        return 0.0;
    }
    let lat0 = ring.iter().map(|p| p.1).sum::<f64>() / ring.len() as f64;
    let (kxv, lon0) = (kx(lat0), ring[0].0);
    let mut s = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        s += (a.0 - lon0) * kxv * (b.1 * KY) - (b.0 - lon0) * kxv * (a.1 * KY);
    }
    (s / 2.0).abs()
}

fn bbox_of(pts: &[Pt]) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in pts {
        b[0] = b[0].min(p.0);
        b[1] = b[1].min(p.1);
        b[2] = b[2].max(p.0);
        b[3] = b[3].max(p.1);
    }
    b
}

fn point_in_ring(p: Pt, ring: &[Pt]) -> bool {
    // Ray casting; ring may or may not repeat the first point at the end.
    let mut inside = false;
    let n = ring.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = ring[i];
        let (xj, yj) = ring[j];
        if (yi > p.1) != (yj > p.1) {
            let x = xi + (p.1 - yi) / (yj - yi) * (xj - xi);
            if p.0 < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// TWD97 (EPSG:3826, central meridian 121E) -> WGS84, standard series
/// expansion (same approach as the sister taoyuan-impact project).
fn twd97_to_wgs84(x: f64, y: f64) -> Pt {
    let a = 6378137.0_f64;
    let f: f64 = 1.0 / 298.257222101;
    let k0 = 0.9999;
    let dx = 250000.0;
    let lon0 = 121.0_f64.to_radians();
    let e = (2.0 * f - f * f).sqrt();
    let e2 = e * e;
    let ep2 = e2 / (1.0 - e2);
    let m = y / k0;
    let mu = m / (a * (1.0 - e2 / 4.0 - 3.0 * e2.powi(2) / 64.0 - 5.0 * e2.powi(3) / 256.0));
    let e1 = (1.0 - (1.0 - e2).sqrt()) / (1.0 + (1.0 - e2).sqrt());
    let j1 = 3.0 * e1 / 2.0 - 27.0 * e1.powi(3) / 32.0;
    let j2 = 21.0 * e1.powi(2) / 16.0 - 55.0 * e1.powi(4) / 32.0;
    let j3 = 151.0 * e1.powi(3) / 96.0;
    let j4 = 1097.0 * e1.powi(4) / 512.0;
    let fp = mu + j1 * (2.0 * mu).sin() + j2 * (4.0 * mu).sin() + j3 * (6.0 * mu).sin()
        + j4 * (8.0 * mu).sin();
    let c1 = ep2 * fp.cos().powi(2);
    let t1 = fp.tan().powi(2);
    let n1 = a / (1.0 - e2 * fp.sin().powi(2)).sqrt();
    let r1 = a * (1.0 - e2) / (1.0 - e2 * fp.sin().powi(2)).powf(1.5);
    let d = (x - dx) / (n1 * k0);
    let lat = fp - (n1 * fp.tan() / r1)
        * (d.powi(2) / 2.0
            - (5.0 + 3.0 * t1 + 10.0 * c1 - 4.0 * c1.powi(2) - 9.0 * ep2) * d.powi(4) / 24.0
            + (61.0 + 90.0 * t1 + 298.0 * c1 + 45.0 * t1.powi(2) - 252.0 * ep2
                - 3.0 * c1.powi(2))
                * d.powi(6)
                / 720.0);
    let lon = lon0
        + (d - (1.0 + 2.0 * t1 + c1) * d.powi(3) / 6.0
            + (5.0 - 2.0 * c1 + 28.0 * t1 - 8.0 * c1.powi(2) + 8.0 * ep2 + 24.0 * t1.powi(2))
                * d.powi(5)
                / 120.0)
            / fp.cos();
    (lon.to_degrees(), lat.to_degrees())
}

// ---------- Data model ----------

struct Village {
    district: String,
    name: String,
    population: i64,
    households: i64,
    ring: Vec<Pt>,
    bbox: [f64; 4],
    area_m2: f64,
}

#[derive(Clone)]
struct Facility {
    name: String,
    district: String,
    address: String,
    capacity: i64,
    category: String,
    pt: Pt,
}

struct County {
    id: String,
    name_zh: String,
    name_en: String,
    center: Pt,
    zoom: u32,
    villages: Vec<Village>,
    villages_geojson: String,
    shelters: Vec<Facility>,
    shelters_geojson: String,
    flood_shelters: Vec<Facility>,
    flood_shelters_geojson: String,
    resources: Vec<Facility>,
    resources_geojson: String,
    /// Address points sorted by 0.01-degree cell; empty when CSV absent.
    points: Vec<(i32, i32)>, // lon/lat * 1e7
    grid: HashMap<(i32, i32), (u32, u32)>,
    address_available: bool,
    address_note: String,
}

struct App {
    counties: HashMap<String, County>,
}

fn read_or_empty_fc(path: &str) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|_| "{\"type\":\"FeatureCollection\",\"features\":[]}".to_string())
}

fn parse_facilities(text: &str) -> Vec<Facility> {
    let v: serde_json::Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    if let Some(feats) = v["features"].as_array() {
        for f in feats {
            let c = &f["geometry"]["coordinates"];
            let (Some(lon), Some(lat)) = (c[0].as_f64(), c[1].as_f64()) else {
                continue;
            };
            let p = &f["properties"];
            out.push(Facility {
                name: p["name"].as_str().unwrap_or("").to_string(),
                district: p["district"].as_str().unwrap_or("").to_string(),
                address: p["address"].as_str().unwrap_or("").to_string(),
                capacity: p["capacity"].as_i64().unwrap_or(0),
                category: p["category"].as_str().unwrap_or("").to_string(),
                pt: (lon, lat),
            });
        }
    }
    out
}

fn load_taoyuan(data_dir: &str) -> County {
    // Villages (bundled, simplified boundaries + village-level population)
    #[derive(Deserialize)]
    struct Fc {
        features: Vec<Feat>,
    }
    #[derive(Deserialize)]
    struct Feat {
        properties: Props,
        geometry: Geom,
    }
    #[derive(Deserialize)]
    struct Props {
        #[serde(default)]
        district: String,
        #[serde(default)]
        village: String,
        #[serde(default)]
        population: i64,
        #[serde(default)]
        households: i64,
    }
    #[derive(Deserialize)]
    struct Geom {
        coordinates: Vec<Vec<Pt>>,
    }
    let villages_geojson = read_or_empty_fc(&format!("{data_dir}/villages_taoyuan.geojson"));
    let mut villages = Vec::new();
    if let Ok(fc) = serde_json::from_str::<Fc>(&villages_geojson) {
        for f in fc.features {
            if let Some(ring) = f.geometry.coordinates.into_iter().next() {
                if ring.len() >= 3 {
                    villages.push(Village {
                        district: f.properties.district,
                        name: f.properties.village,
                        population: f.properties.population,
                        households: f.properties.households,
                        bbox: bbox_of(&ring),
                        area_m2: ring_area_m2(&ring),
                        ring,
                    });
                }
            }
        }
    }
    let shelters_geojson = read_or_empty_fc(&format!("{data_dir}/shelters_taoyuan.geojson"));
    let flood_shelters_geojson =
        read_or_empty_fc(&format!("{data_dir}/flood_shelters_taoyuan.geojson"));
    let resources_geojson = read_or_empty_fc(&format!("{data_dir}/resources_taoyuan.geojson"));

    // Address points: optional large CSV (TWD97 x,y in the last two
    // columns), git-ignored; see data/README.md for how to obtain it.
    let mut points: Vec<(i32, i32)> = Vec::new();
    let mut note = String::new();
    match std::fs::File::open(format!("{data_dir}/address_taoyuan.csv")) {
        Ok(file) => {
            use std::io::BufRead;
            for line in std::io::BufReader::new(file).lines().skip(1) {
                let Ok(line) = line else { continue };
                let mut it = line.rsplitn(3, ',');
                let (Some(ys), Some(xs)) = (it.next(), it.next()) else {
                    continue;
                };
                if let (Ok(x), Ok(y)) = (xs.trim().parse::<f64>(), ys.trim().parse::<f64>()) {
                    if x > 100_000.0 && y > 2_000_000.0 {
                        let p = twd97_to_wgs84(x, y);
                        points.push(((p.0 * 1e7).round() as i32, (p.1 * 1e7).round() as i32));
                    }
                }
            }
            if points.is_empty() {
                note = "address CSV present but no valid TWD97 rows parsed".to_string();
            }
        }
        Err(_) => {
            note = "address_taoyuan.csv not present (see data/README.md); address-point counts unavailable, population/shelter estimates still work".to_string();
        }
    }
    points.sort_unstable_by_key(|p| (p.0.div_euclid(100_000), p.1.div_euclid(100_000)));
    let mut grid: HashMap<(i32, i32), (u32, u32)> = HashMap::new();
    for (i, p) in points.iter().enumerate() {
        let e = grid
            .entry((p.0.div_euclid(100_000), p.1.div_euclid(100_000)))
            .or_insert((i as u32, i as u32));
        e.1 = i as u32 + 1;
    }
    let address_available = !points.is_empty();
    County {
        id: "taoyuan".into(),
        name_zh: "桃園市".into(),
        name_en: "Taoyuan City".into(),
        center: (121.24, 24.96),
        zoom: 11,
        shelters: parse_facilities(&shelters_geojson),
        flood_shelters: parse_facilities(&flood_shelters_geojson),
        resources: parse_facilities(&resources_geojson),
        villages,
        villages_geojson,
        shelters_geojson,
        flood_shelters_geojson,
        resources_geojson,
        points,
        grid,
        address_available,
        address_note: note,
    }
}

fn load_app() -> App {
    let data_dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string());
    let taoyuan = load_taoyuan(&data_dir);
    eprintln!(
        "loaded county {}: {} villages, {} shelters, {} flood shelters, {} resources, {} address points (available={})",
        taoyuan.id,
        taoyuan.villages.len(),
        taoyuan.shelters.len(),
        taoyuan.flood_shelters.len(),
        taoyuan.resources.len(),
        taoyuan.points.len(),
        taoyuan.address_available
    );
    let mut counties = HashMap::new();
    counties.insert(taoyuan.id.clone(), taoyuan);
    App { counties }
}

// ---------- Impact engine ----------

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Shape {
    /// "polygon" | "rectangle" | "circle"
    kind: String,
    /// polygon vertices [lon,lat] (rectangle: two opposite corners)
    #[serde(default)]
    coords: Vec<Pt>,
    #[serde(default)]
    center: Option<Pt>,
    #[serde(default)]
    radius_m: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct DepthModel {
    /// "uniform" | "bathtub"
    kind: String,
    #[serde(default)]
    depth_m: Option<f64>,
    /// bathtub: water surface elevation (m)
    #[serde(default)]
    water_level_m: Option<f64>,
    /// bathtub: ground elevation at shape centre (m)
    #[serde(default)]
    ground_elev_m: Option<f64>,
    /// bathtub: ground rises this many metres per km from the centre
    #[serde(default)]
    ground_slope_m_per_km: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct LossParams {
    /// Illustrative building+contents value per address point (TWD)
    #[serde(default = "default_unit_value")]
    unit_value_twd: f64,
    /// Illustrative per-capita loss at ratio 1.0 (TWD)
    #[serde(default = "default_per_capita")]
    per_capita_twd: f64,
    /// Depth-damage curve: [depth_m, loss_ratio] pairs, ascending depth
    #[serde(default = "default_curve")]
    curve: Vec<[f64; 2]>,
}
fn default_unit_value() -> f64 {
    1_500_000.0
}
fn default_per_capita() -> f64 {
    50_000.0
}
fn default_curve() -> Vec<[f64; 2]> {
    vec![
        [0.0, 0.0],
        [0.3, 0.08],
        [0.5, 0.15],
        [1.0, 0.30],
        [2.0, 0.50],
        [3.0, 0.65],
        [5.0, 0.80],
    ]
}
impl Default for LossParams {
    fn default() -> Self {
        LossParams {
            unit_value_twd: default_unit_value(),
            per_capita_twd: default_per_capita(),
            curve: default_curve(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct ImpactReq {
    #[serde(default = "default_county")]
    county: String,
    shape: Shape,
    depth: DepthModel,
    #[serde(default)]
    loss: LossParams,
}
fn default_county() -> String {
    "taoyuan".to_string()
}

/// Depth bands [lo, hi) in metres; last band is open-ended.
const BANDS: [(f64, f64); 6] = [
    (0.0, 0.3),
    (0.3, 0.5),
    (0.5, 1.0),
    (1.0, 2.0),
    (2.0, 3.0),
    (3.0, f64::INFINITY),
];

fn band_index(depth: f64) -> Option<usize> {
    if depth <= 0.0 {
        return None;
    }
    BANDS.iter().position(|(lo, hi)| depth >= *lo && depth < *hi)
}

fn loss_ratio(curve: &[[f64; 2]], depth: f64) -> f64 {
    if curve.is_empty() || depth <= 0.0 {
        return 0.0;
    }
    if depth <= curve[0][0] {
        return curve[0][1].clamp(0.0, 1.0);
    }
    for w in curve.windows(2) {
        if depth <= w[1][0] {
            let (x0, y0, x1, y1) = (w[0][0], w[0][1], w[1][0], w[1][1]);
            if x1 <= x0 {
                return y1.clamp(0.0, 1.0);
            }
            return (y0 + (y1 - y0) * (depth - x0) / (x1 - x0)).clamp(0.0, 1.0);
        }
    }
    curve[curve.len() - 1][1].clamp(0.0, 1.0)
}

struct ResolvedShape {
    ring: Vec<Pt>, // polygon/rectangle outline (circle: 72-gon approx)
    bbox: [f64; 4],
    center: Pt,
    area_m2: f64,
    circle: Option<(Pt, f64)>,
}

fn resolve_shape(s: &Shape) -> Result<ResolvedShape, (String, String)> {
    let bad = |en: &str, zh: &str| (en.to_string(), zh.to_string());
    let valid_pt = |p: Pt| p.0.is_finite() && p.1.is_finite() && (119.0..=123.0).contains(&p.0) && (21.0..=26.5).contains(&p.1);
    match s.kind.as_str() {
        "polygon" => {
            if s.coords.len() < 3 || s.coords.len() > 2000 {
                return Err(bad("polygon needs 3..2000 vertices", "多邊形需 3 至 2000 個頂點"));
            }
            if !s.coords.iter().all(|p| valid_pt(*p)) {
                return Err(bad("polygon vertex outside Taiwan bounds", "多邊形頂點超出台灣範圍"));
            }
            let bbox = bbox_of(&s.coords);
            let center = ((bbox[0] + bbox[2]) / 2.0, (bbox[1] + bbox[3]) / 2.0);
            Ok(ResolvedShape {
                area_m2: ring_area_m2(&s.coords),
                ring: s.coords.clone(),
                bbox,
                center,
                circle: None,
            })
        }
        "rectangle" => {
            if s.coords.len() != 2 || !s.coords.iter().all(|p| valid_pt(*p)) {
                return Err(bad("rectangle needs two opposite corners in Taiwan", "矩形需兩個台灣範圍內的對角點"));
            }
            let (a, b) = (s.coords[0], s.coords[1]);
            let ring = vec![(a.0, a.1), (b.0, a.1), (b.0, b.1), (a.0, b.1)];
            let bbox = bbox_of(&ring);
            Ok(ResolvedShape {
                area_m2: ring_area_m2(&ring),
                center: ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0),
                ring,
                bbox,
                circle: None,
            })
        }
        "circle" => {
            let c = s.center.ok_or_else(|| bad("circle needs center", "圓形需圓心"))?;
            let r = s.radius_m.ok_or_else(|| bad("circle needs radius_m", "圓形需半徑"))?;
            if !valid_pt(c) || !(10.0..=50_000.0).contains(&r) {
                return Err(bad("circle center/radius out of range (radius 10..50000 m)", "圓心或半徑超出範圍（半徑 10 至 50000 公尺）"));
            }
            let mut ring = Vec::new();
            for i in 0..72 {
                let th = i as f64 / 72.0 * 2.0 * std::f64::consts::PI;
                ring.push((
                    c.0 + r * th.cos() / kx(c.1),
                    c.1 + r * th.sin() / KY,
                ));
            }
            Ok(ResolvedShape {
                bbox: bbox_of(&ring),
                area_m2: std::f64::consts::PI * r * r,
                ring,
                center: c,
                circle: Some((c, r)),
            })
        }
        _ => Err(bad("shape.kind must be polygon|rectangle|circle", "形狀類型須為 polygon|rectangle|circle")),
    }
}

impl ResolvedShape {
    fn contains(&self, p: Pt) -> bool {
        if p.0 < self.bbox[0] || p.0 > self.bbox[2] || p.1 < self.bbox[1] || p.1 > self.bbox[3] {
            return false;
        }
        match self.circle {
            Some((c, r)) => dist_m(p, c) <= r,
            None => point_in_ring(p, &self.ring),
        }
    }
}

fn depth_at(model: &DepthModel, shape: &ResolvedShape, p: Pt) -> f64 {
    match model.kind.as_str() {
        "bathtub" => {
            let wl = model.water_level_m.unwrap_or(0.0);
            let g0 = model.ground_elev_m.unwrap_or(0.0);
            let slope = model.ground_slope_m_per_km.unwrap_or(0.0);
            let ground = g0 + slope * dist_m(p, shape.center) / 1000.0;
            (wl - ground).max(0.0)
        }
        _ => model.depth_m.unwrap_or(0.0).max(0.0),
    }
}

fn validate(req: &ImpactReq) -> Result<ResolvedShape, (String, String)> {
    let bad = |en: &str, zh: &str| (en.to_string(), zh.to_string());
    let shape = resolve_shape(&req.shape)?;
    if shape.area_m2 <= 0.0 || shape.area_m2 > 3.6e10 {
        return Err(bad("shape area out of range", "形狀面積超出範圍"));
    }
    match req.depth.kind.as_str() {
        "uniform" => {
            let d = req.depth.depth_m.unwrap_or(f64::NAN);
            if !(0.0..=20.0).contains(&d) || d == 0.0 {
                return Err(bad("uniform depth_m must be in (0, 20]", "均一深度須介於 0（不含）至 20 公尺"));
            }
        }
        "bathtub" => {
            let wl = req.depth.water_level_m.unwrap_or(f64::NAN);
            let g0 = req.depth.ground_elev_m.unwrap_or(f64::NAN);
            let slope = req.depth.ground_slope_m_per_km.unwrap_or(0.0);
            if !wl.is_finite() || !g0.is_finite() || !(-10.0..=4000.0).contains(&wl)
                || !(-10.0..=4000.0).contains(&g0) || !(0.0..=500.0).contains(&slope)
            {
                return Err(bad("bathtub water_level/ground/slope out of range", "bathtub 水位/地面高程/坡度超出範圍"));
            }
            if wl <= g0 && slope == 0.0 {
                return Err(bad("bathtub water level must exceed ground elevation at centre (otherwise no flooding)", "bathtub 水位須高於中心地面高程（否則無淹水）"));
            }
        }
        _ => return Err(bad("depth.kind must be uniform|bathtub", "深度模式須為 uniform|bathtub")),
    }
    let l = &req.loss;
    if !(0.0..=1e9).contains(&l.unit_value_twd) || !(0.0..=1e8).contains(&l.per_capita_twd) {
        return Err(bad("loss unit values out of range", "損失單位價值超出範圍"));
    }
    if l.curve.len() < 2 || l.curve.len() > 50 {
        return Err(bad("loss curve needs 2..50 points", "損失曲線需 2 至 50 個點"));
    }
    for w in l.curve.windows(2) {
        if w[1][0] <= w[0][0] {
            return Err(bad("loss curve depths must strictly increase", "損失曲線深度須嚴格遞增"));
        }
    }
    for p in &l.curve {
        if !(0.0..=50.0).contains(&p[0]) || !(0.0..=1.0).contains(&p[1]) {
            return Err(bad("loss curve point out of range (depth 0..50, ratio 0..1)", "損失曲線點超出範圍（深度 0–50、比例 0–1）"));
        }
    }
    Ok(shape)
}

fn compute_impact(county: &County, req: &ImpactReq) -> Result<serde_json::Value, (String, String)> {
    let shape = validate(req)?;
    let curve = &req.loss.curve;

    // --- Address points per depth band (exact point test) ---
    let mut band_addr = [0u64; 6];
    let mut addr_loss = 0.0f64;
    let mut addr_total = 0u64;
    if county.address_available {
        let cx0 = (shape.bbox[0] * 1e7) as i32;
        let cx1 = (shape.bbox[2] * 1e7) as i32;
        let cy0 = (shape.bbox[1] * 1e7) as i32;
        let cy1 = (shape.bbox[3] * 1e7) as i32;
        for cx in cx0.div_euclid(100_000)..=cx1.div_euclid(100_000) {
            for cy in cy0.div_euclid(100_000)..=cy1.div_euclid(100_000) {
                if let Some(&(lo, hi)) = county.grid.get(&(cx, cy)) {
                    for i in lo..hi {
                        let sp = county.points[i as usize];
                        let p = (sp.0 as f64 / 1e7, sp.1 as f64 / 1e7);
                        if !shape.contains(p) {
                            continue;
                        }
                        let d = depth_at(&req.depth, &shape, p);
                        if let Some(b) = band_index(d) {
                            band_addr[b] += 1;
                            addr_total += 1;
                            addr_loss += req.loss.unit_value_twd * loss_ratio(curve, d);
                        }
                    }
                }
            }
        }
    }

    // --- Population: area-weighted by grid sampling over villages ---
    // Adaptive step: aim <= 120k cells, at least 10 m.
    let w_m = (shape.bbox[2] - shape.bbox[0]) * kx(shape.center.1);
    let h_m = (shape.bbox[3] - shape.bbox[1]) * KY;
    let step_m = ((w_m * h_m) / 120_000.0).sqrt().max(10.0);
    let step_lon = step_m / kx(shape.center.1);
    let step_lat = step_m / KY;
    let cell_area = step_m * step_m;
    let cand: Vec<usize> = county
        .villages
        .iter()
        .enumerate()
        .filter(|(_, v)| {
            v.bbox[0] <= shape.bbox[2] && v.bbox[2] >= shape.bbox[0]
                && v.bbox[1] <= shape.bbox[3] && v.bbox[3] >= shape.bbox[1]
        })
        .map(|(i, _)| i)
        .collect();
    // per village: flooded area per band
    let mut village_band_area: HashMap<usize, [f64; 6]> = HashMap::new();
    let mut flooded_area = 0.0f64;
    let mut band_area = [0.0f64; 6];
    let mut lon = shape.bbox[0] + step_lon / 2.0;
    while lon < shape.bbox[2] {
        let mut lat = shape.bbox[1] + step_lat / 2.0;
        while lat < shape.bbox[3] {
            let p = (lon, lat);
            if shape.contains(p) {
                let d = depth_at(&req.depth, &shape, p);
                if let Some(b) = band_index(d) {
                    flooded_area += cell_area;
                    band_area[b] += cell_area;
                    for &vi in &cand {
                        let v = &county.villages[vi];
                        if p.0 >= v.bbox[0] && p.0 <= v.bbox[2] && p.1 >= v.bbox[1]
                            && p.1 <= v.bbox[3] && point_in_ring(p, &v.ring)
                        {
                            village_band_area.entry(vi).or_insert([0.0; 6])[b] += cell_area;
                            break;
                        }
                    }
                }
            }
            lat += step_lat;
        }
        lon += step_lon;
    }
    let mut band_pop = [0.0f64; 6];
    let mut band_hh = [0.0f64; 6];
    let mut village_rows: Vec<serde_json::Value> = Vec::new();
    for (vi, areas) in &village_band_area {
        let v = &county.villages[*vi];
        if v.area_m2 <= 0.0 {
            continue;
        }
        let total_area: f64 = areas.iter().sum();
        let frac = (total_area / v.area_m2).min(1.0);
        let mut vpop = 0.0;
        for b in 0..6 {
            let f = (areas[b] / v.area_m2).min(1.0);
            band_pop[b] += v.population as f64 * f;
            band_hh[b] += v.households as f64 * f;
            vpop += v.population as f64 * f;
        }
        village_rows.push(json!({
            "district": v.district, "village": v.name,
            "population_total": v.population, "households_total": v.households,
            "flooded_area_km2": round3(total_area / 1e6),
            "village_area_km2": round3(v.area_m2 / 1e6),
            "flooded_fraction": round3(frac),
            "population_est": vpop.round() as i64,
        }));
    }
    village_rows.sort_by_key(|r| std::cmp::Reverse(r["population_est"].as_i64().unwrap_or(0)));
    let pop_total: f64 = band_pop.iter().sum();
    let hh_total: f64 = band_hh.iter().sum();
    // Per-capita loss uses band representative depth (midpoint, cap 4 m).
    let band_rep = [0.15, 0.4, 0.75, 1.5, 2.5, 4.0];
    let pop_loss: f64 = (0..6)
        .map(|b| band_pop[b] * req.loss.per_capita_twd * loss_ratio(curve, band_rep[b]))
        .sum();

    // --- Facilities inside flooded extent (depth > 0) ---
    let inside = |f: &Facility| {
        shape.contains(f.pt) && depth_at(&req.depth, &shape, f.pt) > 0.0
    };
    let fac_summary = |list: &[Facility]| {
        let hit: Vec<&Facility> = list.iter().filter(|f| inside(f)).collect();
        let cap: i64 = hit.iter().map(|f| f.capacity).sum();
        let mut rows: Vec<_> = hit
            .iter()
            .map(|f| {
                json!({"name": f.name, "district": f.district, "address": f.address,
                       "capacity": f.capacity, "category": f.category,
                       "lon": f.pt.0, "lat": f.pt.1,
                       "depth_m": round3(depth_at(&req.depth, &shape, f.pt))})
            })
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r["capacity"].as_i64().unwrap_or(0)));
        rows.truncate(50);
        (hit.len(), cap, rows)
    };
    let (shelter_n, shelter_cap, shelter_rows) = fac_summary(&county.shelters);
    let (fshelter_n, fshelter_cap, fshelter_rows) = fac_summary(&county.flood_shelters);
    let (res_n, _, res_rows) = fac_summary(&county.resources);
    let mut res_by_cat: HashMap<String, u64> = HashMap::new();
    for f in county.resources.iter().filter(|f| inside(f)) {
        *res_by_cat.entry(f.category.clone()).or_insert(0) += 1;
    }

    let bands: Vec<_> = (0..6)
        .map(|b| {
            json!({
                "lo_m": BANDS[b].0,
                "hi_m": if BANDS[b].1.is_infinite() { json!(null) } else { json!(BANDS[b].1) },
                "area_km2": round3(band_area[b] / 1e6),
                "address_points": if county.address_available { json!(band_addr[b]) } else { json!(null) },
                "population_est": band_pop[b].round() as i64,
                "households_est": band_hh[b].round() as i64,
                "loss_ratio_rep": round3(loss_ratio(curve, band_rep[b])),
            })
        })
        .collect();

    Ok(json!({
        "county": county.id,
        "shape_area_km2": round3(shape.area_m2 / 1e6),
        "flooded_area_km2": round3(flooded_area / 1e6),
        "sampling_step_m": round3(step_m),
        "address_available": county.address_available,
        "address_note": county.address_note,
        "address_points": if county.address_available { json!(addr_total) } else { json!(null) },
        "population_est": pop_total.round() as i64,
        "households_est": hh_total.round() as i64,
        "villages_affected": village_rows.len(),
        "villages": village_rows.into_iter().take(100).collect::<Vec<_>>(),
        "bands": bands,
        "shelters": {"count": shelter_n, "capacity": shelter_cap, "items": shelter_rows},
        "flood_shelters": {"count": fshelter_n, "capacity": fshelter_cap, "items": fshelter_rows},
        "resources": {"count": res_n, "by_category": res_by_cat, "items": res_rows},
        "loss": {
            "building_twd": if county.address_available { json!(addr_loss.round() as i64) } else { json!(null) },
            "per_capita_twd": pop_loss.round() as i64,
            "total_twd": if county.address_available { json!((addr_loss + pop_loss).round() as i64) } else { json!(null) },
            "unit_value_twd": req.loss.unit_value_twd,
            "per_capita_unit_twd": req.loss.per_capita_twd,
            "curve": curve,
            "note": "illustrative auxiliary estimate with adjustable parameters; not an official loss assessment",
            "note_zh": "示範性輔助估計，參數可調；非官方核定損失"
        },
        "method_note": "population is village-level area-weighted (grid sampling); address points are address locations, not households; bathtub is a static approximation, not a hydrodynamic model",
        "method_note_zh": "人口為村里級面積加權近似（格網取樣）；地址點為門牌位置、非戶數；bathtub 為靜態近似，非水理模式"
    }))
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

// ---------- HTTP handlers ----------

async fn health(State(app): State<Arc<App>>) -> impl IntoResponse {
    let c = &app.counties["taoyuan"];
    Json(json!({
        "status": "ok", "service": "taiwan-flood-impact",
        "version": env!("CARGO_PKG_VERSION"),
        "counties_loaded": app.counties.keys().collect::<Vec<_>>(),
        "taoyuan": {
            "villages": c.villages.len(),
            "population": c.villages.iter().map(|v| v.population).sum::<i64>(),
            "shelters": c.shelters.len(),
            "flood_shelters_located": c.flood_shelters.len(),
            "resources": c.resources.len(),
            "address_points": c.points.len(),
            "address_available": c.address_available
        }
    }))
}

async fn counties(State(app): State<Arc<App>>) -> impl IntoResponse {
    let mut list: Vec<_> = app
        .counties
        .values()
        .map(|c| {
            json!({"id": c.id, "name_zh": c.name_zh, "name_en": c.name_en,
                   "center": [c.center.0, c.center.1], "zoom": c.zoom,
                   "loaded": true, "address_available": c.address_available,
                   "villages": c.villages.len(), "shelters": c.shelters.len(),
                   "flood_shelters": c.flood_shelters.len(), "resources": c.resources.len(),
                   "address_points": c.points.len()})
        })
        .collect();
    // Architecture reserves other counties; honestly marked not loaded
    // until their data files are provided (see data/README.md).
    for (id, zh, en) in [
        ("new_taipei", "新北市", "New Taipei City"),
        ("taipei", "臺北市", "Taipei City"),
        ("hsinchu_county", "新竹縣", "Hsinchu County"),
        ("taichung", "臺中市", "Taichung City"),
        ("tainan", "臺南市", "Tainan City"),
        ("kaohsiung", "高雄市", "Kaohsiung City"),
    ] {
        list.push(json!({"id": id, "name_zh": zh, "name_en": en, "loaded": false,
                         "note": "data not loaded yet; architecture reserved",
                         "note_zh": "資料尚未載入；架構預留"}));
    }
    Json(json!({ "counties": list }))
}

async fn meta() -> impl IntoResponse {
    Json(json!({
        "sources": [
            {"name_zh": "經濟部水利署第三代淹水潛勢圖 WMS（10 情境）", "name_en": "WRA 3rd-generation flood-potential WMS (10 scenarios)",
             "url": "https://maps.wra.gov.tw/arcgis/services/WMS/GIC_WMS/MapServer/WMSServer",
             "key_required": false, "status": "connected",
             "note_zh": "2026-12-25 實測 GetMap 免金鑰回 200 image/png；防災整備用途，非即時淹水預報",
             "note_en": "Live-tested 2026-12-25: GetMap returns 200 image/png without a key; preparedness use only, not realtime forecasting"},
            {"name_zh": "桃園村里人口/門牌地址點/避難收容所/救災資源（本機資料檔）", "name_en": "Taoyuan village population / address points / shelters / rescue resources (local data files)",
             "key_required": false, "status": "loaded",
             "note_zh": "村里級人口（529 里）、地址點為門牌位置非戶數；地址 CSV 不入 repo，取得方式見 data/README.md",
             "note_en": "Village-level population (529 villages); address points are locations, not households; address CSV not in repo, see data/README.md"},
            {"name_zh": "水利署防災即時影像（tw.live/wra）", "name_en": "WRA disaster-prevention live cameras (tw.live/wra)",
             "url": "https://tw.live/wra/",
             "key_required": false, "status": "linked",
             "note_zh": "官方連結入口（各縣市河川、水門、滯洪池），新分頁開啟；本工具不嵌入、不代理串流，不假造座標或即時畫面",
             "note_en": "Official link entry (rivers, water gates and detention ponds across counties/cities), opened in a new tab; this tool embeds/proxies no stream and fabricates no coordinates or live imagery"},
            {"name_zh": "即時影像監視器（tw.live）", "name_en": "Live camera monitor (tw.live)",
             "url": "https://tw.live/",
             "key_required": false, "status": "linked",
             "note_zh": "官方連結入口，新分頁開啟；影像可用性與內容以來源網站為準，無影像或無法判讀不代表安全",
             "note_en": "Official link entry, opened in a new tab; availability and content are governed by the source site, and missing/unreadable imagery does not mean conditions are safe"},
            {"name_zh": "NCDR 平原區淹水預警（datahub）", "name_en": "NCDR plain-area flood warning (datahub)",
             "url": "https://datahub.ncdr.nat.gov.tw", "key_required": true, "status": "not_connected",
             "note_zh": "需申請 token，未串接，不假造預警資料", "note_en": "Requires an application token; not connected, no fabricated warnings"},
            {"name_zh": "CWA 定量降水預報/雨量（opendata.cwa.gov.tw）", "name_en": "CWA quantitative precipitation forecast / rainfall",
             "url": "https://opendata.cwa.gov.tw", "key_required": true, "status": "not_connected",
             "note_zh": "需授權碼（2026-12-25 實測無碼回 401），未串接、不硬寫金鑰", "note_en": "Requires an authorization code (live-tested 2026-12-25: 401 without); not connected, no hard-coded key"}
        ],
        "default_loss": LossParams::default(),
        "bands_m": BANDS.iter().map(|b| json!([b.0, if b.1.is_infinite() { json!(null) } else { json!(b.1) }])).collect::<Vec<_>>()
    }))
}

async fn examples() -> impl IntoResponse {
    Json(json!({"examples": [
        {"id": "city_hall_circle", "name_zh": "桃園市政府周邊圓形 1 km、均一深度 1 m",
         "name_en": "Circle 1 km around Taoyuan City Hall, uniform depth 1 m",
         "request": {"county": "taoyuan",
           "shape": {"kind": "circle", "center": [121.301, 24.993], "radius_m": 1000},
           "depth": {"kind": "uniform", "depth_m": 1.0}}},
        {"id": "zhongli_rectangle", "name_zh": "中壢市區矩形、均一深度 0.5 m",
         "name_en": "Zhongli urban rectangle, uniform depth 0.5 m",
         "request": {"county": "taoyuan",
           "shape": {"kind": "rectangle", "coords": [[121.21, 24.955], [121.24, 24.975]]},
           "depth": {"kind": "uniform", "depth_m": 0.5}}},
        {"id": "coast_bathtub", "name_zh": "新屋沿海 bathtub 情境（水位 3 m、地面 1 m、向內陸坡度 2 m/km）",
         "name_en": "Xinwu coast bathtub scenario (level 3 m, ground 1 m, inland slope 2 m/km)",
         "request": {"county": "taoyuan",
           "shape": {"kind": "circle", "center": [121.03, 24.97], "radius_m": 3000},
           "depth": {"kind": "bathtub", "water_level_m": 3.0, "ground_elev_m": 1.0,
                     "ground_slope_m_per_km": 2.0}}}
    ]}))
}

async fn api_impact(
    State(app): State<Arc<App>>,
    Json(req): Json<ImpactReq>,
) -> axum::response::Response {
    let Some(county) = app.counties.get(&req.county) else {
        return err(
            "county not loaded (only taoyuan data is bundled; architecture reserved for others)",
            "該縣市資料尚未載入（目前僅桃園市；架構預留其他縣市）",
        );
    };
    match compute_impact(county, &req) {
        Ok(v) => Json(v).into_response(),
        Err((en, zh)) => err(&en, &zh),
    }
}

fn geojson_response(body: String) -> axum::response::Response {
    ([(header::CONTENT_TYPE, "application/geo+json")], body).into_response()
}
async fn layer_villages(State(app): State<Arc<App>>) -> axum::response::Response {
    geojson_response(app.counties["taoyuan"].villages_geojson.clone())
}
async fn layer_shelters(State(app): State<Arc<App>>) -> axum::response::Response {
    geojson_response(app.counties["taoyuan"].shelters_geojson.clone())
}
async fn layer_flood_shelters(State(app): State<Arc<App>>) -> axum::response::Response {
    geojson_response(app.counties["taoyuan"].flood_shelters_geojson.clone())
}
async fn layer_resources(State(app): State<Arc<App>>) -> axum::response::Response {
    geojson_response(app.counties["taoyuan"].resources_geojson.clone())
}

// ---------- systemd socket activation + idle auto-exit ----------


// ---- Batch A flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
mod ai_flood;
mod flood_warning;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "本套尚未整合 PMTiles 單檔圖磚，明示 cannot_judge，不假造；既有圖層/格式維持原狀",
        "pmtiles_note_en": "PMTiles single-file tiles are not integrated in this package yet: declared cannot_judge, never fabricated; existing layers/formats unchanged",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}

#[tokio::main]
async fn main() {
    let app_state = Arc::new(load_app());
    let app = Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h))
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/health", get(health))
        .route("/api/counties", get(counties))
        .route("/api/meta", get(meta))
        .route("/api/examples", get(examples))
        .route("/api/impact", post(api_impact))
        .route("/api/flood-warning/score", post(flood_warning::api_warning))
        .route("/api/ai-flood/forecast", post(ai_flood::api_forecast))
        .route("/api/ai-flood/benchmark", get(ai_flood::api_benchmark))
        .route("/api/layers/villages.geojson", get(layer_villages))
        .route("/api/layers/shelters.geojson", get(layer_shelters))
        .route("/api/layers/flood-shelters.geojson", get(layer_flood_shelters))
        .route("/api/layers/resources.geojson", get(layer_resources))
        .with_state(app_state);
    let addr = service_core::bind_from_env(8907);
    println!("taiwan-flood-impact listening on http://{addr}");
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}

// ---------- Tests ----------
#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_county() -> County {
        // One square village 121.30-121.31E, 24.99-25.00N, pop 10000.
        let ring = vec![
            (121.30, 24.99),
            (121.31, 24.99),
            (121.31, 25.00),
            (121.30, 25.00),
            (121.30, 24.99),
        ];
        let village = Village {
            district: "測試區".into(),
            name: "測試里".into(),
            population: 10_000,
            households: 4_000,
            bbox: bbox_of(&ring),
            area_m2: ring_area_m2(&ring),
            ring,
        };
        // Address points on a 0.001-degree grid inside the village:
        // lon 121.3005..121.3095 (10), lat 24.9905..24.9995 (10) = 100.
        let mut points = Vec::new();
        for i in 0..10 {
            for j in 0..10 {
                let lon = 121.3005 + i as f64 * 0.001;
                let lat = 24.9905 + j as f64 * 0.001;
                points.push(((lon * 1e7).round() as i32, (lat * 1e7).round() as i32));
            }
        }
        points.sort_unstable_by_key(|p| (p.0.div_euclid(100_000), p.1.div_euclid(100_000)));
        let mut grid = HashMap::new();
        for (i, p) in points.iter().enumerate() {
            let e = grid
                .entry((p.0.div_euclid(100_000), p.1.div_euclid(100_000)))
                .or_insert((i as u32, i as u32));
            e.1 = i as u32 + 1;
        }
        County {
            id: "test".into(),
            name_zh: "測試市".into(),
            name_en: "Test".into(),
            center: (121.305, 24.995),
            zoom: 13,
            villages: vec![village],
            villages_geojson: String::new(),
            shelters: vec![Facility {
                name: "S1".into(),
                district: "測試區".into(),
                address: "".into(),
                capacity: 500,
                category: "".into(),
                pt: (121.305, 24.995),
            }],
            shelters_geojson: String::new(),
            flood_shelters: vec![],
            flood_shelters_geojson: String::new(),
            resources: vec![Facility {
                name: "F1".into(),
                district: "".into(),
                address: "".into(),
                capacity: 0,
                category: "fire".into(),
                pt: (121.302, 24.992),
            }],
            resources_geojson: String::new(),
            points,
            grid,
            address_available: true,
            address_note: String::new(),
        }
    }

    fn req(shape: Shape, depth: DepthModel) -> ImpactReq {
        ImpactReq {
            county: "test".into(),
            shape,
            depth,
            loss: LossParams::default(),
        }
    }

    #[test]
    fn loss_curve_interpolation() {
        let c = default_curve();
        assert_eq!(loss_ratio(&c, 0.0), 0.0);
        assert!((loss_ratio(&c, 0.5) - 0.15).abs() < 1e-9);
        // midpoint of 0.5..1.0 -> (0.15+0.30)/2
        assert!((loss_ratio(&c, 0.75) - 0.225).abs() < 1e-9);
        assert!((loss_ratio(&c, 10.0) - 0.80).abs() < 1e-9); // clamped
        assert_eq!(band_index(0.0), None);
        assert_eq!(band_index(0.3), Some(1));
        assert_eq!(band_index(3.0), Some(5));
    }

    #[test]
    fn uniform_rectangle_half_village() {
        let county = synthetic_county();
        // Western half of the village, depth 1.0 m (band 1.0-2.0).
        let r = req(
            Shape {
                kind: "rectangle".into(),
                coords: vec![(121.30, 24.99), (121.305, 25.00)],
                center: None,
                radius_m: None,
            },
            DepthModel {
                kind: "uniform".into(),
                depth_m: Some(1.0),
                water_level_m: None,
                ground_elev_m: None,
                ground_slope_m_per_km: None,
            },
        );
        let v = compute_impact(&county, &r).unwrap();
        // Address columns at lon <= 121.3045: 5 of 10 columns x 10 rows.
        assert_eq!(v["address_points"].as_u64().unwrap(), 50);
        assert_eq!(v["bands"][3]["address_points"].as_u64().unwrap(), 50);
        // Population ~half of 10000 (sampling tolerance 3%).
        let pop = v["population_est"].as_i64().unwrap();
        assert!((pop - 5000).abs() <= 150, "pop={pop}");
        // Building loss: 50 points * 1.5M * ratio(1.0)=0.30 -> 22.5M.
        assert_eq!(v["loss"]["building_twd"].as_i64().unwrap(), 22_500_000);
        // Shelter at centre lon 121.305 is on the boundary; resource inside.
        assert_eq!(v["resources"]["count"].as_u64().unwrap(), 1);
        assert_eq!(v["resources"]["by_category"]["fire"].as_u64().unwrap(), 1);
    }

    #[test]
    fn bathtub_depth_bands() {
        let county = synthetic_county();
        // Circle r=600 m at village centre; water 3 m, ground 1 m at
        // centre rising 4 m/km: depth(d) = 2 - 4*d_km, zero at 500 m.
        let r = req(
            Shape {
                kind: "circle".into(),
                coords: vec![],
                center: Some((121.305, 24.995)),
                radius_m: Some(600.0),
            },
            DepthModel {
                kind: "bathtub".into(),
                depth_m: None,
                water_level_m: Some(3.0),
                ground_elev_m: Some(1.0),
                ground_slope_m_per_km: Some(4.0),
            },
        );
        let shape = resolve_shape(&r.shape).unwrap();
        assert!((depth_at(&r.depth, &shape, (121.305, 24.995)) - 2.0).abs() < 1e-9);
        let v = compute_impact(&county, &r).unwrap();
        let flooded = v["flooded_area_km2"].as_f64().unwrap();
        // Flooded disc radius 500 m -> 0.785 km2 (sampling tolerance).
        assert!((flooded - 0.785).abs() < 0.06, "flooded={flooded}");
        // Centre band is 2.0-3.0 m? depth exactly 2 at centre point only;
        // most area in 1-2 and 0.5-1 bands; >3 band empty.
        assert_eq!(v["bands"][5]["area_km2"].as_f64().unwrap(), 0.0);
        assert!(v["bands"][3]["area_km2"].as_f64().unwrap() > 0.0);
        assert!(v["address_points"].as_u64().unwrap() > 0);
        assert!(v["loss"]["total_twd"].as_i64().unwrap() > 0);
    }

    #[test]
    fn polygon_and_validation() {
        let county = synthetic_county();
        let tri = req(
            Shape {
                kind: "polygon".into(),
                coords: vec![(121.30, 24.99), (121.31, 24.99), (121.30, 25.00)],
                center: None,
                radius_m: None,
            },
            DepthModel {
                kind: "uniform".into(),
                depth_m: Some(0.4),
                water_level_m: None,
                ground_elev_m: None,
                ground_slope_m_per_km: None,
            },
        );
        let v = compute_impact(&county, &tri).unwrap();
        let pop = v["population_est"].as_i64().unwrap();
        assert!((pop - 5000).abs() <= 250, "triangle pop={pop}");
        // Bad inputs rejected.
        let mut bad = tri.clone();
        bad.depth.depth_m = Some(0.0);
        assert!(compute_impact(&county, &bad).is_err());
        let mut bad2 = tri.clone();
        bad2.shape.coords = vec![(121.30, 24.99), (121.31, 24.99)];
        assert!(compute_impact(&county, &bad2).is_err());
        let mut bad3 = tri.clone();
        bad3.loss.curve = vec![[1.0, 0.3], [0.5, 0.15]];
        assert!(compute_impact(&county, &bad3).is_err());
        let mut bad4 = tri;
        bad4.depth = DepthModel {
            kind: "bathtub".into(),
            depth_m: None,
            water_level_m: Some(1.0),
            ground_elev_m: Some(2.0),
            ground_slope_m_per_km: Some(0.0),
        };
        assert!(compute_impact(&county, &bad4).is_err());
    }

    #[test]
    fn twd97_known_point() {
        // TWD97 (250000, 2768399) is on central meridian 121E near 25N.
        let (lon, lat) = twd97_to_wgs84(250_000.0, 2_765_779.0);
        assert!((lon - 121.0).abs() < 1e-6, "lon={lon}");
        assert!((lat - 25.0).abs() < 0.01, "lat={lat}");
    }
}
