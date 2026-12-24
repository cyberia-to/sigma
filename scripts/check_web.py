#!/usr/bin/env python3
"""Exercise a running `sigma serve` over HTTP: every operation, the guard, the file.

    python3 scripts/check_web.py http://localhost:7778 /tmp/sigma-test/neurons.csv

Run it against a COPY of the positions file: it adds, edits, moves and deletes
rows. It leaves the copy as it found it and prints one line per check.
"""
import csv
import os
import re
import json
import sys
import urllib.error
import urllib.parse
import urllib.request

BASE = sys.argv[1].rstrip("/")
CSV = sys.argv[2]
failed = []


def call(path, body=None, headers=None):
    req = urllib.request.Request(BASE + path, headers=headers or {})
    if body is not None:
        req.data = json.dumps(body).encode()
        req.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(req, timeout=10) as r:
            return r.status, r.read().decode()
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode()


def state(q="", liq="", unit=""):
    code, text = call("/api/state?" + urllib.parse.urlencode({"q": q, "liq": liq, "unit": unit}))
    assert code == 200, (code, text)
    return json.loads(text)


def op(**body):
    body.setdefault("rev", state()["rev"])
    code, text = call("/api/op", body)
    return code, json.loads(text)


def check(name, ok, detail=""):
    print(("ok   " if ok else "FAIL ") + name + (f" — {detail}" if detail and not ok else ""))
    if not ok:
        failed.append(name)


def rows():
    with open(CSV, newline="") as f:
        return list(csv.reader(f))


before = open(CSV).read()
s0 = state()
n = s0["total"]

# -- reading
check("state has every row", s0["count"] == n == len(rows()) - 1)
check("text filter narrows", 0 < state(q="eth")["count"] < n)
check("field filter is exact", all(r["token"] == "ETH" for r in state(q="token=eth")["rows"]))
liquid, illiquid = state(liq="liquid")["count"], state(liq="illiquid")["count"]
check("liquid + illiquid = all", liquid + illiquid == n, f"{liquid}+{illiquid} vs {n}")
# -- the charts: shares for the rings, the history for the line
check("the tokens share out the whole", abs(sum(r["share"] for r in s0["by_token"]) - 100) < 1, str(sum(r["share"] for r in s0["by_token"])))
code, text = call("/api/history")
points = json.loads(text)["points"] if code == 200 else None
check("the history answers with points of time, usd, eth, btc", code == 200 and all(len(p) == 4 for p in points), str(code))
check("the history runs oldest first", points == sorted(points, key=lambda p: p[0]))
check("filtered rows keep their file index", sorted(r["i"] for r in state(q="token=eth")["rows"]) ==
      sorted(r["i"] for r in s0["rows"] if r["token"] == "ETH"))
check("every file index is given once", sorted(r["i"] for r in s0["rows"]) == list(range(n)))
shown = [float(r["val"].replace("$", "").replace(",", "")) for r in s0["rows"]]
check("rows stand by valuation, largest first", shown == sorted(shown, reverse=True), str(shown[:6]))
zeros = [r["i"] for r in s0["rows"] if r["val"] == "$0.00"]
check("rows of one valuation keep the file's order", zeros == sorted(zeros), str(zeros[:8]))

# -- the history of a filter, and the keys
top = s0["rows"][0]
code, text = call("/api/history?" + urllib.parse.urlencode({"q": "token=" + top["token"].lower()}))
part = json.loads(text)["points"] if code == 200 else []
check("a filter has its own history, never above the whole", code == 200 and len(part) >= 1
      and all(len(p) == 4 for p in part) and part[-1][1] <= points[-1][1] + 0.01, "%s %s" % (code, part[-1:]))
code, text = call("/api/history?" + urllib.parse.urlencode({"q": "zzzz-nothing"}))
check("a filter that shows nothing has no history", code == 200 and json.loads(text)["points"] == [])
code, text = call("/api/sources")
keys = json.loads(text) if code == 200 else {}
check("the keys answer, the largest first", code == 200 and keys["sources"]
      and [k["share"] for k in keys["sources"]] == sorted((k["share"] for k in keys["sources"]), reverse=True))
check("every position lies on one key", sum(k["count"] for k in keys["sources"]) == n == keys["positions"])
check("the shares of the keys make the whole", abs(sum(k["share"] for k in keys["sources"]) - 100) < 0.1)
check("the liquidity of a key makes the key", all(abs(sum(l["share"] for l in k["liquidity"]) - 100) < 0.1
                                                   for k in keys["sources"] if k["share"] > 0))
for path in ("/source", "/source/" + urllib.parse.quote(top["source"]), "/source.js"):
    code, text = call(path)
    check("GET %s" % path, code == 200 and "sources" in text, str(code))

# -- one unit of worth at a time
check("dollars when no unit is asked", s0["unit"] == "usd" and s0["worth"].startswith("$") and s0["worth"] == s0["worth_in"]["usd"])
for unit in ("btc", "eth"):
    su = state(unit=unit)
    check("%s: the worth, the rows and the panels are in it" % unit,
          su["unit"] == unit and su["worth"].endswith(unit.upper()) and su["worth"] == s0["worth_in"][unit]
          and not any("$" in r["val"] for r in su["rows"])
          and not any("$" in a["val"] + a["price"] for a in su["by_token"]), su["worth"])
    check("%s: the order of the rows is the same" % unit, [r["i"] for r in su["rows"]] == [r["i"] for r in s0["rows"]])
check("a row has a valuation; the price and its age are of the token",
      not any(k in s0["rows"][0] for k in ("price", "age", "price_eth", "price_usd", "val_eth", "val_usd"))
      and all("price" in a and "age" in a and "stale" in a for a in s0["by_token"]))

# -- the guard
check("foreign Host refused", call("/api/state", headers={"Host": "evil.example"})[0] == 403)
check("foreign Origin refused", call("/api/op", {"op": "liq", "i": 0, "rev": s0["rev"]},
                                     {"Origin": "http://evil.example"})[0] == 403)
form = urllib.request.Request(BASE + "/api/op", data=b"op=delete&i=0&rev=1",
                              headers={"Content-Type": "application/x-www-form-urlencoded"})
try:
    urllib.request.urlopen(form, timeout=10)
    form_code = 200
except urllib.error.HTTPError as e:
    form_code = e.code
check("a plain form post is not an operation", form_code == 415, str(form_code))
check("stale rev refused", op(op="liq", i=0, rev=s0["rev"] + 99)[0] == 409)
check("unknown row refused", op(op="liq", i=10_000)[0] == 400)
check("bad amount refused", op(op="amount", i=0, amount="1,5")[0] == 400)
check("add needs source and token", op(op="add", source="", token="")[0] == 400)
check("file untouched by refusals", open(CSV).read() == before)

# -- add, after row 2, with a neuron that holds a comma and a quote
tricky = 'wpkh([a/84h]xpub,"q")'
code, a = op(op="add", after=2, source="check", token="zzz", strategy=" S, t,, s", neuron=tricky, amount="1.5")
check("add", code == 200 and a["select"] == 3, str(a))
r = rows()[4]
check("added row lands after the cursor, token uppercased", r[0] == "check" and r[1] == "ZZZ" and r[5] == "1.5", str(r[:6]))
check("strategies are kept lowercase, each once; comma and quote survive the file", r[4] == "s, t" and r[16] == tricky, str(r))
check("row count grew", state()["total"] == n + 1)
q = state("strategy=t")
check("a strategy finds the row that carries it among others", [(r["source"], r["strategies"]) for r in q["rows"]] == [("check", ["s", "t"])], str(q["rows"]))
check("the row stands under each of its strategies", {"s", "t"} <= {r["label"] for r in state()["by_strategy"]})
check("the fields still answer to their names of before", state("tag=t")["count"] == 1 and state("liq=never")["count"] == state("liquidity=never")["count"] > 0)

# -- amount
code, _ = op(op="amount", i=3, amount="2.25")
check("amount", code == 200 and rows()[4][5] == "2.25")

# -- edit
code, _ = op(op="edit", i=3, source="  check2 ", strategy="st", neuron="n1", osx="a.osx", chrome="example.org")
r = rows()[4]
check("edit trims and writes", code == 200 and (r[0], r[4], r[16], r[12], r[14]) == ("check2", "st", "n1", "a.osx", "example.org"), str(r))

# -- liquidity: cycle and set
code, _ = op(op="liq", i=3)
check("liq cycles now -> never", code == 200 and rows()[4][3] == "never", rows()[4][3])
code, _ = op(op="liq", i=3, to="month")
mine = [r for r in state()["rows"] if r["source"] == "check2"][0]
check("a horizon by name sets the day that far ahead", code == 200 and re.fullmatch(r"\d{4}-\d\d-\d\d", rows()[4][3])
      and mine["unlock"] == rows()[4][3] and mine["liquidity"] == "month", str(mine))

# -- the day of unlock and the kind
code, _ = op(op="edit", i=3, unlock="2031-01-01", kind="card")
mine = [r for r in state()["rows"] if r["source"] == "check2"][0]
check("a day of unlock is kept and its horizon read off it", code == 200 and rows()[4][3] == "2031-01-01"
      and mine["liquidity"] == "decade" and state("unlock=2031-01-01")["count"] == 1, str(mine))
check("a card is a kind of its own", rows()[4][2] == "card" and state("kind=card")["count"] >= 1
      and state("kind=card")["count"] + state("kind=coin")["count"] == n + 1)
check("a day that is no day is refused", op(op="edit", i=3, unlock="soon")[0] == 400)
code, _ = op(op="edit", i=3, unlock="")
check("no day of unlock is liquid now", code == 200 and rows()[4][3] == "" and state("unlock=now")["count"] >= 1)
s1 = state()
check("the document carries flows, kinds and unlocks", all(k in s1 for k in ("flows", "kinds", "unlocks"))
      and abs(sum(u["share"] for u in s1["unlocks"]) - 100) < 0.1 and s1["flows"]["window"] == "30 days", str(s1.get("flows")))
check("liq unknown refused", op(op="liq", i=3, to="soon")[0] == 400)

# -- move down and back up
code, m = op(op="move", i=3, dir=1)
check("move down", code == 200 and m["select"] == 4 and rows()[5][0] == "check2")
code, m = op(op="move", i=4, dir=-1)
check("move up", code == 200 and m["select"] == 3 and rows()[4][0] == "check2")
check("move past the top stays", op(op="move", i=0, dir=-1)[1].get("select") == 0)

# -- delete
code, _ = op(op="delete", i=3)
check("delete", code == 200 and state()["total"] == n)
moved = [m for m in csv.reader(open(os.path.join(os.path.dirname(CSV), "movements.csv"))) if len(m) > 2 and m[2] == "ZZZ"]
check("every change of an amount is a movement: added, typed, deleted",
      [(m[4], m[7]) for m in moved[-3:]] == [("1.5", "hand"), ("0.75", "hand"), ("-2.25", "hand")], str(moved[-3:]))

# -- the file, after all of it
after = open(CSV).read()
same_rows = [r[:5] + r[12:] for r in csv.reader(before.splitlines())] == [r[:5] + r[12:] for r in csv.reader(after.splitlines())]
check("every other row kept its text columns", same_rows)
check("header kept byte for byte", before.splitlines()[0] == after.splitlines()[0])

# -- a hand edit of the file is picked up
lines = after.splitlines()
open(CSV, "w").write("\n".join(lines[:-1]) + "\n")
s = state()
check("hand edit picked up", s["total"] == n - 1 and s["rev"] > s0["rev"], f"{s['total']} rev {s['rev']}")
open(CSV, "w").write(after)
check("and back", state()["total"] == n)

print("\n%d failed" % len(failed) if failed else "\nall passed")
sys.exit(1 if failed else 0)
