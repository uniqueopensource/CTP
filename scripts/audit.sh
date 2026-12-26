#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
pyroot=$(python3 -c 'import sys;print(sys.base_prefix)')
export LIBRARY_PATH="$pyroot/lib:${LIBRARY_PATH:-}"
export LD_LIBRARY_PATH="$pyroot/lib:${LD_LIBRARY_PATH:-}"
cargo fmt --all -- --check
cargo test --workspace -- --nocapture
cargo clippy --workspace --all-targets -- -D warnings
if grep -R -nE '\.unwrap\(|\.expect\(|panic!\(|unimplemented!\(|todo!\(' crates/ctp-core/src; then exit 1; fi
cargo build --release --locked -p ctp-cli -p ctp-ffi
python3 scripts/integration.py target/release/ctp
cc -Wall -Werror crates/ctp-ffi/smoke.c -Ltarget/release -lctp -o target/c-smoke
LD_LIBRARY_PATH="target/release:$LD_LIBRARY_PATH" target/c-smoke
echo "PASS compiled C client"
maturin build --release --locked -m crates/ctp-py/Cargo.toml --out dist
python3 -m pip install --no-index --no-deps --upgrade --target target/py dist/*.whl
PYTHONPATH=target/py python3 scripts/python_smoke.py
scripts/wasm.sh
npm ci --no-audit --no-fund
npm test
npm run package
python3 scripts/playground_test.py
python3 scripts/browser_test.py
echo "PASS local audit"
