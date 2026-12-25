"""Refresh the official per-level cost cache and regenerate local calculation tables.

Usage:
    python scripts/fetch_official_data.py            # regenerate from the local snapshot only
    python scripts/fetch_official_data.py --refresh  # query the official JSONP API, then cache + regenerate
    python scripts/fetch_official_data.py --verify   # compare representative API ranges with the local cache

The two JSONP endpoints are the ones used by 网易《梦幻西游》电脑版官方综合工具箱:
https://xyq.163.com/tools/

Both endpoints return range totals. ``--refresh`` asks for every adjacent one-level range and
stores the result as ``levels["i"] = i → i+1`` and ``skills["i"] = i → i+1`` in
``scripts/official-snapshot.json``. The app never needs the network to calculate: it reads the
generated Rust tables from ``src-tauri/src/game_data.rs``.
"""

from __future__ import annotations

import argparse
import json
import re
import time
import urllib.parse
import urllib.request
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SNAPSHOT = ROOT / "scripts" / "official-snapshot.json"
RUST_OUTPUT = ROOT / "src-tauri" / "src" / "game_data.rs"
FRONTEND_META = ROOT / "src" / "snapshotMeta.ts"
API_BASE = "https://xyqtransfer.webapp.163.com"
ROLE_ENDPOINT = "/api/get_role_need_exp_to_grade"
SKILL_ENDPOINT = "/api/get_school_skill_upgrade_need"
ROLE_STEPS = 175  # 0→1 … 174→175
SKILL_STEPS = 180  # 0→1 … 179→180
SCHEMA = 2

# Representative range checks, including the two URLs supplied by the user.
REMOTE_CHECKS: list[tuple[str, str, int, int]] = [
    ("角色升级经验 55→175", "role", 55, 175),
    ("角色升级经验 0→175", "role", 0, 175),
    ("师门技能 1→2", "skill", 1, 2),
    ("师门技能 0→180", "skill", 0, 180),
]


def api_url(endpoint: str, **params: object) -> str:
    """Build a cache-busted JSONP URL for one of the two official endpoints."""
    query = urllib.parse.urlencode(
        {**params, "callback": "cb", "_": int(time.time() * 1000)}
    )
    return f"{API_BASE}{endpoint}?{query}"


def fetch_jsonp(url: str) -> dict:
    last_error: Exception | None = None
    for attempt in range(4):
        try:
            with urllib.request.urlopen(url, timeout=25) as response:
                raw = response.read().decode("utf-8")
            match = re.match(r"^[^(]+\((.*)\)\s*;?\s*$", raw, re.S)
            payload = json.loads(match.group(1) if match else raw)
            if payload.get("status") != "ok" or payload.get("success") is False:
                raise RuntimeError(f"official API rejected request: {raw[:200]}")
            return payload["data"]
        except Exception as error:  # noqa: BLE001 - retried, then reported
            last_error = error
            if attempt < 3:
                time.sleep(1.5 * (attempt + 1))
    raise RuntimeError(f"failed to fetch {url}: {last_error}")


def _non_negative_int(value: object, label: str) -> int:
    try:
        number = int(value)
    except (TypeError, ValueError) as error:
        raise RuntimeError(f"official API returned invalid {label}: {value!r}") from error
    if number < 0:
        raise RuntimeError(f"official API returned negative {label}: {number}")
    return number


def validate_snapshot(snapshot: dict) -> None:
    """Ensure the cache has exactly one row per level and every row is usable offline."""
    levels = snapshot.get("levels")
    skills = snapshot.get("skills")
    if not isinstance(levels, dict) or set(levels) != {str(i) for i in range(ROLE_STEPS)}:
        raise ValueError(f"snapshot.levels must contain exactly keys 0..{ROLE_STEPS - 1}")
    if not isinstance(skills, dict) or set(skills) != {str(i) for i in range(SKILL_STEPS)}:
        raise ValueError(f"snapshot.skills must contain exactly keys 0..{SKILL_STEPS - 1}")
    for key, value in levels.items():
        _non_negative_int(value, f"levels[{key}]")
    for key, value in skills.items():
        if not isinstance(value, dict):
            raise ValueError(f"snapshot.skills[{key}] must be an object")
        _non_negative_int(value.get("exp"), f"skills[{key}].exp")
        _non_negative_int(value.get("money"), f"skills[{key}].money")


def refresh_snapshot() -> dict:
    """Fetch every adjacent-level range and keep it as a local per-level cache."""
    levels: dict[str, int] = {}
    for level in range(ROLE_STEPS):
        data = fetch_jsonp(
            api_url(ROLE_ENDPOINT, from_grade=level, to_grade=level + 1)
        )
        levels[str(level)] = _non_negative_int(data.get("exp"), f"exp for {level}→{level + 1}")
        if (level + 1) % 25 == 0:
            print(f"  role experience: {level + 1}/{ROLE_STEPS} steps cached")

    skills: dict[str, dict[str, int]] = {}
    for level in range(SKILL_STEPS):
        data = fetch_jsonp(
            api_url(SKILL_ENDPOINT, from_lv=level, to_lv=level + 1)
        )
        skills[str(level)] = {
            "exp": _non_negative_int(data.get("exp_sum"), f"exp_sum for {level}→{level + 1}"),
            "money": _non_negative_int(data.get("cash_sum"), f"cash_sum for {level}→{level + 1}"),
        }
        if (level + 1) % 25 == 0:
            print(f"  sect-skill costs: {level + 1}/{SKILL_STEPS} steps cached")

    snapshot = {
        "schema": SCHEMA,
        "source": "https://xyq.163.com/tools/ · 网易《梦幻西游》电脑版官方综合工具箱",
        "api_base": API_BASE,
        "fetched_at": datetime.now(timezone(timedelta(hours=8))).isoformat(timespec="seconds"),
        "note": "每级本地快照：levels[i] 是 i→i+1 角色升级经验；skills[i] 是师门技能 i→i+1 所需经验与游戏币",
        "endpoints": {
            "character": ROLE_ENDPOINT,
            "skill": SKILL_ENDPOINT,
        },
        "levels": levels,
        "skills": skills,
    }
    validate_snapshot(snapshot)
    return snapshot


def _local_range_total(snapshot: dict, kind: str, start: int, end: int) -> tuple[int, int | None]:
    if kind == "role":
        return sum(int(snapshot["levels"][str(level)]) for level in range(start, end)), None
    exp = sum(int(snapshot["skills"][str(level)]["exp"]) for level in range(start, end))
    money = sum(int(snapshot["skills"][str(level)]["money"]) for level in range(start, end))
    return exp, money


def verify_remote(snapshot: dict) -> None:
    """Check the locally cached levels against the API's own multi-level range totals."""
    validate_snapshot(snapshot)
    for label, kind, start, end in REMOTE_CHECKS:
        exp_local, money_local = _local_range_total(snapshot, kind, start, end)
        if kind == "role":
            data = fetch_jsonp(api_url(ROLE_ENDPOINT, from_grade=start, to_grade=end))
            exp_remote = _non_negative_int(data.get("exp"), f"range exp {start}→{end}")
            if exp_local != exp_remote:
                raise RuntimeError(
                    f"{label}: local sum {exp_local} != API {exp_remote}"
                )
            print(f"verified {label}: {exp_remote} exp")
        else:
            data = fetch_jsonp(api_url(SKILL_ENDPOINT, from_lv=start, to_lv=end))
            exp_remote = _non_negative_int(data.get("exp_sum"), f"range exp_sum {start}→{end}")
            money_remote = _non_negative_int(data.get("cash_sum"), f"range cash_sum {start}→{end}")
            if (exp_local, money_local) != (exp_remote, money_remote):
                raise RuntimeError(
                    f"{label}: local sum {(exp_local, money_local)} != API {(exp_remote, money_remote)}"
                )
            print(f"verified {label}: {exp_remote} exp, {money_remote} money")


def wrap(values: list[int], per_line: int = 6) -> str:
    return "\n".join(
        "    " + ", ".join(str(value) for value in values[start : start + per_line]) + ","
        for start in range(0, len(values), per_line)
    )


def generate_rust(snapshot: dict) -> None:
    levels = [int(snapshot["levels"][str(level)]) for level in range(ROLE_STEPS)]
    skills = [
        (int(snapshot["skills"][str(level)]["exp"]), int(snapshot["skills"][str(level)]["money"]))
        for level in range(SKILL_STEPS)
    ]
    fetched_at = snapshot.get("fetched_at", "unknown")

    lines = [
        "//! Offline game-cost tables. Generated by `scripts/fetch_official_data.py`.",
        "//!",
        "//! Source: 网易《梦幻西游》电脑版官方综合工具箱 JSONP API",
        "//! - `get_role_need_exp_to_grade` (one level per row)",
        "//! - `get_school_skill_upgrade_need` (one skill level per row)",
        "//!",
        f"//! Local snapshot fetched at {fetched_at}. Do not edit this file by hand.",
        "",
        "/// Experience required to advance from level `i` to `i + 1` (0..=174).",
        "pub const LEVEL_EXP: [u64; 175] = [",
        wrap(levels),
        "];",
        "",
        "/// One-step sect-skill cost. Index `i` is the cost to advance from `i` to `i + 1`.",
        "#[derive(Debug, Clone, Copy)]",
        "pub struct SkillCost {",
        "    pub exp: u64,",
        "    pub money: u64,",
        "}",
        "",
        "pub const SKILL_COST: [SkillCost; 180] = [",
    ]
    lines.extend(
        f"    SkillCost {{ exp: {exp}, money: {money} }}, // {index} → {index + 1}"
        for index, (exp, money) in enumerate(skills)
    )
    lines.extend(
        [
            "];",
            "",
            "pub const MAX_CHARACTER_LEVEL: u32 = 175;",
            "pub const MAX_SKILL_LEVEL: u32 = 180;",
            "pub const AUTO_SKILL_CAP: u32 = 150;",
            "pub const AUTO_SKILL_OFFSET: u32 = 10;",
            "pub const SKILL_SLOT_COUNT: usize = 7;",
            "",
        ]
    )
    RUST_OUTPUT.write_text("\n".join(lines), encoding="utf-8")


def generate_frontend_meta(snapshot: dict) -> None:
    """Expose the snapshot timestamp to the UI so the displayed source date stays in sync."""
    fetched_at = str(snapshot.get("fetched_at", ""))
    snapshot_date = fetched_at[:10] if len(fetched_at) >= 10 else "未知"
    lines = [
        "// Generated by scripts/fetch_official_data.py. Do not edit by hand.",
        f'export const DATA_SNAPSHOT_AT = "{fetched_at}";',
        f'export const DATA_SNAPSHOT_DATE = "{snapshot_date}";',
        "",
    ]
    FRONTEND_META.write_text("\n".join(lines), encoding="utf-8")


def write_snapshot(snapshot: dict) -> None:
    validate_snapshot(snapshot)
    SNAPSHOT.write_text(
        json.dumps(snapshot, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--refresh", action="store_true", help="query the official API, cache every level locally, then regenerate")
    parser.add_argument("--verify", action="store_true", help="compare representative API ranges against the local snapshot")
    args = parser.parse_args()

    if args.refresh:
        snapshot = refresh_snapshot()
        verify_remote(snapshot)
        write_snapshot(snapshot)
        generate_rust(snapshot)
        generate_frontend_meta(snapshot)
        print(f"wrote {RUST_OUTPUT} and {FRONTEND_META} from {SNAPSHOT}")
        return

    snapshot = json.loads(SNAPSHOT.read_text(encoding="utf-8"))
    validate_snapshot(snapshot)
    if args.verify:
        verify_remote(snapshot)
        print("verified local snapshot; no files changed")
        return

    generate_rust(snapshot)
    generate_frontend_meta(snapshot)
    print(f"wrote {RUST_OUTPUT} and {FRONTEND_META} from {SNAPSHOT}")


if __name__ == "__main__":
    main()
