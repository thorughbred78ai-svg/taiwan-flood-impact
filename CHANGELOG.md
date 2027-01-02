# Changelog

All notable changes to taiwan-flood-impact are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]

- Homepage entry card for recently added API features (synthetic editable example, bilingual, cannot_judge labelled).
- Transparent flood-warning heuristic score and route depth check (not official warning).
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased

## [1.3.0](https://github.com/thorughbred78ai-svg/taiwan-flood-impact/releases/tag/v1.3.0) - 2027-01-02

### Added

- add homepage entry card for new feature API
- flood warning score and route depth status
- flagship-parity revamp (Primer/Linear day-night theme, i18n6 partial, local AI status gate, evidence labelling)
- live-camera official-link panel (tw.live/wra + tw.live) v1.2.0
- *(map)* MapLibre GL JS vector-tile map replaces Leaflet (v1.1.0)

### Fixed

- six-language UI switching (hh-i18n-v2)
- dark mode text/background contrast (hh-dark-fix-v2)
- graceful bind failure exit + PORT/BIND_ADDR override (v1.1.1)

### Other

- AI flood forecasting module: original GRU rainfall-runoff concept, impact API, benchmark
- hh-spec-v5 personal-data + VPN access (hh-pii-v1/hh-vpn-v1)
- add demo guide, refresh screenshot and docs entry
- adopt hh-spec-v3 verification gate and qwen3.5:0.8b default
- adopt hh-spec-v2 unified spec (international standards, deploy check)
- add offline behaviour section
- AI handoff/governance batch (AGENTS, llms.txt, templates, Scorecard/SBOM)
- Adopt service-core shared crate (v0.1.0)
- disable Renovate, keep Dependabot
- add Renovate, justfile, typos/taplo lint CI
- add Dependabot, Ubuntu/Windows CI matrix, RustSec audit, release-plz
- English hero (pain point, screenshot, one-line install)
- SBOM, cargo audit, cosign signing (security trust 2+3)
- add SECURITY, reproducible build, privacy (bilingual)
- Add Telegram query and push example
- Add SKILL.md, docs/API.md and mcp/README.md for AI agents
- Add related-projects links to README
- Add bilingual feature_request.md issue template
- Add bilingual bug_report.md issue template
- Taiwan flood impact assessment engine v1.0.0 (Taiwan Water Open Series)
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.

- docs: demo/screenshot/docs entry strengthening (DEMO guide, refreshed screenshot).
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
