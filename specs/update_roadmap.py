#!/usr/bin/env python3
"""Rigenera grafici e statistiche di ROADMAP.md dallo stato reale dei documenti.

    python3 specs/update_roadmap.py

Fonti: le checkbox dei `tasks.md` delle change, lo stato dei test in TEST-MATRIX.md, la colonna Stato della
tabella in specs/tasks.md. Lo storico (rilevazioni e date di inizio/fine delle change) sta in progress.json.
Va eseguito a ogni checkbox chiusa e a ogni test segnato in matrice.
"""
import json
import re
from datetime import datetime, timedelta
from pathlib import Path

SPECS = Path(__file__).resolve().parent
ROADMAP = SPECS / "ROADMAP.md"
TASKS = SPECS / "tasks.md"
HISTORY = SPECS / "progress.json"
BEGIN, END = "<!-- grafici:inizio -->", "<!-- grafici:fine -->"
FMT = "%Y-%m-%dT%H:%M"
MAX_PAUSE = timedelta(minutes=30)  # un intervallo piu' lungo e' una pausa, non lavoro
MAX_POINTS = 14


def read_tests():
    tests, current = {}, None
    for line in (SPECS / "TEST-MATRIX.md").read_text().splitlines():
        if heading := re.match(r"## Change (\d{3})", line):
            current = tests.setdefault(heading[1], {"passa": 0, "scritto": 0, "da fare": 0})
        elif current is not None and (row := re.search(r"\| (passa|scritto|da fare) \|", line)):
            current[row[1]] += 1
    return tests


def read_changes(table):
    tests = read_tests()
    changes = []
    for line in table.splitlines():
        row = re.match(r"\| \[((\d{3})-[^\]]+)\]", line)
        if not row:
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        tasks = (SPECS / "changes" / row[1] / "tasks.md").read_text()
        steps = re.findall(r"^- \[([ x])\]", tasks, re.M)
        t = tests.get(row[2], {"passa": 0, "scritto": 0, "da fare": 0})
        changes.append({
            "id": row[2], "name": row[1], "deps": re.findall(r"\d{3}", cells[2]),
            "all": cells[2] == "tutte", "status": cells[-1],
            "steps": len(steps), "steps_done": steps.count("x"),
            "tests": sum(t.values()), "tests_done": t["passa"], "written": t["scritto"],
        })
    for c in changes:
        c["left"] = c["steps"] - c["steps_done"] + c["tests"] - c["tests_done"]
        c["total"] = c["steps"] + c["tests"]
        if c["all"]:
            c["deps"] = [o["id"] for o in changes if o is not c]
    return changes


def record(history, changes, now):
    stamp = now.strftime(FMT)
    left_tests = sum(c["tests"] - c["tests_done"] for c in changes)
    left_steps = sum(c["steps"] - c["steps_done"] for c in changes)
    points = history["points"]
    point = {"at": stamp, "tests": left_tests, "steps": left_steps}
    if points and points[-1]["at"] == stamp:
        points[-1] = point
    elif not points or (points[-1]["tests"], points[-1]["steps"]) != (left_tests, left_steps):
        points.append(point)
    for c in changes:
        dates = history["changes"].setdefault(c["id"], {})
        if c["status"] != "da fare":
            dates.setdefault("start", stamp)
        if c["status"] == "completata":
            dates.setdefault("end", stamp)
        else:
            dates.pop("end", None)


def active_minutes(points, now):
    times = [datetime.strptime(p["at"], FMT) for p in points] + [now]
    gaps = (min(b - a, MAX_PAUSE) for a, b in zip(times, times[1:]))
    return sum(gaps, timedelta()).total_seconds() / 60


def bar(done, total, width=20):
    filled = width if total == 0 else done * width // total
    return "█" * filled + "░" * (width - filled)


def percent(done, total):
    return 100 if total == 0 else done * 100 // total


def stats(changes):
    steps, steps_done = sum(c["steps"] for c in changes), sum(c["steps_done"] for c in changes)
    tests, tests_done = sum(c["tests"] for c in changes), sum(c["tests_done"] for c in changes)
    closed = sum(c["status"] == "completata" for c in changes)
    rows = [("Change completate", closed, len(changes)), ("Passi", steps_done, steps),
            ("Test che passano", tests_done, tests),
            ("**Totale (passi + test)**", steps_done + tests_done, steps + tests)]
    out = ["| | Fatto | Totale | | |", "|---|---:|---:|---|---:|"]
    out += [f"| {n} | {d} | {t} | `{bar(d, t)}` | {percent(d, t)}% |" for n, d, t in rows]
    written = sum(c["written"] for c in changes)
    out += ["", f"Test scritti ma non ancora eseguiti: {written}.", "",
            "| Change | Passi | Test | Avanzamento | | Stato |", "|---|---:|---:|---|---:|---|"]
    for c in changes:
        done = c["total"] - c["left"]
        out.append(f"| {c['name']} | {c['steps_done']}/{c['steps']} | {c['tests_done']}/{c['tests']} "
                   f"| `{bar(done, c['total'], 10)}` | {percent(done, c['total'])}% | {c['status']} |")
    return out


def burndown(points):
    if len(points) > MAX_POINTS:
        step = (len(points) - 1) / (MAX_POINTS - 1)
        points = [points[round(i * step)] for i in range(MAX_POINTS)]
    labels = ", ".join(f'"{p["at"][8:10]}/{p["at"][5:7]} {p["at"][11:]}"' for p in points)
    total = [p["tests"] + p["steps"] for p in points]
    # Con un solo punto la linea non si vede: si ripete la rilevazione
    if len(points) == 1:
        labels, total = f"{labels}, \"ora\"", total * 2
    return ["```mermaid", "xychart-beta", '    title "Lavoro residuo: passi + test"', f"    x-axis [{labels}]",
            f'    y-axis "Residuo" 0 --> {max(total)}', f"    bar {total}", f"    line {total}", "```"]


def gantt(changes, history, now):
    first = history["points"][0]
    done = first["tests"] + first["steps"] - sum(c["left"] for c in changes)
    minutes = active_minutes(history["points"], now)
    pace = max(minutes / done, 0.2) if done > 0 else 1.0
    out = ["```mermaid", "gantt", "    title Change nel tempo", "    dateFormat YYYY-MM-DDTHH:mm",
           "    axisFormat %d/%m %H:%M"]
    ends = {}
    for c in changes:
        dates = history["changes"][c["id"]]
        start = (datetime.strptime(dates["start"], FMT) if "start" in dates
                 else max([ends[d] for d in c["deps"] if d in ends], default=now))
        if "end" in dates:
            end, tag = datetime.strptime(dates["end"], FMT), "done, "
        else:
            end = max(start, now) + timedelta(minutes=c["left"] * pace)
            tag = {"in corso": "active, ", "bloccata": "crit, "}.get(c["status"], "")
        end = max(end, start + timedelta(minutes=1))
        ends[c["id"]] = end
        out += [f"    section {c['id']}",
                f"    {c['name'][4:]} :{tag}c{c['id']}, {start.strftime(FMT)}, {end.strftime(FMT)}"]
    return out + ["```"], pace


def main():
    now = datetime.now().replace(second=0, microsecond=0)
    text = ROADMAP.read_text()
    changes = read_changes(TASKS.read_text())
    history = json.loads(HISTORY.read_text()) if HISTORY.exists() else {"points": [], "changes": {}}
    record(history, changes, now)
    chart, pace = gantt(changes, history, now)
    block = [BEGIN, "", f"_Generato da `specs/update_roadmap.py` il {now:%d/%m/%Y alle %H:%M}. Non modificare a mano._",
             "", "## Statistiche", "", *stats(changes), "", "## Burndown", "", *burndown(history["points"]), "",
             "## Gantt", "", *chart, "",
             "Le barre future sono una **proiezione** al ritmo "
             f"misurato finora ({pace:.1f} minuti per passo o test, pause escluse), non una scadenza.", "", END]
    generated = "\n".join(block)
    text = text[:text.index(BEGIN)] + generated + text[text.index(END) + len(END):]
    ROADMAP.write_text(text)
    HISTORY.write_text(json.dumps(history, indent=1) + "\n")
    done = sum(c["total"] - c["left"] for c in changes)
    print(f"{percent(done, sum(c['total'] for c in changes))}% - {done} su {sum(c['total'] for c in changes)}")


if __name__ == "__main__":
    main()
