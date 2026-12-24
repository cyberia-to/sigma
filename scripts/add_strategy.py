#!/usr/bin/env python3
"""Add a strategy to the rows of one or more tokens, through the running service.

    python3 scripts/add_strategy.py <strategy> <TOKEN> [TOKEN ...] [--url http://localhost:7777]

Every row of a named token gets the strategy after the ones it has; a row that
carries it already is left alone. Nothing is written past the service.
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
if len(args) < 2:
    sys.exit(__doc__)
NAME, TOKENS = args[0].strip().lower(), [t.upper() for t in args[1:]]


def call(path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(URL + path, data=data, headers={"content-type": "application/json"})
    with urllib.request.urlopen(req, timeout=10) as res:
        return json.load(res)


for token in TOKENS:
    state = call("/api/state?q=" + urllib.parse.quote(f"token={token.lower()}"))
    if not state["rows"]:
        print(f"{token}: no such row")
        continue
    for row in state["rows"]:
        if NAME in [s.lower() for s in row["strategies"]]:
            print(f"{row['source']} {token}: has {NAME} already — {', '.join(row['strategies'])}")
            continue
        strategy = ", ".join(row["strategies"] + [NAME])
        call("/api/op", {"op": "edit", "rev": state["rev"], "i": row["i"], "strategy": strategy})
        print(f"{row['source']} {token}: {strategy}")
