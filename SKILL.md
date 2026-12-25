---
name: taiwan-flood-impact
description: "給定淹水範圍（圓/矩形/多邊形）與水深模式（均勻水深或bathtub），估算受影響地址點、村里人口、收容/資源與深度-損失金額（目前僅桃園資料）。Flood extent + depth model -> affected address points, village population, shelters/resources and depth-damage loss estimate (Taoyuan data bundled). 使用者給淹水範圍與水深，要估受影響人口/地址點/收容資源/損失，或查桃園村里、收容所、資源圖層時。Use for flood impact estimation and Taoyuan shelter/resource layers."
---

# 台灣洪水影響評估引擎（taiwan-flood-impact）

**Taiwan Flood Impact Assessment Engine** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-flood-impact

## 用途與觸發時機 / Purpose & when to use

給定淹水範圍（圓/矩形/多邊形）與水深模式（均勻水深或bathtub），估算受影響地址點、村里人口、收容/資源與深度-損失金額（目前僅桃園資料）。Flood extent + depth model -> affected address points, village population, shelters/resources and depth-damage loss estimate (Taoyuan data bundled).

觸發：使用者給淹水範圍與水深，要估受影響人口/地址點/收容資源/損失，或查桃園村里、收容所、資源圖層時。Use for flood impact estimation and Taoyuan shelter/resource layers.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-flood-impact.git
cd taiwan-flood-impact
cargo run --release   # http://127.0.0.1:8907（binary名稱 taiwan-flood-impact）
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行（若該 repo 有 release）
curl http://127.0.0.1:8907/api/health   # 先確認服務已啟動
```

環境變數 / Environment: `IDLE_TIMEOUT_SECS`（預設600，0停用）、`DATA_DIR`（預設`data`，桃園村里/收容/資源/地址點資料）；**port寫死8907，無PORT環境變數**。注意：port寫死8907，無PORT環境變數。
另有 `systemd/` socket activation 單位（127.0.0.1:8907、閒置600秒自動停）可供本機常駐喚醒。

服務僅綁 `127.0.0.1:8907`、無登入、無需 Authorization header。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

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

## 輸入輸出 / Input & output notes

座標一律[lon,lat]（WGS84），且須在台灣範圍（lon 119-123、lat 21-26.5）；polygon需3-2000頂點、circle半徑10-50000m、rectangle給兩對角點。loss省略時用示範預設（unit_value_twd=1500000、per_capita_twd=50000、預設深度-損失曲線）。錯誤回400 JSON {error,error_zh}。

## 限制 / Limitations

- 淹水潛勢為防災整備用途，不作即時淹水預報宣稱；bathtub非水理模式，無連通性/排水/堤防/抽水效應。
- 人口村里級面積加權近似；地址點非戶數（含商業門牌）；損失參數為示範值，非官方核定。
- 目前僅桃園資料；其他縣市架構預留、未載入（county非taoyuan回錯誤）；地址點CSV不入repo（見data/README.md）。
- NCDR淹水預警（需token）、CWA預報（需授權碼）未串接；不假造即時資料。
- 僅綁127.0.0.1、無登入；對外提供服務前請自行加反向代理與存取控制。

## 安全 / Safety

僅綁127.0.0.1、免金鑰、計算不連外（圖層為本機資料）。NCDR/CWA需金鑰來源未串接，Agent不得宣稱有即時預警資料；損失金額須註明示範參數。

- 不要把任何金鑰/token 寫入本檔、README、程式碼或 commit；需要金鑰時用環境變數或單次請求帶入，範例一律佔位符。Never commit keys/tokens; use environment variables or per-request fields with placeholders in docs.
- 本工具為輔助參考，AI 產出須經使用者專業判斷，不得作為行政處分/正式判定之唯一依據。AI output requires professional human judgment and must not be the sole basis for official decisions.

## 雙語摘要 / Bilingual summary

- 繁體中文：台灣洪水影響評估引擎，本機 Rust axum 服務（`http://127.0.0.1:8907`），端點與限制如上表；先健康檢查、再呼叫、結果附限制說明。
- English: Taiwan Flood Impact Assessment Engine, a local Rust axum service at `http://127.0.0.1:8907`. Health-check first, call the endpoints above, and report results together with the stated limitations.
