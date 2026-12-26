# Contributing

Use current stable Rust with Clippy and rustfmt, a C toolchain, Python 3.12 with development libraries, Node 22 or later, npm, and Chromium. The complete local audit also uses the Wasm targets, maturin and Python packages below.

```sh
rustup target add wasm32-unknown-unknown wasm32-wasip1
cargo install wasm-bindgen-cli --version 0.2.114 --locked
python3 -m pip install maturin jsonschema playwright
python3 -m playwright install chromium
scripts/audit.sh
```

The audit script targets Linux. Set CTP_TEST_CHROME to an existing Chromium binary if needed. The native checks for other operating systems are defined in the checks workflow. The SDK tests use a private temporary directory and the model simulator runs locally.

For a change to a transform, include a minimal vector, a test that restores the original bytes and a short explanation of what the model will see. Use fake values. Never record real production payloads. A change to a wire convention needs an update to the spec, schemas and compatibility notes. Run the frozen benchmark without modifying fixtures to improve a score.

Keep changes inside this repository. Do not open promotional pull requests. Contributions are offered under MIT OR Apache-2.0. Preserve attribution for third party sources.
