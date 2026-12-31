# Taiwan Flood Impact — From flood extent to loss estimate

> **Pain point:** Flood maps alone do not quantify impact. This engine turns drawn or GeoJSON flood extent plus depth into affected addresses, population, shelters and depth-damage loss.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-flood-impact && cd taiwan-flood-impact && cargo run --release → http://127.0.0.1:8907`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣洪水影響評估引擎（taiwan-flood-impact）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-flood-impact)](https://github.com/thorughbred78ai-svg/taiwan-flood-impact/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/) [![Taiwan Water Open Series](https://img.shields.io/badge/Taiwan%20Water-Open%20Series-0d6e9f)](https://github.com/thorughbred78ai-svg/taiwan-flood-impact)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-flood-impact.git && cd taiwan-flood-impact && cargo run --release`，然後開啟 <http://127.0.0.1:8907>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-flood-impact/releases)（需在 repo 根目錄執行，讀取 `data/`；或設 `DATA_DIR`）。

創作者：HHHuang。授權：MIT（見 LICENSE）。台灣水資源開放系列（Taiwan Water Open Series）成員。由桃園災害影響評估平台（taoyuan-impact）抽出的通用引擎。

> **防災整備與規劃輔助，非即時預報、非官方核定。** 淹水潛勢圖為定量降雨情境模擬，僅供防災整備參考，不作即時淹水預報宣稱；bathtub 為靜態水位近似（無流動演算、連通性、排水與堤防效應），**非水理模式**；損失為深度-損失曲線的示範性輔助估計，參數公開可調，**非官方核定損失**，不取代專業技師評估。NCDR 平原區淹水預警需申請 token、CWA 需授權碼，均**未串接、不假造、不硬寫金鑰**。

Rust axum 單一服務（綁 `127.0.0.1:8907`，前端內嵌 binary、免金鑰），通用洪水影響評估：

- **淹水範圍輸入**：地圖繪製多邊形/矩形/圓形，或匯入 GeoJSON Polygon；範例情境一鍵套用
- **深度模式**：均一深度情境（0.3/0.5/1/2/3 m 快捷）或簡化 bathtub（水位高程 −（中心地面高程 + 向外坡度×距離），誠實標示非水理模式）
- **影響統計**：淹水面積、受影響地址點、人口/戶數（村里級面積加權、格網取樣）、受影響村里清單、範圍內避難收容所與水災避難據點（數量/收容容量）、救災資源（消防/警察/醫院/社福/水門分類）
- **深度分帶**：0–0.3、0.3–0.5、0.5–1、1–2、2–3、>3 m 六帶的面積/地址點/人口/戶數，附長條圖
- **深度-損失曲線**：曲線點與單位價值（每地址點、人均）公開可調，曲線圖即時重繪；預設為示範參數
- **淹水潛勢 WMS**：經濟部水利署第三代淹水潛勢圖 10 情境（6/12/24 小時 × 150–650 mm），免金鑰串接，含深度圖例與透明度
- **縣市可切換架構**：先桃園資料（529 里、人口 2,359,150、避難所 405、水災避難據點 292 已定位、救災資源 814、地址點約 111 萬本機載入）；其他縣市列於選單並誠實標示「資料尚未載入（架構預留）」
- **圖層**：村里界/避難所/水災避難據點/救災資源、OSM 與 NLSC 電子地圖底圖切換
- **即時影像（官方連結）**：圖層勾選可切換即時影像面板，內含[水利署防災即時影像 tw.live/wra](https://tw.live/wra/)（各縣市河川、水門、滯洪池）與[即時影像監視器 tw.live](https://tw.live/)兩個官方連結入口（新分頁開啟、標示來源）；本工具不嵌入、不代理串流，不假造座標或即時畫面，影像可用性與內容以來源網站為準
- **匯出**：結果 CSV / JSON（含請求參數，可重現）
- **雙語介面**：繁體中文 / English 即時切換（字典式 i18n、localStorage `taiwan-flood-impact-lang`、動態內容翻譯）

## 資料來源實測（2026-12-25）

| 來源 | 結果 | 金鑰 |
|---|---|---|
| 水利署淹水潛勢 WMS `maps.wra.gov.tw/.../WMSServer` GetMap（flood_350mm_24hr） | 200 `image/png`，已串接 | 免金鑰 |
| NLSC 電子地圖 WMTS、OpenStreetMap 圖磚 | 200，已串接為底圖 | 免金鑰 |
| 桃園村里人口/避難所/資源（本機 `data/`，公開資料衍生） | 已載入（見 `data/README.md`） | — |
| 桃園門牌地址點 CSV（約 111 萬點，91 MB） | 本機載入、不入 repo；缺檔時地址點標示未載入 | — |
| 水利署防災即時影像 [tw.live/wra](https://tw.live/wra/)、即時影像監視器 [tw.live](https://tw.live/) | 2026-12-27 實測 200；僅官方連結入口（新分頁），不嵌入/代理串流、不假造座標或畫面 | 免金鑰 |
| NCDR datahub 平原區淹水預警 | 入口 200；資料需申請 token，**未串接** | 需 token |
| CWA opendata API（無授權碼實測） | 401，**未串接**、不硬寫金鑰 | 需授權碼 |

## 方法說明

地址點以格網索引逐點做範圍與深度判定（精確計數）；人口/戶數以自適應格網取樣（目標 ≤12 萬格、最小步距 10 m）估計各村里淹水面積比後面積加權——村里級近似，里內人口分布不均時有誤差；最小統計區無批次下載，故以村里級為限。地址點為門牌位置（含商業門牌）、**非戶數**。建物損失逐地址點以實際深度查曲線加總；人均損失以分帶代表深度估計。座標投影採局部等距近似，面積為近似值。

## API

```bash
curl http://127.0.0.1:8907/api/health
curl http://127.0.0.1:8907/api/counties
curl http://127.0.0.1:8907/api/meta        # 資料來源與串接狀態
curl http://127.0.0.1:8907/api/examples
curl -X POST http://127.0.0.1:8907/api/impact -H 'content-type: application/json' \
  -d '{"county":"taoyuan",
       "shape":{"kind":"circle","center":[121.301,24.993],"radius_m":1000},
       "depth":{"kind":"uniform","depth_m":1.0},
       "loss":{"unit_value_twd":1500000,"per_capita_twd":50000,
               "curve":[[0,0],[0.3,0.08],[0.5,0.15],[1,0.3],[2,0.5],[3,0.65],[5,0.8]]}}'
# bathtub： "depth":{"kind":"bathtub","water_level_m":3,"ground_elev_m":1,"ground_slope_m_per_km":2}
# shape 亦可 rectangle（coords 兩對角點）/ polygon（coords 頂點陣列）
```

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/status`、`/counties`、`/examples`、`/impact`、`/sources` 指令查詢與資料狀態變更訂閱推播。token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## 建置與執行

```bash
cargo build --release
./target/release/taiwan-flood-impact   # 於 repo 根目錄執行（讀 data/），或 DATA_DIR=/path/to/data
# 開啟 http://127.0.0.1:8907
cargo test   # 影響計算已知案例：半里矩形地址點/人口/損失、bathtub 分帶面積、損失曲線內插、輸入驗證、TWD97 轉換
```

## systemd socket activation（閒置自動停）

程式支援 systemd socket activation（無額外依賴）：`taiwan-flood-impact.socket` 常駐監聽 `127.0.0.1:8907`，第一個連線才喚醒 service（fd 3 傳入 listening socket）；閒置超過 `IDLE_TIMEOUT_SECS` 秒（unit 預設 600，設 0 停用）自行 exit 0，下次連線再喚醒。直接執行 binary 則照常自行 bind。unit 範例在 [`systemd/`](systemd/)（路徑為作者機器佈局，複製後請改 ExecStart / WorkingDirectory）：

```bash
cp systemd/taiwan-flood-impact.service systemd/taiwan-flood-impact.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now taiwan-flood-impact.service   # service 不要 enable
systemctl --user enable --now taiwan-flood-impact.socket     # 只 enable socket
curl http://127.0.0.1:8907/                                  # 首次連線喚醒
```

## 記憶體分配器

全域分配器採 [mimalloc](https://github.com/microsoft/mimalloc)（feature `mimalloc`，預設啟用）；`cargo build --release --no-default-features` 可改回系統分配器。小型服務建議 `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0` 降低閒置 RSS（unit 範例已設定）。

## 授權紅線（設計參考）

SFINCS（Deltares）、LISFLOOD-FP、Delft3D、TELEMAC 為 GPL 授權，HEC-RAS / HEC-FIA（USACE）為免費非開源：本專案**只借鑑功能設計與介面概念，不複製任何程式碼**，方法（點在多邊形內、面積加權、深度-損失曲線內插、bathtub 靜態近似）皆為教科書級通用方法自行實作，以維持 MIT 授權乾淨。

## 台灣水資源開放系列

| 工具 | 說明 | 埠 |
|---|---|---|
| [taoyuan-impact](https://github.com/thorughbred78ai-svg/taoyuan-impact) | 桃園災害影響評估平台 | 8888 |
| [storm-sewer-analyzer](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer) | 雨水下水道分析 | 8899 |
| [river-smart-platform](https://github.com/thorughbred78ai-svg/river-smart-platform) | 河川智慧平台 | 8900 |
| [taiwan-water-data](https://github.com/thorughbred78ai-svg/taiwan-water-data) | 台灣即時水情 API 整合 SDK | 8901 |
| [taiwan-idf](https://github.com/thorughbred78ai-svg/taiwan-idf) | 台灣降雨頻率 / IDF 工具 | 8902 |
| [taiwan-water-quality](https://github.com/thorughbred78ai-svg/taiwan-water-quality) | 台灣水質指標 RPI / CTSI 計算 | 8903 |
| [taiwan-1d-hydraulics](https://github.com/thorughbred78ai-svg/taiwan-1d-hydraulics) | 台灣一維水理檢核 | 8904 |
| [taiwan-outflow-check](https://github.com/thorughbred78ai-svg/taiwan-outflow-check) | 抽水站 / 滯洪池出流管制檢核 | 8905 |
| [taiwan-water-use](https://github.com/thorughbred78ai-svg/taiwan-water-use) | 水權 / 用水量統計視覺化 | 8906 |
| [taiwan-flood-impact](https://github.com/thorughbred78ai-svg/taiwan-flood-impact) | 台灣洪水影響評估引擎（本工具） | 8907 |
| [taiwan-groundwater](https://github.com/thorughbred78ai-svg/taiwan-groundwater) | 地下水 / 地層下陷分析 | 8908 |

## 限制

- 淹水潛勢為防災整備用途，不作即時淹水預報宣稱；bathtub 非水理模式，無連通性/排水/堤防/抽水效應
- 人口村里級面積加權近似；地址點非戶數（含商業門牌）；損失參數為示範值，非官方核定
- 目前僅桃園資料；其他縣市架構預留、未載入；地址點 CSV 不入 repo（見 `data/README.md`）
- NCDR 淹水預警（需 token）、CWA 預報（需授權碼）未串接；不假造即時資料
- 即時影像僅官方連結入口（tw.live/wra、tw.live），無內嵌串流與攝影機座標；無影像或無法判讀不代表安全
- 僅綁 127.0.0.1、無登入；對外提供服務前請自行加反向代理與存取控制

---

## English

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-flood-impact)](https://github.com/thorughbred78ai-svg/taiwan-flood-impact/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/) [![Taiwan Water Open Series](https://img.shields.io/badge/Taiwan%20Water-Open%20Series-0d6e9f)](https://github.com/thorughbred78ai-svg/taiwan-flood-impact)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-flood-impact.git && cd taiwan-flood-impact && cargo run --release`, then open <http://127.0.0.1:8907>. Prebuilt binaries (Linux x86_64) are on [Releases](https://github.com/thorughbred78ai-svg/taiwan-flood-impact/releases) (run from the repo root so `data/` is found, or set `DATA_DIR`).

Creator: HHHuang. License: MIT (see LICENSE). A member of the Taiwan Water Open Series; a generic engine generalised from the Taoyuan disaster-impact platform (taoyuan-impact).

> **Preparedness and planning aid; not a realtime forecast or official assessment.** Flood-potential layers are fixed-rainfall scenario simulations for preparedness only and are not realtime flood forecasts; the bathtub model is a static water-level approximation (no flow routing, connectivity, drainage or levee effects) and is **not a hydrodynamic model**; loss figures are illustrative depth-damage estimates with public, adjustable parameters, **not official loss assessments**, and do not replace professional evaluation. NCDR plain-area flood warnings require an application token and CWA requires an authorization code; neither is connected, no data is fabricated, and no key is hard-coded.

A single Rust axum service (bound to `127.0.0.1:8907`, front end embedded in the binary, no API key) for generic flood-impact assessment:

- **Flood extent input**: draw a polygon / rectangle / circle on the map, or import a GeoJSON polygon; one-click example scenarios
- **Depth models**: uniform depth scenario (0.3/0.5/1/2/3 m presets) or a simplified bathtub model (water level minus centre ground elevation and outward slope), honestly labelled as not a hydrodynamic model
- **Impact statistics**: flooded area, affected address points, population / households (village-level area weighting by grid sampling), affected-village list, shelters and flood shelters inside the extent (count and capacity), rescue resources by category (fire / police / hospital / welfare / water gates)
- **Depth bands**: 0-0.3, 0.3-0.5, 0.5-1, 1-2, 2-3, >3 m with area / address points / population / households per band, plus a bar chart
- **Depth-damage curve**: curve points and unit values (per address point, per capita) are public and adjustable with a live curve chart; defaults are illustrative
- **Flood-potential WMS**: WRA 3rd-generation flood-potential map, 10 scenarios (6/12/24 h x 150-650 mm), connected without a key, with depth legend and opacity
- **County-switchable architecture**: Taoyuan data first (529 villages, population 2,359,150, 405 shelters, 292 located flood shelters, 814 rescue resources, ~1.11M address points loaded locally); other counties appear in the selector honestly marked "data not loaded yet (architecture reserved)"
- **Layers**: villages / shelters / flood shelters / rescue resources; OSM and NLSC e-Map basemaps
- **Live cameras (official links)**: a layer checkbox toggles the live-camera panel with two official link entries - [WRA disaster-prevention live cameras tw.live/wra](https://tw.live/wra/) (rivers, water gates and detention ponds across counties/cities) and [Live camera monitor tw.live](https://tw.live/) - opened in a new tab with sources labelled. This tool embeds and proxies no stream and fabricates no coordinates or live imagery; availability and content are governed by the source sites
- **Export**: result CSV / JSON including the request parameters for reproducibility
- **Bilingual UI**: instant Traditional Chinese / English switching (dictionary i18n, localStorage `taiwan-flood-impact-lang`, dynamic-content translation)

## Data sources, live-tested 2026-12-25

| Source | Result | Key |
|---|---|---|
| WRA flood-potential WMS `maps.wra.gov.tw/.../WMSServer` GetMap (flood_350mm_24hr) | 200 `image/png`, connected | none |
| NLSC e-Map WMTS, OpenStreetMap tiles | 200, connected as basemaps | none |
| Taoyuan villages/shelters/resources (local `data/`, derived from public open data) | loaded (see `data/README.md`) | - |
| Taoyuan address-point CSV (~1.11M points, 91 MB) | loaded locally, not in repo; without it address counts are marked unavailable | - |
| WRA disaster-prevention live cameras [tw.live/wra](https://tw.live/wra/), Live camera monitor [tw.live](https://tw.live/) | live-tested 2026-12-27: 200; official link entries only (new tab), no embedded/proxied stream, no fabricated coordinates or imagery | none |
| NCDR datahub plain-area flood warning | portal 200; data requires a token, **not connected** | token |
| CWA opendata API (tested without a code) | 401, **not connected**, no hard-coded key | authorization code |

## Method notes

Address points are tested exactly (grid index, per-point extent and depth); population / households use adaptive grid sampling (target <=120k cells, minimum 10 m step) to estimate each village's flooded fraction, then area-weighting - a village-level approximation that errs where population is unevenly distributed inside a village; small-area statistics have no bulk download, so village level is the limit. Address points are address locations (including commercial), **not households**. Building loss sums the curve ratio at each point's actual depth; per-capita loss uses band representative depths. Areas use a local equirectangular approximation.

## API

See the Chinese section above for curl examples: `GET /api/health`, `GET /api/counties`, `GET /api/meta` (sources and connection status), `GET /api/examples`, `POST /api/impact`. `shape.kind` is `circle` (center + radius_m), `rectangle` (two corner coords) or `polygon` (vertex coords); `depth.kind` is `uniform` (depth_m) or `bathtub` (water_level_m, ground_elev_m, ground_slope_m_per_km); `loss` carries unit values and the depth-damage curve.

## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/status`, `/counties`, `/examples`, `/impact`, `/sources` queries plus data-status change subscription pushes. Token via environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

## Build and run

```bash
cargo build --release
./target/release/taiwan-flood-impact   # run from repo root (reads data/), or set DATA_DIR
# Open http://127.0.0.1:8907
cargo test   # known cases: half-village rectangle counts/population/loss, bathtub band area, curve interpolation, validation, TWD97 conversion
```

## systemd socket activation (idle auto-exit)

The program supports systemd socket activation with no extra dependencies: `taiwan-flood-impact.socket` listens on `127.0.0.1:8907` and wakes the service on the first connection (listening socket passed as fd 3); after idling longer than `IDLE_TIMEOUT_SECS` (600 in the example unit; 0 disables) it exits with code 0 and is woken again by the next connection. Running the binary directly binds as usual. Example units are in [`systemd/`](systemd/) (paths reflect the author's machine; adjust ExecStart / WorkingDirectory after copying). Enable only the socket, not the service.

## Memory allocator

The global allocator is [mimalloc](https://github.com/microsoft/mimalloc) (feature `mimalloc`, enabled by default); `cargo build --release --no-default-features` falls back to the system allocator. For small services, `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0` reduces idle RSS (already set in the example unit).

## Licensing boundary (design references)

SFINCS (Deltares), LISFLOOD-FP, Delft3D and TELEMAC are GPL-licensed; HEC-RAS / HEC-FIA (USACE) are freeware, not open source. This project **borrows only functional design and interface concepts and copies no code**; the methods (point-in-polygon, area weighting, depth-damage interpolation, static bathtub approximation) are textbook techniques implemented from scratch, keeping the MIT license clean.

## Taiwan Water Open Series

| Tool | Description | Port |
|---|---|---|
| [taoyuan-impact](https://github.com/thorughbred78ai-svg/taoyuan-impact) | Taoyuan disaster impact platform | 8888 |
| [storm-sewer-analyzer](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer) | Storm sewer analysis | 8899 |
| [river-smart-platform](https://github.com/thorughbred78ai-svg/river-smart-platform) | River smart platform | 8900 |
| [taiwan-water-data](https://github.com/thorughbred78ai-svg/taiwan-water-data) | Taiwan realtime water data API SDK | 8901 |
| [taiwan-idf](https://github.com/thorughbred78ai-svg/taiwan-idf) | Taiwan rainfall frequency / IDF tool | 8902 |
| [taiwan-water-quality](https://github.com/thorughbred78ai-svg/taiwan-water-quality) | Taiwan water quality RPI / CTSI calculator | 8903 |
| [taiwan-1d-hydraulics](https://github.com/thorughbred78ai-svg/taiwan-1d-hydraulics) | Taiwan 1D open-channel hydraulics checker | 8904 |
| [taiwan-outflow-check](https://github.com/thorughbred78ai-svg/taiwan-outflow-check) | Detention / pump-station outflow checker | 8905 |
| [taiwan-water-use](https://github.com/thorughbred78ai-svg/taiwan-water-use) | Water rights / water-use statistics | 8906 |
| [taiwan-flood-impact](https://github.com/thorughbred78ai-svg/taiwan-flood-impact) | Taiwan flood impact assessment engine (this tool) | 8907 |
| [taiwan-groundwater](https://github.com/thorughbred78ai-svg/taiwan-groundwater) | Groundwater / land-subsidence analysis | 8908 |

## Limitations

- Flood potential is for preparedness only, not realtime forecasting; bathtub is not a hydrodynamic model (no connectivity, drainage, levee or pumping effects)
- Population is a village-level area-weighted approximation; address points are not households (commercial addresses included); loss parameters are illustrative, not official
- Taoyuan data only for now; other counties are architecture-reserved and not loaded; the address CSV is not in the repo (see `data/README.md`)
- NCDR flood warnings (token) and CWA forecasts (authorization code) are not connected; no realtime data is fabricated
- Live cameras are official link entries only (tw.live/wra, tw.live) with no embedded stream or camera coordinates; missing or unreadable imagery does not mean conditions are safe
- Binds 127.0.0.1 only with no login; add a reverse proxy and access control before exposing it

<!-- related-projects -->
## AI Agent / Skill / MCP

AI Agent 使用說明見 [SKILL.md](SKILL.md)（用途、觸發時機、端點表、curl 範例、限制與安全）；完整 API 說明見 [docs/API.md](docs/API.md)；MCP 調用方式（本 repo 未內建 MCP server，以 HTTP 呼叫或通用 wrapper 映射）見 [mcp/README.md](mcp/README.md)。服務本機位址 `http://127.0.0.1:8907`，呼叫前先 `curl http://127.0.0.1:8907/api/health`。

For AI agents: see [SKILL.md](SKILL.md), [docs/API.md](docs/API.md), and [mcp/README.md](mcp/README.md) (no built-in MCP server; call the local HTTP API at `http://127.0.0.1:8907` or map it with a generic wrapper).

## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## 地圖引擎 / Map engine

- 繁體中文：互動地圖使用 MapLibre GL JS 4.7.1 與 OpenFreeMap 向量圖磚（OpenStreetMap 資料）；NLSC 臺灣通用電子地圖與 WMS 疊圖仍可切換。縮放、拖曳、popup 與搜尋行為維持不變；無資料或無法判讀時不標示安全。
- English: Interactive maps use MapLibre GL JS 4.7.1 with OpenFreeMap vector tiles (OpenStreetMap data); NLSC e-Map raster and WMS overlays remain switchable. Zoom, pan, popups and search are preserved; missing or cannot-judge data is never shown as safe.

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務可離線啟動，但前端 CDN 資源與地圖圖磚需連網，離線時地圖可能空白、部分前端功能不可用；上游即時資料亦需連線至官方來源，斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service starts offline, but CDN assets and map tiles need connectivity, so offline the map may be blank and some front-end features unavailable; upstream realtime data also requires reaching the official sources, and when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套為 GIS 相關，PMTiles 單檔圖磚尚未整合，明示 cannot_judge 不假造，既有圖層維持原狀。
- 離線行為：本機服務（127.0.0.1:8907）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 存在，但為改版前擷取、本批未重拍，日夜主題外觀以實機為準（缺口如實）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。

## Demo / 示範

- [Demo guide / 示範文件](docs/DEMO.md) — local trial, screenshot, honest hosted-demo status. 本機試用、截圖與託管 demo 誠實狀態。
