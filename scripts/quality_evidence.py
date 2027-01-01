"""Read-only GitHub Actions evidence for one Jaba development revision."""

import argparse
from collections import Counter
import json
import re
import subprocess
import sys

REPO = "hassanraza-ai/jaba"
# Explicit job and check names keep a skipped platform from looking like a pass.
MATRIX = {
    "ci": (["linux"], [
        "Run compiler and native tests",
        "Exercise debugger on a file and an imported module",
        "Exercise optional GTK and SDL providers on virtual devices"]),
    "desktop": (["desktop (macos-15-intel)", "desktop (windows-2025)"], [
        "Run desktop and language server checks",
        "Execute every language fixture with both optimization settings",
        "Run Rust tests on this host"]),
    "kits": (["package (macos-15, macos-aarch64)", "package (macos-15-intel, macos-x86_64)",
              "package (windows-2025, windows-x86_64)"], [
        "Build offline guide and test native installers"]),
    "guide": (["offline"], ["Build a local preview and exercise it without network access"]),
    "playground": (["browser"], [
        "Compare catalog calls and diagnostic spans",
        "Verify offline activation and recovery",
        "Run browser lessons and compile the download on Linux",
        "Check browser access on three engines and two touch profiles",
        "Rehearse workbook downloads and S7"]),
    "safari": (["safari"], ["Exercise the system browser on this disposable macOS runner"]),
    "reliability": (["package"], [
        "Check mutations and assemble a private archive from this checkout",
        "Exercise extracted compiler and runtime, then measure checked results"]),
    "recovery": (["recovery"], [
        "Exercise selection and interrupted updates with synthetic manifests",
        "Build, install and replay offline with the original v0.6 archive"]),
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def fetch(path, key):
    proc = subprocess.run(["gh", "api", f"repos/{REPO}/actions/{path}"],
                          stdout=subprocess.PIPE, check=True, timeout=60)
    data = json.loads(proc.stdout)
    rows = data[key]
    require(isinstance(rows, list) and len(rows) == data["total_count"],
            f"Incomplete GitHub response for {key}")
    return rows


def passed(item):
    return item["status"] == "completed" and item["conclusion"] == "success"


def report(revision, read=fetch):
    require(re.fullmatch("[a-f0-9]{40}", revision), "Use a full source SHA")
    runs = read(f"runs?head_sha={revision}&per_page=100", "workflow_runs")
    rows = []
    for workflow, (expected, steps) in MATRIX.items():
        path = f".github/workflows/{workflow}.yml"
        selected = [r for r in runs if r["path"] == path and r["event"] in ("push", "workflow_dispatch")]
        if not selected:
            rows.append(dict(workflow=workflow, state="missing"))
        for run in selected:
            require(run["head_sha"] == revision and run["head_branch"] == "main"
                    and run["repository"]["full_name"] == run["head_repository"]["full_name"] == REPO,
                    f"Unexpected source for {path}")
            number, attempt = run["id"], run["run_attempt"]
            require(all(type(v) is int and v > 0 for v in (number, attempt)), "Invalid run ID or attempt")
            url = f"https://github.com/{REPO}/actions/runs/{number}"
            row = dict(workflow=workflow, url=url, attempt=attempt, event=run["event"],
                       state="pending" if run["status"] != "completed" else "failed",
                       conclusion=run["conclusion"])
            rows.append(row)
            if not passed(run):
                continue
            jobs = read(f"runs/{number}/attempts/{attempt}/jobs?per_page=100", "jobs")
            row["jobs"] = []
            for job in jobs:
                require(job["head_sha"] == revision and job["run_id"] == number
                        and job["run_attempt"] == attempt, f"Unexpected job source for {url}")
                done = Counter(step["name"] for step in job["steps"] if passed(step))
                missing = [s for s in steps if done[s] != 1]
                row["jobs"].append(dict(name=job["name"], id=job["id"],
                                        success=passed(job), missing_steps=missing))
            ok = Counter(j["name"] for j in jobs) == Counter(expected)
            ok &= all(j["success"] and not j["missing_steps"] for j in row["jobs"])
            row["state"] = "passed" if ok else "incomplete"
    return dict(schema=1, repository=REPO, revision=revision, checks=rows,
                automated_checks_passed=all(row["state"] == "passed" for row in rows))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revision")
    try:
        result = report(parser.parse_args().revision)
    except (OSError, KeyError, TypeError, ValueError, subprocess.SubprocessError) as exc:
        sys.exit(f"Evidence unavailable — {exc}")
    print(json.dumps(result, indent=2, sort_keys=True))
    sys.exit(0 if result["automated_checks_passed"] else 2)
