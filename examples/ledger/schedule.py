"""One foreground export. No daemon, shell or installed schedule."""
from datetime import datetime, timezone
from pathlib import Path
import signal
import subprocess
import sys
import threading
from zoneinfo import ZoneInfo

cancelled = threading.Event()


def main(stamp, zone, source, destination):
    due = datetime.fromisoformat(stamp)
    if due.tzinfo is None:
        raise ValueError("UTC offset پکار دے")
    local = due.astimezone(ZoneInfo(zone))
    print(local.isoformat(), flush=True)
    while not cancelled.is_set():
        delay = (due - datetime.now(timezone.utc)).total_seconds()
        if delay <= 0:
            break
        cancelled.wait(min(delay, 1))
    if cancelled.is_set():
        return 130
    program = Path(__file__).resolve().with_name("ledger")
    return subprocess.run([program, "write", source, destination], timeout=30).returncode


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit("schedule.py ISO_TIME_WITH_OFFSET ZONE TXT XLSX")
    for sig in (signal.SIGINT, signal.SIGTERM):
        signal.signal(sig, lambda *_: cancelled.set())
    try:
        sys.exit(main(*sys.argv[1:]))
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
        sys.exit(str(error))
