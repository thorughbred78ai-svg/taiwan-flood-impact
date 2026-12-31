# Flood-warning heuristic

`POST /api/flood-warning/score`: transparent weighted score from caller-supplied 1h/24h rain, river-level and discharge ratios, plus route-segment depth status. Concept after international MIT flood dashboards; no code/data copied. Not an official warning; missing inputs listed, empty input is `cannot_judge`, never safe. NCDR token/CWA key still required for official live feeds.
