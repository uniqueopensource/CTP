# CTP — gzip + HTTPS + signed receipts for AI, APIs, and MCP.

<img src="assets/wordmark.svg" width="210" alt="CTP">

Send a smaller view of a file to a model, keep its original values on your device and check what changed with a signed receipt.

**0.1.0 · Protocol 1.0 · MIT OR Apache-2.0**

[Download CTP](https://github.com/uniqueopensource/CTP/releases/tag/v0.1.0) · [Read the illustrated guide](docs/CTPguide.pdf) · [Watch the 38 second demo](https://github.com/uniqueopensource/CTP/raw/refs/heads/main/docs/CTPdemo.mp4)

[Specification](spec/CTP-1.0.md) · [Usage](docs/USAGE.md) · [Verification](reports/AUDIT.md) · [Security](SECURITY.md) · [Website target](https://uniqueoss.com/ctp)

## Try it

[Download the offline playground](https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/ctp-playground.zip), extract it and open `index.html`. Choose Service logs to see the effect of packing repeated entries. Expand blocks keeps email masks in place. Restore original reveals the address on your device.

To build from this checkout, use stable Rust and a C compiler.

```sh
cargo install --locked --path crates/ctp-cli
ctp init
printf 'Email dev@example.test\n' | ctp pipe --policy ctp.toml
```

The transformed text is `Email [[EMAIL_1]]`. CTP writes a local session handle to stderr. Keep that handle on your machine. A provider client that honors base URL settings can use `ctp wrap --policy ctp.toml -- your-command`.

The following is an observed wrap result from [the local integration test](scripts/integration.py). A Python client sent 50 log entries and one synthetic email to a local echo service. Time covers local transformation and receipt processing. It excludes the network and provider.

```text
Tokens saved 135 | Secrets masked 1 | Latency 0.725 ms | Receipt verified
```

## What travels

```mermaid
flowchart TB
    A["Application or MCP tool"] --> B["Shield sensitive values"]
    B --> C["Pack repeated material"]
    B --> V["Local vault"]
    C --> R["Local reference blocks"]
    C --> H["Hash input, view and policy"]
    H --> S["Optional signed receipt"]
    C --> M["Model sees the view"]
    M --> T["Local display"]
    V --> T
    R --> T
```

* **Shield** replaces recognized values with consistent placeholders. Review the result before sending. Rules can miss private data.
* **Pack** keeps a readable view and stores omitted bytes locally. Expanding a block retrieves exact bytes. A model cannot read omitted content unless it is supplied.
* **Receipt** binds input and output hashes, counts, references, policy and time. Sign with a local Ed25519 seed and verify with a trusted public key. HTTPS is still required for network privacy.

## Measured results

The following table comes from `ctp bench --json` on Linux x86_64. Each workload had one warmup and 100 timed Pack calls. Token counts use cl100k_base. All 700 measured views restored byte for byte. Peak memory is the cumulative process high water mark. [Machine readable results](reports/bench.json) · [Corpus and method](crates/ctp-bench/fixtures/README.md)

<!-- measured start -->

| Workload | In | Out | Saved | Restored | p50 ms | p95 ms | p99 ms | Peak MiB |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| json | 80,999 | 3,673 | 95.47% | 100.0% | 2.84 | 5.72 | 8.45 | 31.81 |
| logs | 485,257 | 281 | 99.94% | 100.0% | 17.58 | 25.68 | 36.35 | 38.32 |
| html | 15,764 | 75 | 99.52% | 100.0% | 1.93 | 2.76 | 3.33 | 38.32 |
| table | 56,174 | 181 | 99.68% | 100.0% | 2.15 | 3.44 | 4.14 | 38.32 |
| rust | 11,424 | 3,454 | 69.77% | 100.0% | 15.06 | 23.61 | 25.56 | 38.32 |
| typescript | 179 | 70 | 60.89% | 100.0% | 0.10 | 0.23 | 0.32 | 38.32 |
| python | 208 | 114 | 45.19% | 100.0% | 0.19 | 0.38 | 0.79 | 38.32 |

Shield measured 100.0% precision, 100.0% recall and 0.0% false positive rate on this fixture.

<!-- measured end -->

Savings measure the immediate prompt. Some views retain only a sample and a reference to the full input. The numbers exclude storage, later expansion and model quality. Logs and Rust exceeded the 5 ms median target. Python saved less than 50%. The detector fixture contains 31 synthetic positive lines and 20 clean lines. It cannot establish performance on your documents.

## Choose an interface

| Surface | Start here |
| :--- | :--- |
| Terminal | `ctp doctor`, `ctp init` and [command guide](docs/USAGE.md) |
| Model API | `ctp proxy --port 7700` for local JSON and SSE processing |
| MCP | `ctp mcp` for stdio, `ctp mcp --port 7710` for HTTP, `ctp mcp-wrap -- command` for another server |
| VS Code, Cursor, Windsurf | Install the VSIX and set `ctp.binary` to a trusted local executable |
| Chrome, Edge, Firefox | Open the local composer before entering sensitive text. Test your site's current input behavior |
| Playground | Open the built `dist/web/ctp/index.html` locally. The Wasm module is bundled |
| Node, Python, C, Wasm | [SDK examples](docs/USAGE.md#sdk-examples) and [C header](crates/ctp-ffi/ctp.h) |
| CI | [Action inputs and permissions](packages/github-action/README.md) |

## Distribution

Use the [GitHub release](https://github.com/uniqueopensource/CTP/releases/tag/v0.1.0) for native executables, the VSIX, browser packages, SDK archives and FFI. [All 35 asset checksums](reports/SHA256SUMS) were verified after download. [Linux integration results](reports/verified-linux.txt) cover the published musl executable.

The [Rust CLI](https://crates.io/crates/ctp-cli/0.1.0), [core](https://crates.io/crates/ctp-core/0.1.0) and [benchmark](https://crates.io/crates/ctp-bench/0.1.0) are available on crates.io. Docker Hub carries the tagged Linux image. The other stores have separate approval processes. Check the [release guide](docs/RELEASE.md) before using a registry name.

| Channel | Command after release |
| :--- | :--- |
| GitHub archive | `curl -fLO https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/ctp-0.1.0-x86_64-unknown-linux-musl.tar.gz` |
| Homebrew | `brew tap uniqueopensource/ctp https://github.com/uniqueopensource/CTP && brew install uniqueopensource/ctp/ctp` |
| Scoop | `scoop install https://raw.githubusercontent.com/uniqueopensource/CTP/main/distribution/ctp.json` |\n| WinGet after listing | `winget install --exact UniqueOSS.CTP` |
| Node | `npx @uniqueoss/ctp@0.1.0 doctor` |
| Python | `uvx ctp-protocol@0.1.0 pipe` |
| Cargo | `cargo install --locked ctp-cli --version 0.1.0` |
| Docker | `docker run --rm -i uniqueoss/ctp:0.1.0 pipe --no-store` |

Check archive hashes against the release checklist before extracting. See [release procedures](docs/RELEASE.md), [contributing](CONTRIBUTING.md) and both [MIT](LICENSE-MIT) and [Apache](LICENSE-APACHE) license texts.
