"""Compare label counts with KitLatch on synthetic trays. Start the local API first."""

import json
import os
from collections import Counter, defaultdict
from http.client import HTTPConnection, HTTPException
from itertools import permutations
from pathlib import Path

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "corrected.json"


def rows(layout):
    return [{"slot": slot, "sku": sku} for slot, sku in layout.items()]


def assess(client, recipe, frames):
    payload = {"recipe": rows(recipe), "frames": [rows(frame) for frame in frames]}
    client.request(
        "POST", "/v1/assessments", json.dumps(payload), {"Content-Type": "application/json"}
    )
    response = client.getresponse()
    result = json.loads(response.read())
    if response.status != 200:
        raise RuntimeError(f"Unexpected HTTP {response.status} for {frames!r}")
    return result


def compare_layouts(client, recipe):
    inventory = Counter(recipe.values())
    if len(recipe) != 6 or len(inventory) != 6:
        raise ValueError("This experiment requires six distinct labels.")

    # Only the slot assignment varies. Each frame reports the same labels.
    groups = defaultdict(Counter)
    for order in permutations(recipe.values()):
        layout = dict(zip(recipe, order))
        moved = [slot for slot in recipe if layout[slot] != recipe[slot]]
        result = assess(client, recipe, [layout] * 3)
        issues = [r["slot"] for r in result["slots"] if r["status"] == "mismatch"]
        expected_hint = moved if len(moved) == 2 else None
        if (
            result["outcome"] != ("hold" if moved else "matched")
            or issues != moved
            or result["counts"]["uncertain"] != 0
            or result["possible_swap"] != expected_hint
        ):
            raise AssertionError(f"Unexpected assessment for {layout!r} with {moved!r} displaced")

        group = groups[len(moved)]
        group["layouts"] += 1
        group["list_ok"] += Counter(layout.values()) == inventory
        group[result["outcome"]] += 1
        group["hints"] += result["possible_swap"] is not None

    total = sum(groups.values(), Counter())
    if total["layouts"] != 720 or total["list_ok"] != total["layouts"]:
        raise AssertionError("The replay must preserve the inventory across all 6! layouts")

    print("Misplaced   Layouts   List OK   Matched   Held   Hints")
    for n, g in [*sorted(groups.items()), ("Total", total)]:
        print(
            f"{n:>9} {g['layouts']:9} {g['list_ok']:9} {g['matched']:9} {g['hold']:6} {g['hints']:7}"
        )


def change_one_read(client, recipe):
    """Omit one read or replace it with each of the five other codes."""
    held = Counter()
    for slot, expected in recipe.items():
        for i in range(3):
            for replacement in [None, *recipe.values()]:
                if replacement == expected:
                    continue
                frames = [recipe.copy() for _ in range(3)]
                if replacement is None:
                    del frames[i][slot]
                    reason = "unreadable"
                else:
                    frames[i][slot] = replacement
                    reason = "unstable"
                result = assess(client, recipe, frames)
                issues = [
                    (r["slot"], r["status"]) for r in result["slots"] if r["status"] != "match"
                ]
                if (
                    result["outcome"] != "hold"
                    or result["possible_swap"] is not None
                    or issues != [(slot, reason)]
                ):
                    raise AssertionError(
                        f"Unexpected result for {slot}, frame {i + 1}, {replacement!r}"
                    )
                held[reason] += 1

    if held != {"unreadable": 18, "unstable": 90}:
        raise AssertionError(f"Unexpected totals for one changed read: {held!r}")
    print("\nOne read changed on an otherwise correct tray")
    for reason, count in held.items():
        print(f"{count} held as {reason}")


def main():
    source = json.loads(FIXTURE.read_bytes())
    recipe = dict(sorted((row["slot"], row["sku"]) for row in source["recipe"]))
    port = int(os.getenv("KITLATCH_PORT", "3100"))
    client = HTTPConnection("127.0.0.1", port, timeout=5)
    try:
        compare_layouts(client, recipe)
        change_one_read(client, recipe)
    except (OSError, HTTPException) as error:
        raise SystemExit(f"Check the local KitLatch API on port {port}. {error}") from error
    finally:
        client.close()


if __name__ == "__main__":
    main()
