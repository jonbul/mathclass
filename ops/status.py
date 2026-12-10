#!/usr/bin/env python3
"""Manager helper: update the JSON files the /claude page reads.

  ops/status.py state <planning|developing|testing|fixing|deploying|idle|paused> [--cycle N]
  ops/status.py task "<title>" "<description>" <branch>      # sets current_task (started now)
  ops/status.py task-clear
  ops/status.py agent <manager|frontend|backend|tester> <working|waiting|idle> "<task>"
  ops/status.py history "<title>" "<summary>" <branch> <commit> <qa_rounds>
  ops/status.py plan-add <id> "<title>" "<description>" <high|medium|low>
  ops/status.py plan-add <id> "<title>" "<description>" <prio> idea   # tentative idea, not a fixed plan
  ops/status.py plan-set <id> <idea|planned|in_progress|done>  (done: stamps done_at/cycle/commit from the latest history entry, so run history first)
  ops/status.py plan-move <id> <before-id>   # roadmap order = file order
  ops/status.py stop-requested      # exit 0 if stop requested, 1 otherwise
  ops/status.py show

State dir: $CLAUDE_STATE_DIR or <repo>/.state/claude
"""
import json, os, sys, datetime, pathlib, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
DIR = pathlib.Path(os.environ.get("CLAUDE_STATE_DIR", ROOT / ".state" / "claude"))
AGENTS = ("manager", "frontend", "backend", "tester")


def now():
    return datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0).isoformat()


def load(name, default):
    try:
        return json.loads((DIR / name).read_text())
    except Exception:
        return default


def save(name, data):
    DIR.mkdir(parents=True, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=DIR)
    with os.fdopen(fd, "w") as f:
        json.dump(data, f, indent=2, ensure_ascii=False)
    os.chmod(tmp, 0o664)
    os.replace(tmp, DIR / name)


def status():
    s = load("status.json", {})
    s.setdefault("state", "idle")
    s.setdefault("cycle", 0)
    s.setdefault("current_task", None)
    s.setdefault("agents", {})
    for a in AGENTS:
        s["agents"].setdefault(a, {"state": "idle", "task": "", "updated_at": now()})
    return s


def main(a):
    if not a:
        print(__doc__); return 2
    cmd = a[0]
    if cmd == "state":
        s = status(); s["state"] = a[1]
        if "--cycle" in a:
            s["cycle"] = int(a[a.index("--cycle") + 1])
        s["updated_at"] = now(); save("status.json", s)
    elif cmd == "task":
        s = status()
        s["current_task"] = {"title": a[1], "description": a[2], "branch": a[3], "started_at": now()}
        s["updated_at"] = now(); save("status.json", s)
    elif cmd == "task-clear":
        s = status(); s["current_task"] = None; s["updated_at"] = now(); save("status.json", s)
    elif cmd == "agent":
        s = status()
        s["agents"][a[1]] = {"state": a[2], "task": a[3] if len(a) > 3 else "", "updated_at": now()}
        s["updated_at"] = now(); save("status.json", s)
    elif cmd == "history":
        h = load("history.json", [])
        h.insert(0, {"cycle": status()["cycle"], "title": a[1], "summary": a[2], "branch": a[3],
                     "commit": a[4], "merged_at": now(), "qa_rounds": int(a[5])})
        save("history.json", h)
    elif cmd == "plan-add":
        p = [x for x in load("plans.json", []) if x["id"] != a[1]]
        p.append({"id": a[1], "title": a[2], "description": a[3], "priority": a[4], "status": a[5] if len(a) > 5 else "planned"})
        save("plans.json", p)
    elif cmd == "plan-set":
        p = load("plans.json", [])
        for x in p:
            if x["id"] == a[1]:
                x["status"] = a[2]
                if a[2] == "done":
                    # deployment date + cycle + release commit, shown in the /claude Roadmap "Done" list
                    h = load("history.json", [])
                    last = max(h, key=lambda r: r.get("merged_at", "")) if h else {}
                    x["done_at"] = last.get("merged_at") or now()
                    if last.get("cycle") is not None:
                        x["cycle"] = last["cycle"]
                    if last.get("commit"):
                        x["commit"] = last["commit"]
        save("plans.json", p)
    elif cmd == "plan-move":
        p = load("plans.json", [])
        item = next(x for x in p if x["id"] == a[1]); p.remove(item)
        j = next(k for k, x in enumerate(p) if x["id"] == a[2]); p.insert(j, item)
        save("plans.json", p)
    elif cmd == "stop-requested":
        return 0 if load("control.json", {}).get("stop_requested") else 1
    elif cmd == "show":
        for n in ("status.json", "control.json", "plans.json", "history.json"):
            print(f"--- {n}\n{json.dumps(load(n, None), indent=2, ensure_ascii=False)}")
    else:
        print(__doc__); return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
