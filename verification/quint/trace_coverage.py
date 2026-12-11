"""Require concrete witnesses in the retained Quint Connect traces."""
from collections import Counter
import json
from pathlib import Path
import sys


def decode(value):
    if isinstance(value, dict):
        if "#bigint" in value:
            return int(value["#bigint"])
        return {k: decode(v) for k, v in value.items()}
    if isinstance(value, list):
        return [decode(v) for v in value]
    return value


counts = Counter()
for directory in sys.argv[1:]:
    for file in Path(directory).rglob("*.itf.json"):
        trace = decode(json.loads(file.read_text()))
        counts["traces"] += 1
        states = trace["states"]
        final = states[-1]
        if len(final["obs"]["results"]) != 3:
            raise SystemExit(f"Incomplete trace: {file}")
        counts["requests"] += 3
        if len(set(final["requests"])) < 3:
            counts["repeated_requests"] += 1
        if 2 in final["input"]:
            counts["unicode_input"] += 1
        if final["fixture"] == 4:
            counts["nullable_seed"] += 1
        if any(final["obs"]["active"]):
            counts["retained_schedules"] += 1
        for state in states:
            counts["states"] += 1
            if not state["work"]:
                continue
            head = state["work"][0]
            op = head["op"]
            key = head["node"]*5+head["pos"]
            result, best = state["returned"], head["saved"]
            if op == 0:
                counts[{-2: "miss", -1: "recursion_hit", 0: "failed_cache_hit", 1: "successful_cache_hit"}[state["cache"][key]["tag"]]] += 1
            if op == 4:
                counts["failed_extension" if result["tag"] == 0 else "equal_candidate" if result["pos"] == best["pos"] else "strict_growth" if result["pos"] > best["pos"] else "shorter_candidate"] += 1
            if op == 10 and any(state["schedules"][d] for d in state["schedules"][key]):
                counts["transitive_eviction"] += 1
            if op == 2 and state["lr"] and state["lr"][-1] == key and result["tag"] == 0:
                counts["failed_seed"] += 1
required = ["miss", "recursion_hit", "failed_cache_hit", "successful_cache_hit", "failed_extension", "equal_candidate", "strict_growth", "shorter_candidate", "transitive_eviction", "failed_seed", "retained_schedules", "nullable_seed", "unicode_input", "repeated_requests"]
print(json.dumps(dict(counts), indent=2))
missing = [name for name in required if not counts[name]]
if missing:
    raise SystemExit(f"Missing required witnesses: {missing}")
if counts["traces"] != 76 or counts["requests"] != 228:
    raise SystemExit("Expected 64 sampled traces and 12 fixed traces, each with three requests")
