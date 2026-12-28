#!/usr/bin/env python3
"""Aggiorna TEST-MATRIX.md dall'output reale di `cargo test`.

    cd src/backend && cargo test 2>&1 | python3 ../../specs/sync_tests.py

Un test Java corrisponde al test Rust con lo stesso nome nel modulo indicato da test_modules.json
({classe Java: [binario, modulo]}; piu' coppie separate per una classe divisa tra binari).
I test non presenti nell'output conservano lo stato precedente. Alla fine elenca i test falliti,
i test Java senza corrispondente e quelli Rust in piu'.
"""
import json
import re
import sys
from pathlib import Path

SPECS = Path(__file__).resolve().parent
MATRIX = SPECS / "TEST-MATRIX.md"


def read_results(lines):
    results, binary = {}, None
    for line in lines:
        if running := re.search(r"Running (?:unittests )?(\S+\.rs)", line):
            path = running[1]
            binary = "lib" if path == "src/lib.rs" else Path(path).parent.name
        elif test := re.match(r"test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)", line):
            results[(binary, test[1])] = test[2]
    return results


def locations(mapping):
    return [mapping] if mapping and isinstance(mapping[0], str) else mapping or []


def find(results, places, name, used):
    for binary, module in places:
        for (b, path), outcome in results.items():
            # Classi @Nested diverse possono avere test omonimi: ognuno si abbina una volta sola
            if (b == binary and (b, path) not in used and path.startswith(module + "::")
                    and path.rsplit("::", 1)[-1] == name):
                return b, path, outcome
    return None


def main():
    results = read_results(sys.stdin)
    modules = json.loads((SPECS / "test_modules.json").read_text())
    seen_binaries = {binary for binary, _ in results}
    out, places, used, failed, missing = [], None, set(), [], []
    for line in MATRIX.read_text().splitlines():
        if heading := re.match(r"### `(.+)\.java`", line):
            places = locations(modules.get(heading[1]))
            java_class = heading[1].rsplit("/", 1)[-1]
        elif line.startswith("### "):
            places = None
        elif places and (row := re.match(r"\| `(\w+)` \|(.*)\|(.*)\|(.*)\|$", line)):
            hit = find(results, places, row[1], used)
            if hit:
                binary, path, outcome = hit
                used.add((binary, path))
                state = "passa" if outcome == "ok" else "scritto"
                line = f"| `{row[1]}` | `{binary}::{path.rsplit('::', 1)[0]}` | {state} |{row[4]}|"
                if outcome != "ok":
                    failed.append(f"{java_class}.{row[1]}")
            elif seen_binaries >= {b for b, _ in places}:
                missing.append(f"{java_class}.{row[1]}")
        out.append(line)
    MATRIX.write_text("\n".join(out) + "\n")
    extra = sorted(f"{b}::{p}" for b, p in results if (b, p) not in used)
    print(f"{len(used)} test Java riconosciuti, {len(failed)} falliti, {len(missing)} mancanti, {len(extra)} in piu'")
    for title, names in (("Falliti", failed), ("Mancanti", missing), ("In piu'", extra)):
        for name in names:
            print(f"  {title}: {name}")


if __name__ == "__main__":
    main()
