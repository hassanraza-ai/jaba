"""Synthetic runs for the single-revision collector. No network or credentials."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from quality_evidence import MATRIX, REPO, report

sha = "a" * 40
done = dict(status="completed", conclusion="success")


def observe(change):
    runs, jobs = [], {}
    for n, (key, (names, steps)) in enumerate(MATRIX.items(), 1):
        runs.append(dict(path=f".github/workflows/{key}.yml", id=n, run_attempt=1, head_sha=sha,
                         head_branch="main", event="push", repository={"full_name": REPO},
                         head_repository={"full_name": REPO}, **done))
        jobs[f"runs/{n}/attempts/1/jobs?per_page=100"] = [
            dict(id=100*n+i, name=name, head_sha=sha, run_id=n, run_attempt=1,
                 steps=[dict(name=s, **done) for s in steps], **done)
            for i, name in enumerate(names)]
    change(runs, list(jobs.values()))
    return report(sha, lambda path, key: runs if key == "workflow_runs" else jobs[path])


control = observe(lambda runs, jobs: None)
assert control["automated_checks_passed"]
assert sum(len(row["jobs"]) for row in control["checks"]) == 11
for change in [
    lambda r, j: r.pop(),
    lambda r, j: r[0].update(status="in_progress", conclusion=None),
    lambda r, j: r[0].update(conclusion="cancelled"),
    lambda r, j: r[0].update(conclusion="failure"),
    lambda r, j: r[0].update(event="pull_request"),
    lambda r, j: j[2].pop(),
    lambda r, j: j[1].append(j[1][0]),
    lambda r, j: j[1][0].update(conclusion="cancelled"),
    lambda r, j: j[0][0]["steps"].pop(),
    lambda r, j: j[0][0]["steps"][0].update(conclusion="skipped"),
    lambda r, j: r.append(dict(r[0], id=999, conclusion="failure")),
]:
    assert not observe(change)["automated_checks_passed"]
for change in [
    lambda r, j: r[0].update(head_sha="b"*40),
    lambda r, j: r[0].update(head_branch="other"),
    lambda r, j: r[0]["head_repository"].update(full_name="another/repository"),
    lambda r, j: j[0][0].update(run_id=999),
    lambda r, j: j[0][0].update(run_attempt=2),
    lambda r, j: j[0][0].update(head_sha="b"*40),
]:
    try:
        observe(change)
    except ValueError:
        continue
    raise AssertionError("Unexpected run or job accepted")
print("11 jobs and 17 negative evidence cases passed")
