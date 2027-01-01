#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target/playground"
export RUSTFLAGS="-C link-arg=--max-memory=67108864 -C link-arg=-zstack-size=4194304"
cargo build --manifest-path playground/engine/Cargo.toml --target wasm32-unknown-unknown --locked --offline --release
mkdir -p dist/playground
python3 scripts/catalog_matrix.py
cp crates/input/src/words.txt dist/playground/
playground/node_modules/.bin/esbuild playground/site/app.js --bundle --minify --outfile=dist/playground/bundle.js
cp playground/site/index.html playground/site/style.css playground/site/worker.js dist/playground/
cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/jaba_playground.wasm" dist/playground/jaba.wasm
python3 - <<'PY'
import json
from pathlib import Path
samples = {n: Path(f"examples/{n}.jaba").read_text() for n in ("score","salam","marks","loops","loans","traits","traffic","event","decimals","collections","read","register","report")}
for key,file in [('stats','stats/src/main'),('school','school/src/main'),('module','school/src/حساب')]:
    samples[key]=Path('examples/'+file+'.jaba').read_text()
samples['blank']=''
Path("dist/playground/examples.json").write_text(json.dumps(samples,ensure_ascii=False))
licenses = ["Jaba · Apache-2.0", Path("LICENSE").read_text(), "Third-party notices"]
for pkg,meta in json.loads(Path('playground/package-lock.json').read_text())['packages'].items():
    if not pkg or not Path('playground',pkg).exists() or 'esbuild' in pkg or 'prettier' in pkg: continue
    for license in Path('playground',pkg).glob('LICENSE*'):
        licenses.extend([pkg.split('node_modules/')[-1]+' '+meta['version'],license.read_text()])
import subprocess
metadata=json.loads(subprocess.check_output(['cargo','metadata','--format-version=1','--offline','--locked','--manifest-path','playground/engine/Cargo.toml','--filter-platform','wasm32-unknown-unknown']))
for item in metadata['packages']:
    if item['source']:
        licenses.append(item['name']+' '+item['version']+' '+str(item['license']))
        for license in sorted(Path(item['manifest_path']).parent.glob('LICENSE*')):
            if license.is_file():licenses.append(license.read_text())
Path('dist/playground/notices.txt').write_text('\n'.join(licenses))
PY

python3 scripts/course.py
python3 scripts/practice_offline.py
