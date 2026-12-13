#!/usr/bin/env python3
"""Compare paired latency samples from two builds of the same benchmark harness."""

import argparse
import json
import math
import os
import re
import shutil
import statistics
import subprocess
import tarfile
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROUNDS = 7
RELATIVE = 1.25
ABSOLUTE_NS = 100.0


def parse_sample(output: str) -> dict[str, float]:
    result = {}
    for line in output.splitlines():
        fields = line.split("\t")
        if len(fields) != 2 or not re.fullmatch(r"[a-z][a-z0-9_]*", fields[0]):
            raise ValueError(f"Invalid benchmark row: {line!r}")
        name, raw = fields
        value = float(raw)
        if name in result or not math.isfinite(value) or value <= 0:
            raise ValueError(f"Invalid benchmark measurement: {line!r}")
        result[name] = value
    if not result:
        raise ValueError("No benchmark samples")
    return result


def compare(
    baseline: list[dict[str, float]], candidate: list[dict[str, float]]
) -> list[dict]:
    if len(baseline) != ROUNDS or len(candidate) != ROUNDS:
        raise ValueError(f"Expected {ROUNDS} paired rounds")
    names = set(baseline[0])
    if not names or any(set(row) != names for row in baseline + candidate):
        raise ValueError("Benchmark case sets differ")
    if any(
        not math.isfinite(v) or v <= 0
        for row in baseline + candidate
        for v in row.values()
    ):
        raise ValueError("Invalid latency")
    rows = []
    for name in sorted(names):
        before = [row[name] for row in baseline]
        after = [row[name] for row in candidate]
        ratios = [b / a for a, b in zip(before, after, strict=True)]
        slow_pairs = sum(
            b / a >= RELATIVE and b - a >= ABSOLUTE_NS
            for a, b in zip(before, after, strict=True)
        )
        rows.append(
            {
                "case": name,
                "base_ns": statistics.median(before),
                "candidate_ns": statistics.median(after),
                "ratio": statistics.median(ratios),
                "slow_pairs": slow_pairs,
                "regression": slow_pairs >= 5,
            }
        )
    return rows


def build(root: Path, target: Path, toolchain: str) -> Path:
    command = [
        "cargo",
        f"+{toolchain}",
        "bench",
        "--locked",
        "--bench",
        "parse",
        "--no-run",
        "--manifest-path",
        str(root / "Cargo.toml"),
        "--target-dir",
        str(target),
        "--message-format=json",
    ]
    output = subprocess.check_output(command, text=True, cwd=root)
    paths = [
        message["executable"]
        for line in output.splitlines()
        if (message := json.loads(line)).get("reason") == "compiler-artifact"
        and message.get("executable")
        and message["target"]["name"] == "parse"
        and "bench" in message["target"]["kind"]
    ]
    if len(paths) != 1:
        raise ValueError(f"Expected one benchmark executable, got {paths}")
    return Path(paths[0])


def collect(base: str, toolchain: str) -> tuple[list[dict], list[dict]]:
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        raise ValueError("Base must be a full commit SHA")
    subprocess.run(["git", "cat-file", "-e", base + "^{commit}"], cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory(prefix="numresolve-benchmark-") as directory:
        work = Path(directory)
        source = work / "base"
        source.mkdir()
        archive = work / "base.tar"
        with archive.open("wb") as stream:
            subprocess.run(
                ["git", "archive", base], cwd=ROOT, stdout=stream, check=True
            )
        with tarfile.open(archive) as tar:
            tar.extractall(source, filter="data")
        # The current harness must be identical in both builds.
        shutil.copyfile(ROOT / "benches/parse.rs", source / "benches/parse.rs")
        executables = [
            build(source, work / "base-target", toolchain),
            build(ROOT, work / "current-target", toolchain),
        ]
        measurements: list[list[dict]] = [[], []]
        for round_index in range(ROUNDS):
            for index in range(2) if round_index % 2 == 0 else (1, 0):
                output = subprocess.check_output(
                    [str(executables[index]), "--sample"], text=True
                )
                measurements[index].append(parse_sample(output))
            print(f"Paired round {round_index + 1}/{ROUNDS}", flush=True)
        return measurements[0], measurements[1]


def report(rows: list[dict]) -> str:
    lines = [
        "### Paired Core benchmark",
        "",
        "| Case | Base ns | Candidate ns | Paired ratio | Status |",
        "| --- | ---: | ---: | ---: | --- |",
    ]
    for row in rows:
        status = "Review regression" if row["regression"] else "OK"
        lines.append(
            f"| {row['case']} | {row['base_ns']:.1f} | {row['candidate_ns']:.1f} | {row['ratio']:.2f}x | {status} |"
        )
    lines += [
        "",
        "Advisory threshold: at least five of seven paired runs are both 25% and 100 ns slower. Hosted runner timings are noisy.",
    ]
    return "\n".join(lines) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", required=True)
    parser.add_argument("--toolchain", default="1.97.1")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument(
        "--enforce",
        action="store_true",
        help="Fail on material regression in a controlled environment",
    )
    args = parser.parse_args()
    baseline, candidate = collect(args.base, args.toolchain)
    rows = compare(baseline, candidate)
    current = subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
    ).strip()
    dirty = bool(
        subprocess.check_output(
            ["git", "status", "--porcelain"], cwd=ROOT, text=True
        ).strip()
    )
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(
        json.dumps(
            {
                "base": args.base,
                "candidate": current,
                "candidate_dirty": dirty,
                "toolchain": args.toolchain,
                "baseline": baseline,
                "measurements": candidate,
                "comparison": rows,
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    text = report(rows)
    print(text)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as file:
            file.write(text)
    regressions = [row["case"] for row in rows if row["regression"]]
    if regressions:
        print("::warning::Review benchmark regressions: " + ", ".join(regressions))
        if args.enforce:
            raise SystemExit(1)


if __name__ == "__main__":
    main()
