#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --workspace --locked --offline --all-targets -- -D warnings
cargo test --workspace --locked --offline
cargo build --workspace --release --locked --offline
if [ -f /etc/os-release ] && ( . /etc/os-release; [ "$ID" = ubuntu ] && [ "$VERSION_ID" = 24.04 ] && [ "$(uname -m)" = x86_64 ] ); then
    python3 tests/ubuntu_package.py
fi
cli="${CARGO_TARGET_DIR:-target}/release/jaba"
python3 tests/cli.py "$cli"
python3 tests/editor_setup.py "$cli"
python3 tests/projects.py "$cli"
python3 tests/templates.py "$cli"
python3 tests/modules.py "$cli"
timeout 300 python3 tests/incremental.py "$cli"
python3 tests/packages.py "$cli"
python3 tests/package_archives.py "$cli"
python3 tests/package_ecosystem.py "$cli"
python3 tests/tools.py "$cli"
python3 tests/terminal.py "$cli"
python3 tests/repl.py "$cli"
python3 tests/migrate.py "$cli"
timeout 40 python3 tests/lsp.py "$cli"
python3 tests/outcomes.py "$cli"
python3 tests/report.py "$cli"
python3 tests/catalog_cases.py "$cli"
python3 tests/library_contract.py "$cli"
python3 tests/library_native_cases.py "$cli"
python3 tests/standard.py "$cli"
python3 tests/containers.py "$cli"
python3 tests/interop.py "$cli"
python3 tests/sanitizers.py "$cli"
python3 tests/python_bridge.py "$cli"
python3 tests/systems.py "$cli"
python3 tests/storage.py "$cli"
python3 tests/roster_storage.py "$cli"
python3 tests/network.py "$cli"
python3 tests/classroom.py "$cli"
python3 tests/shop.py "$cli"
python3 tests/quality.py "$cli"
python3 tests/media.py "$cli"
python3 tests/tasks.py "$cli"
python3 tests/channels.py "$cli"
python3 tests/locks.py "$cli"
python3 tests/schedules.py "$cli"
python3 tests/precision.py "$cli"
timeout 300 python3 tests/differential.py "$cli"
timeout 300 python3 tests/audit_cleanup.py "$cli"
timeout 120 python3 tests/append_fault.py "$cli"
python3 tests/guide.py "$cli" dist/site
python3 tests/native.py "$cli" --memory
