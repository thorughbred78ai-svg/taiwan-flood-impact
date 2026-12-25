# MCP 調用說明 / MCP Invocation — taiwan-flood-impact

台灣洪水影響評估引擎 / Taiwan Flood Impact Assessment Engine · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8907`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_flood_impact_get_api_health` | GET `/api/health` | 健康檢查（含載入縣市與桃園統計） |
| `taiwan_flood_impact_get_api_counties` | GET `/api/counties` | 縣市清單與載入狀態 |
| `taiwan_flood_impact_get_api_meta` | GET `/api/meta` | 資料來源與串接狀態（含未串接的需金鑰來源） |
| `taiwan_flood_impact_get_api_examples` | GET `/api/examples` | 範例請求 |
| `taiwan_flood_impact_post_api_impact` | POST `/api/impact` | 影響評估計算（不存檔） |
| `taiwan_flood_impact_get_api_layers_villages_geojson` | GET `/api/layers/villages.geojson` | 桃園村里界圖層 |
| `taiwan_flood_impact_get_api_layers_shelters_geojson` | GET `/api/layers/shelters.geojson` | 收容所圖層 |
| `taiwan_flood_impact_get_api_layers_flood_shelters_geojson` | GET `/api/layers/flood-shelters.geojson` | 淹水收容圖層 |
| `taiwan_flood_impact_get_api_layers_resources_geojson` | GET `/api/layers/resources.geojson` | 資源點圖層 |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8907`；先以 `GET /api/health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV/GeoJSON，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 寫入型端點（POST/PUT）若有覆寫或持久化效果，wrapper 應標示為需確認操作，不要自動重試。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 設定範例 / Configuration example（通用 wrapper 概念示意，非本 repo 提供的程式）

```json
{
  "mcpServers": {
    "taiwan-flood-impact": {
      "command": "<your-http-to-mcp-wrapper>",
      "args": ["--base-url", "http://127.0.0.1:8907"],
      "env": {}
    }
  }
}
```

實際欄位依你使用的 MCP host / wrapper 文件為準；重點是 base URL 指向本機服務且不內嵌任何金鑰。

## 直接呼叫範例 / Direct call examples

```bash
curl http://127.0.0.1:8907/api/health
curl http://127.0.0.1:8907/api/meta
curl -X POST http://127.0.0.1:8907/api/impact -H 'content-type: application/json' \
  -d '{"county":"taoyuan","shape":{"kind":"circle","center":[121.301,24.993],"radius_m":1000},"depth":{"kind":"uniform","depth_m":1.0}}'
# bathtub: "depth":{"kind":"bathtub","water_level_m":3,"ground_elev_m":1,"ground_slope_m_per_km":2}
```

## 限制 / Limitations

- 淹水潛勢為防災整備用途，不作即時淹水預報宣稱；bathtub非水理模式，無連通性/排水/堤防/抽水效應。
- 人口村里級面積加權近似；地址點非戶數（含商業門牌）；損失參數為示範值，非官方核定。
- 目前僅桃園資料；其他縣市架構預留、未載入（county非taoyuan回錯誤）；地址點CSV不入repo（見data/README.md）。
- NCDR淹水預警（需token）、CWA預報（需授權碼）未串接；不假造即時資料。
- 僅綁127.0.0.1、無登入；對外提供服務前請自行加反向代理與存取控制。
