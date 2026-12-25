# API 說明 / API Reference — taiwan-flood-impact

台灣洪水影響評估引擎 / Taiwan Flood Impact Assessment Engine · Creator: HHHuang · MIT

Base URL: `http://127.0.0.1:8907`（僅綁 127.0.0.1、無登入、無需 Authorization header；個別端點的金鑰需求見下表與限制）

給定淹水範圍（圓/矩形/多邊形）與水深模式（均勻水深或bathtub），估算受影響地址點、村里人口、收容/資源與深度-損失金額（目前僅桃園資料）。Flood extent + depth model -> affected address points, village population, shelters/resources and depth-damage loss estimate (Taoyuan data bundled).

## 啟動 / Run

```bash
cargo run --release   # http://127.0.0.1:8907
curl http://127.0.0.1:8907/api/health
```

環境變數 / Environment: `IDLE_TIMEOUT_SECS`（預設600，0停用）、`DATA_DIR`（預設`data`，桃園村里/收容/資源/地址點資料）；**port寫死8907，無PORT環境變數**。注意：port寫死8907，無PORT環境變數。

## 端點 / Endpoints

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI | - | HTML |
| GET | `/api/health` | 健康檢查（含載入縣市與桃園統計） | - | JSON {status,service,version,counties_loaded,taoyuan{...}} |
| GET | `/api/counties` | 縣市清單與載入狀態 | - | JSON {counties[{id,name_zh,name_en,center,zoom,loaded,...}]} |
| GET | `/api/meta` | 資料來源與串接狀態（含未串接的需金鑰來源） | - | JSON {sources[{name_zh,name_en,url,key_required,status,note_zh}]} |
| GET | `/api/examples` | 範例請求 | - | JSON {examples[{id,name_zh,name_en,request}]} |
| POST | `/api/impact` | 影響評估計算（不存檔） | {county?="taoyuan",shape:{kind:circle|rectangle|polygon,center?[lon,lat],radius_m?,coords?[[lon,lat]...]},depth:{kind:uniform|bathtub,depth_m?,water_level_m?,ground_elev_m?,ground_slope_m_per_km?},loss?{unit_value_twd,per_capita_twd,curve[[depth,ratio]...]}} | JSON 影響結果（面積、受影響地址點/人口分帶、村里、收容/資源、損失估計） |
| GET | `/api/layers/villages.geojson` | 桃園村里界圖層 | - | GeoJSON |
| GET | `/api/layers/shelters.geojson` | 收容所圖層 | - | GeoJSON |
| GET | `/api/layers/flood-shelters.geojson` | 淹水收容圖層 | - | GeoJSON |
| GET | `/api/layers/resources.geojson` | 資源點圖層 | - | GeoJSON |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8907/api/health
curl http://127.0.0.1:8907/api/meta
curl -X POST http://127.0.0.1:8907/api/impact -H 'content-type: application/json' \
  -d '{"county":"taoyuan","shape":{"kind":"circle","center":[121.301,24.993],"radius_m":1000},"depth":{"kind":"uniform","depth_m":1.0}}'
# bathtub: "depth":{"kind":"bathtub","water_level_m":3,"ground_elev_m":1,"ground_slope_m_per_km":2}
```

## 輸入輸出 / Input & output

座標一律[lon,lat]（WGS84），且須在台灣範圍（lon 119-123、lat 21-26.5）；polygon需3-2000頂點、circle半徑10-50000m、rectangle給兩對角點。loss省略時用示範預設（unit_value_twd=1500000、per_capita_twd=50000、預設深度-損失曲線）。錯誤回400 JSON {error,error_zh}。

## 錯誤處理 / Errors

參數不合法時回 4xx 與 JSON 錯誤訊息（部分端點為中英雙語 `{error,error_zh}`）；上游資料抓取失敗時，具快取的端點回舊快取並標示 `stale`，無快取時回 502 類錯誤。Agent 應把錯誤原文與狀態碼回報使用者，不要以猜測值替代。On error, report the status code and message verbatim; do not substitute guessed values.

## 限制與安全 / Limitations & safety

- 淹水潛勢為防災整備用途，不作即時淹水預報宣稱；bathtub非水理模式，無連通性/排水/堤防/抽水效應。
- 人口村里級面積加權近似；地址點非戶數（含商業門牌）；損失參數為示範值，非官方核定。
- 目前僅桃園資料；其他縣市架構預留、未載入（county非taoyuan回錯誤）；地址點CSV不入repo（見data/README.md）。
- NCDR淹水預警（需token）、CWA預報（需授權碼）未串接；不假造即時資料。
- 僅綁127.0.0.1、無登入；對外提供服務前請自行加反向代理與存取控制。

- 僅綁127.0.0.1、免金鑰、計算不連外（圖層為本機資料）。NCDR/CWA需金鑰來源未串接，Agent不得宣稱有即時預警資料；損失金額須註明示範參數。
- 金鑰/token 不得寫入 repo 或文件；範例一律佔位符。Never write keys/tokens into the repo or docs.
