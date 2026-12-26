# CTP 0.1.0 verification record

Checked on 26 December 2026. See [each distribution channel and pending review](CHANNELS.md). The [35 checksums](SHA256SUMS) matched [all downloads](downloads.txt). See the [local check output](checks.txt) and [hosted build](https://github.com/uniqueopensource/CTP/actions/runs/51905304329) for hosted checks and release status. Run `scripts/audit.sh` with the [build dependencies](../CONTRIBUTING.md) for local verification. No real provider key, paid model call or customer data is needed.

| Area | Evidence | Limit |
| :--- | :--- | :--- |
| Protocol and schemas | 39 of 39 golden cases in the [native](checks.txt) and [Wasm](webchecks.txt) runs and JSON Schema checks in `scripts/integration.py` | Only the CTP implementation was tested |
| Native core | Rust workspace tests, Clippy and rustfmt passed on Linux. Property tests cover Unicode, literal masks and byte streams | Finite samples cannot prove all inputs |
| Pack | 700 exact reconstructions across [seven workloads](bench.json) | The Python sample fell below 50%. Logs and Rust exceeded 5 ms median. Short views rely on stored blocks |
| Shield | All 31 positive and 20 clean lines classified correctly on the bundled fixture | Synthetic data. Detector coverage and match spans need review on each deployment |
| Receipt and persistence | Signed verification, tamper rejection, CBOR, encrypted local sessions and exit codes passed | The storage key shares the local user boundary |
| CLI and wrapper | Local echo tests covered six provider routes, JSON and split SSE | No production provider certification |
| MCP | Stdio, HTTP header checks and wrapped tool results exercised | No third party client interoperability certification |
| Rust portability | Seven native builds succeeded. Workspace tests passed on Linux, macOS and Windows. Both architectures built on Linux and macOS | Windows ARM64 is outside the seven release artifacts |
| Wasm and WASI | Browser bindings and WASI stdin smoke tests passed | Native Tree sitter is replaced by portable line folding on Wasm |
| Node, Python and C | JS SDK, TypeScript, wheel install and compiled C client passed on Linux | Other runtimes and provider middleware need integration testing |
| Browser and editor | [Released Chrome ZIP in Chromium](https://github.com/uniqueopensource/CTP/actions/runs/51943864713), editor mocks and VSIX packaging | Offline prompts only. Edge, Firefox and graphical editors still need native checks |
| Playground | Desktop and mobile layouts exercised offline with Chromium | Estimates use UTF8 length, not model billing |
| Action and releases | [All five modes](actionchecks.txt) exercised with a released CLI. Workflow syntax checked with actionlint | Artifacts and registered packages are different stages |
| Containers | Verified both OCI layouts from Linux musl executables. About 9 MB compressed per architecture | Unpacked layers exceed 15 MB |
| Security | No production `.unwrap()` or `.expect()` calls found in the core. Fixture checks kept raw test values out of masked stdout, audit metadata and receipts | No independent security review. Read [SECURITY.md](../SECURITY.md) |

[Maintainer release instructions](../docs/RELEASE.md) · [Reproduction and corpus provenance](../crates/ctp-bench/fixtures/README.md)
