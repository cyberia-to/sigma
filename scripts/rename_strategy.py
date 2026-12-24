#!/usr/bin/env python3
"""Rename a strategy on every row that carries it, through the running service.

    python3 scripts/rename_strategy.py <old> <new> [--url http://localhost:7777]

A row keeps its other strategies and their order; a row that already carries
the new name beside the old one ends with the new name once.
"""
import json
import sys
import urllib.parse
import urllib.request

args = sys.argv[1:]
URL = "http://localhost:7777"
if "--url" in args:
    at = args.index("--url")
    URL = args[at + 1].rstrip("/")
    del args[at:at + 2]
if len(args) != 2:
    sys.exit(__doc__)
OLD, NEW = (a.strip().lower() for a in args)


def call(path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(URL + path, data=data, headers={"content-type": "application/json"})
    with urllib.request.urlopen(req, timeout=10) as res:
        return json.load(res)


state = call("/api/state?q=" + urllib.parse.quote(f"strategy={OLD}"))
if not state["rows"]:
    sys.exit(f"no row carries {OLD}")
for row in state["rows"]:
    renamed = []
    for name in row["strategies"]:
        name = NEW if name.lower() == OLD else name
        if name not in renamed:
            renamed.append(name)
    call("/api/op", {"op": "edit", "rev": state["rev"], "i": row["i"], "strategy": ", ".join(renamed)})
    print(f"{row['source']} {row['token']}: {', '.join(row['strategies'])} -> {', '.join(renamed)}")
