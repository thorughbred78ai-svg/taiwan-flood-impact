# Data files / 資料檔

Bundled in this repo (Taoyuan, derived from public open data via the sister
`taoyuan-impact` project; facility phone numbers and personal data removed):

| File | Content |
|---|---|
| `villages_taoyuan.geojson` | 529 village boundaries (simplified ~15 m) with village-level population / households (total population 2,359,150) |
| `shelters_taoyuan.geojson` | 405 shelters with capacity |
| `flood_shelters_taoyuan.geojson` | 292 located flood shelters (of 295 listed; 3 could not be located and are omitted) |
| `resources_taoyuan.geojson` | 814 rescue-resource points (fire 50, police 94, hospital/health 34, welfare 606, water gates 30) |

Not in this repo (large, git-ignored):

| File | Content |
|---|---|
| `address_taoyuan.csv` | ~1.11M address points; last two columns are TWD97 (EPSG:3826) x,y. Without it the engine still estimates population/shelters/resources and honestly reports address-point counts as unavailable. Obtain a county address-point dataset from data.gov.tw / the county open-data portal, save it as `data/address_taoyuan.csv` with TWD97 coordinates in the last two columns, and restart. |

County-switching convention: files are named `<kind>_<county>.geojson`
(`villages_`, `shelters_`, `flood_shelters_`, `resources_`, `address_*.csv`).
Only Taoyuan data is bundled in v1.0.0; other counties are listed in the UI
as "data not loaded yet (architecture reserved)" rather than faked.

本 repo 內含桃園村里界/人口、避難收容所、水災避難據點與救災資源（公開資料衍生，已移除電話與個人資料）；門牌地址點 CSV 體積大、不入 repo，取得方式如上。缺地址檔時人口/避難估計仍可運作，地址點數誠實標示未載入。其他縣市架構預留、資料未載入，不假造。
