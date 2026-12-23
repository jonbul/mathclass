# Monitoring (cycle 44)

`backend/src/metrics.rs` serves Prometheus metrics on `METRICS_ADDR` (port 9100 in the container).
The port is not published and nginx does not know it: only containers on the `<project>_metrics`
Docker network reach it. Totals only: no names, ids, addresses or IPs.

The server's existing Prometheus and Grafana (outside this repo) use it like this:

- Prometheus also joins the external network `mathclass-release_metrics` and has a `mathclass` job
  with target `mathclass-release-api-1:9100`.
- Grafana loads dashboards from files: `deploy/monitoring/grafana-provider.yml` goes in
  `/etc/grafana/provisioning/dashboards`, `mathclass-dashboard.json` in `/etc/grafana/dashboards`.

To change the dashboard edit `deploy/monitoring/dashboard.py`, run it and copy the JSON again; Grafana
picks it up in 30 s. It cannot be edited from Grafana's page.
