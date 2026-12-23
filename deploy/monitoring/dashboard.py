#!/usr/bin/env python3
"""Writes mathclass-dashboard.json (cycle 44). Usage: python3 dashboard.py [prometheus datasource uid]"""
import json, pathlib, sys

DS = {"type": "prometheus", "uid": sys.argv[1] if len(sys.argv) > 1 else "afr79wlr61e68e"}
BLUE, ORANGE, AQUA = "#338ced", "#e76624", "#00a888"
GOOD, WARN, BAD, INK = "#0aac23", "#fbb315", "#dc3c3d", "text"
J = '{job="mathclass"}'
panels = []


def panel(kind, title, desc, x, y, w, h, targets, defaults, options, overrides=()):
    panels.append({
        "id": len(panels) + 1, "type": kind, "title": title, "description": desc, "datasource": DS,
        "gridPos": {"x": x, "y": y, "w": w, "h": h},
        "targets": [{"datasource": DS, "refId": chr(65 + i), "expr": e, "legendFormat": l, **extra}
                    for i, (e, l, extra) in enumerate(targets)],
        "fieldConfig": {"defaults": defaults, "overrides": list(overrides)}, "options": options})


def row(title, y):
    panels.append({"id": len(panels) + 1, "type": "row", "title": title, "collapsed": False, "panels": [],
                   "gridPos": {"x": 0, "y": y, "w": 24, "h": 1}})


def stat(title, desc, x, y, expr, unit="short", steps=None, mappings=None, w=4, text="value", legend="", decimals=None):
    d = {"unit": unit, "color": {"mode": "thresholds"},
         "thresholds": {"mode": "absolute", "steps": steps or [{"color": INK, "value": None}]}}
    if mappings:
        d["mappings"] = mappings
    if decimals is not None:
        d["decimals"] = decimals
    panel("stat", title, desc, x, y, w, 4, [(expr, legend, {"instant": True})], d,
          {"reduceOptions": {"calcs": ["lastNotNull"]}, "colorMode": "value", "graphMode": "none", "textMode": text})


def lines(title, desc, x, y, series, unit="short", w=12, minimum=0, decimals=None):
    d = {"unit": unit, "min": minimum, "color": {"mode": "fixed", "fixedColor": series[0][2]},
         "custom": {"drawStyle": "line", "lineWidth": 2, "fillOpacity": 10 if len(series) == 1 else 0,
                    "showPoints": "never", "spanNulls": 180000}}
    if decimals is not None:
        d["decimals"] = decimals
    over = [{"matcher": {"id": "byName", "options": l},
             "properties": [{"id": "color", "value": {"mode": "fixed", "fixedColor": c}}]} for _, l, c in series]
    panel("timeseries", title, desc, x, y, w, 8, [(e, l, {}) for e, l, _ in series], d,
          {"legend": {"showLegend": len(series) > 1, "displayMode": "list", "placement": "bottom"},
           "tooltip": {"mode": "multi"}}, over)


def steps(*s):
    return [{"color": c, "value": v} for c, v in s]


UPDOWN = [{"type": "value", "options": {"0": {"text": "✗ Down", "color": BAD}, "1": {"text": "✓ Up", "color": GOOD}}}]

row("Is it working?", 0)
stat("Server", "The MathClass server answers.", 0, 1, f"up{J}", mappings=UPDOWN)
stat("Database", "The server can read its database.", 4, 1, f"mathclass_db_up{J}", mappings=UPDOWN)
stat("Server errors, last 24 h", "Requests that failed because of us (5xx). Should be 0.", 8, 1,
     'round(increase(mathclass_http_responses_total{job="mathclass",class="5xx"}[24h]))',
     steps=steps((GOOD, None), (BAD, 1)), decimals=0)
stat("Slow requests answer in", "95 of every 100 requests in the last hour were faster than this.", 12, 1,
     'histogram_quantile(0.95, sum by (le) (rate(mathclass_http_request_duration_seconds_bucket{job="mathclass"}[1h])))',
     "s", steps((GOOD, None), (WARN, 0.5), (BAD, 1)))
stat("Running for", "Time since the last restart or release.", 16, 1, f"time() - process_start_time_seconds{J}", "s", decimals=0)
stat("Version", "The released version.", 20, 1, f"mathclass_build_info{J}", text="name", legend="{{version}}")

row("Players (totals only, no personal data)", 5)
stat("Active today", "Players who earned XP in the last 24 hours.", 0, 6, 'mathclass_players_active{job="mathclass",period="day"}')
stat("Active this week", "In the last 7 days.", 4, 6, 'mathclass_players_active{job="mathclass",period="week"}')
stat("Active this month", "In the last 30 days.", 8, 6, 'mathclass_players_active{job="mathclass",period="month"}')
stat("Accounts", "All accounts.", 12, 6, f"mathclass_users{J}")
stat("New accounts, last 24 h", "", 16, 6, f"mathclass_signups_24h{J}")
stat("Suggestions waiting", "Player suggestions not reviewed yet.", 20, 6, 'mathclass_suggestions{job="mathclass",status="pending"}',
     steps=steps((INK, None), (WARN, 1)))
lines("Active players", "Players who earned XP in the last day, 7 days and 30 days.", 0, 10,
      [(f'mathclass_players_active{{job="mathclass",period="{p}"}}', l, c)
       for p, l, c in (("day", "Day", BLUE), ("week", "7 days", ORANGE), ("month", "30 days", AQUA))], decimals=0)
panel("bargauge", "Plays finished in the last 24 h", "By mode. A duel counts once per player.", 12, 10, 12, 8,
      [(f'mathclass_plays_24h{{job="mathclass",mode="{m}"}}', l, {"instant": True}) for m, l in
       (("practice", "Practice"), ("mistakes", "Mistakes"), ("offline", "Offline"), ("daily", "Daily"), ("exam", "Exams"), ("duel", "Duels"))],
      {"unit": "short", "min": 0, "decimals": 0, "color": {"mode": "fixed", "fixedColor": BLUE}},
      {"orientation": "horizontal", "displayMode": "basic", "showUnfilled": False, "valueMode": "text",
       "reduceOptions": {"calcs": ["lastNotNull"]}})

row("Traffic and speed", 18)
lines("Requests per minute", "Requests to the server. Refused = wrong password, locked level… (4xx). Failed = our errors (5xx).", 0, 19,
      [(f'60 * rate(mathclass_http_responses_total{{job="mathclass",class="{k}"}}[$__rate_interval])', l, c)
       for k, l, c in (("2xx", "OK", BLUE), ("4xx", "Refused", WARN), ("5xx", "Failed", BAD))])
q = 'histogram_quantile({}, sum by (le) (rate(mathclass_http_request_duration_seconds_bucket{{job="mathclass"}}[$__rate_interval])))'
lines("Response time", "Typical = half of the requests are faster. Slow = 95 of every 100 are faster.", 12, 19,
      [(q.format("0.5"), "Typical", BLUE), (q.format("0.95"), "Slow", ORANGE)], "s")
D = '{job="mathclass"}[$__range]'
panel("table", "Slowest addresses", "In the time range above. Average time to answer.", 0, 27, 12, 9,
      [(f"topk(15, sum by (route) (increase(mathclass_http_request_duration_seconds_sum{D})) / (sum by (route) (increase(mathclass_http_request_duration_seconds_count{D})) > 0))",
        "", {"instant": True, "format": "table"})],
      {"custom": {"align": "auto"}},
      {"showHeader": True, "sortBy": [{"displayName": "Average", "desc": True}]},
      [{"matcher": {"id": "byName", "options": "Value"}, "properties": [{"id": "displayName", "value": "Average"}, {"id": "unit", "value": "s"}, {"id": "custom.width", "value": 120}]},
       {"matcher": {"id": "byName", "options": "route"}, "properties": [{"id": "displayName", "value": "Address"}]},
       {"matcher": {"id": "byName", "options": "Time"}, "properties": [{"id": "custom.hidden", "value": True}]}])
panel("table", "Server errors since the last restart", "Which address failed (5xx). Empty is good.", 12, 27, 12, 9,
      [('sum by (route, status) (mathclass_http_requests_total{job="mathclass",status=~"5.."})', "", {"instant": True, "format": "table"})],
      {"custom": {"align": "auto"}, "noValue": "No errors"}, {"showHeader": True},
      [{"matcher": {"id": "byName", "options": "Value"}, "properties": [{"id": "displayName", "value": "Times"}]},
       {"matcher": {"id": "byName", "options": "route"}, "properties": [{"id": "displayName", "value": "Address"}]},
       {"matcher": {"id": "byName", "options": "status"}, "properties": [{"id": "displayName", "value": "Status"}]},
       {"matcher": {"id": "byName", "options": "Time"}, "properties": [{"id": "custom.hidden", "value": True}]}])

row("Resources", 36)
lines("Memory of the server", "", 0, 37, [(f"process_resident_memory_bytes{J}", "Memory", BLUE)], "bytes", w=8)
lines("Size of the database", "", 8, 37, [(f"mathclass_db_size_bytes{J}", "Size", BLUE)], "bytes", w=8)
lines("Database connections", "The server opens 10 at most.", 16, 37, [(f"mathclass_db_connections{J}", "Connections", BLUE)], w=8, decimals=0)

out = {"uid": "mathclass", "title": "MathClass", "tags": ["mathclass"], "timezone": "browser", "refresh": "1m",
       "schemaVersion": 39, "time": {"from": "now-24h", "to": "now"}, "editable": True, "panels": panels,
       "description": "Totals only: no player names or personal data."}
path = pathlib.Path(__file__).with_name("mathclass-dashboard.json")
path.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n")
print(path, len(panels), "panels")
