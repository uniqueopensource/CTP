<div align="center">

<h1><img src="assets/wordmark.svg" height="34" alt="CTP"></h1>

**Mask sensitive values and pack logs, code and JSON before you send them to AI tools.**

Keep the original values on your device, and check what changed with a signed receipt.

[Try CTP in your browser](https://uniqueopensource.github.io/CTP/) · [Install the MCP server](https://uniqueopensource.github.io/CTP/mcp.html) · [Watch the 38 second demo](https://uniqueopensource.github.io/CTP/demo.html) · [Read the illustrated guide](https://uniqueopensource.github.io/CTP/CTPguide.pdf) · [Download CTP](https://github.com/uniqueopensource/CTP/releases/tag/v0.1.0)

[Specification](spec/CTP-1.0.md) · [Usage](docs/USAGE.md) · [Verification](reports/AUDIT.md) · [Release status](reports/CHANNELS.md) · [Security](SECURITY.md) · [UniqueOSS docs](https://uniqueoss.com/docs/ctp)

[![Tests](https://github.com/uniqueopensource/CTP/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/uniqueopensource/CTP/actions/workflows/ci.yml)
[![npm version](https://img.shields.io/npm/v/@uniqueoss/ctp?logo=npm&logoColor=white&label=npm&color=CB3837)](https://www.npmjs.com/package/@uniqueoss/ctp)
[![Docker pulls](https://img.shields.io/docker/pulls/uniqueoss/ctp?logo=docker&logoColor=white&label=docker%20pulls&color=2496ED)](https://hub.docker.com/r/uniqueoss/ctp)
[![GitHub stars](https://img.shields.io/github/stars/uniqueopensource/CTP?logo=github&label=stars&color=F5B301)](https://github.com/uniqueopensource/CTP/stargazers)
[![License](https://img.shields.io/badge/license-MIT%20or%20Apache%202.0-2EA44F)](LICENSE-MIT)

</div>

**npx (Node.js)**

```sh
npx @uniqueoss/ctp --help
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/uniqueopensource/CTP/main/install.ps1 | iex
```

**Windows (Command Prompt)**

```bat
powershell -ExecutionPolicy ByPass -c "irm https://raw.githubusercontent.com/uniqueopensource/CTP/main/install.ps1 | iex"
```

**macOS and Linux (Terminal)**

```sh
curl -fsSL https://raw.githubusercontent.com/uniqueopensource/CTP/main/install.sh | sh
```

Works on a computer without Node.js or Python. Everything it needs comes along. Run it again any time to update.

Then run it. If the command is not found, open a new terminal window first.

```sh
ctp --help
```

**0.1.0 · Protocol 1.0 · MIT OR Apache-2.0**

## Try it

With Node and npm installed, run this example using a fictional address.

```sh
printf 'Email dev@example.test\n' | npx --yes @uniqueoss/ctp@0.1.0 pipe --no-store
```

The output is `Email [[EMAIL_1]]`. The `--no-store` option skips local recovery. For a reversible example with a signed receipt, follow the [file walkthrough](docs/USAGE.md#start-with-a-file).

Prefer a visual example? [Open the playground](https://uniqueopensource.github.io/CTP/) or [download the offline playground](https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/ctp-playground.zip), extract it and open `index.html`. Choose Service logs to see the effect of packing repeated entries. Expand blocks keeps email masks in place. Restore original reveals the address on your device.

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

## Run with Docker

No Node or npm needed. Pipe any text through it:

```sh
echo "Email dev@example.test" | docker run --rm -i uniqueoss/ctp:0.1.0 pipe --no-store
```

## Connect a coding assistant

Use the [client setup page](https://uniqueopensource.github.io/CTP/mcp.html) for Codex, Claude Code, GitHub Copilot CLI, Gemini CLI, VS Code, Cline, Cursor and native desktop downloads. The [MCP Registry](https://registry.modelcontextprotocol.io/v0.1/servers/io.github.uniqueopensource%2Fctp/versions/0.1.0) lists the official npm version. To start a local server over stdio, run the following.

```sh
npx -y @uniqueoss/ctp@0.1.0 mcp
```

The server waits for an MCP client. See the [manual installation guide and tool examples](llms-install.md). A model can receive your prompt before it calls a tool. Run `ctp pipe` locally before sharing sensitive files.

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
| VS Code, Cursor, Windsurf | Install from [Visual Studio Marketplace](https://marketplace.visualstudio.com/items?itemName=uniqueoss.ctp) or [Open VSX](https://open-vsx.org/extension/uniqueoss/ctp) and set `ctp.binary` to a trusted local executable |
| Chrome, Edge, Firefox | Open the local composer before entering sensitive text. [Review privacy and clipboard behavior](https://uniqueopensource.github.io/CTP/privacy.html) |
| Playground | [Try the Wasm app](https://uniqueopensource.github.io/CTP/) or open the downloaded `index.html` locally |
| Node, Python, C, Wasm | [SDK examples](docs/USAGE.md#sdk-examples) and [C header](crates/ctp-ffi/ctp.h) |
| CI | [GitHub Actions Marketplace](https://github.com/marketplace/actions/ctp-context-check) · [Action inputs and permissions](packages/github-action/README.md) |

## Distribution

Use the [GitHub release](https://github.com/uniqueopensource/CTP/releases/tag/v0.1.0) for native executables, the VSIX, browser packages, SDK archives and FFI. [All 35 asset checksums](reports/SHA256SUMS) were verified after download. [Linux integration results](reports/verified-linux.txt) cover the published musl executable.

The [release checklist](reports/CHANNELS.md) links to the published packages and distinguishes store listings from downloadable archives. The WinGet manifest is [under review](https://github.com/microsoft/winget-pkgs/pull/517866). Windows users can download the x64 ZIP directly.

| Channel | Command |
| :--- | :--- |
| Linux x64 | `curl -fLO https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/ctp-0.1.0-x86_64-unknown-linux-musl.tar.gz` |
| Homebrew | `brew tap uniqueopensource/ctp https://github.com/uniqueopensource/homebrewctp.git && brew install uniqueopensource/ctp/ctp` |
| Scoop | `scoop bucket add ctp https://github.com/uniqueopensource/scoopctp.git` then `scoop install ctp/ctp` |
| [npm](https://www.npmjs.com/package/@uniqueoss/ctp) | `npx @uniqueoss/ctp@0.1.0 doctor` |
| [Python](https://pypi.org/project/ctp-protocol/0.1.0/) | `uvx ctp-protocol@0.1.0 pipe` |
| [Cargo](https://crates.io/crates/ctp-cli/0.1.0) | `cargo install --locked ctp-cli --version 0.1.0` |
| [Docker Hub](https://hub.docker.com/r/uniqueoss/ctp) | `docker run --rm -i uniqueoss/ctp:0.1.0 pipe --no-store` |
| [GHCR](https://github.com/orgs/uniqueopensource/packages/container/package/ctp) | `docker run --rm -i ghcr.io/uniqueopensource/ctp:0.1.0 pipe --no-store` |

Check archive hashes against the release checklist before extracting. See [release procedures](docs/RELEASE.md), [contributing](CONTRIBUTING.md) and both [MIT](LICENSE-MIT) and [Apache](LICENSE-APACHE) license texts.

<!-- CONTRIBUTORS:START -->
<h2>Contributors <a href="https://github.com/uniqueopensource/CTP/graphs/contributors"><img src=".github/contributors/count.svg" alt="4" height="20" align="top"/></a></h2>
<p>
  <a href="https://github.com/KPhanindraReddy" title="KPhanindraReddy"><img src=".github/contributors/kphanindrareddy.svg" width="40" height="40" alt="KPhanindraReddy"/></a>
  <a href="https://github.com/durgeshmatam" title="durgeshmatam"><img src=".github/contributors/durgeshmatam.svg" width="40" height="40" alt="durgeshmatam"/></a>
  <a href="https://github.com/claude" title="claude"><img src=".github/contributors/claude.svg" width="40" height="40" alt="claude"/></a>
  <a href="https://github.com/MakaBaka67" title="MakaBaka67"><img src=".github/contributors/makabaka67.svg" width="40" height="40" alt="MakaBaka67"/></a>
</p>
<!-- CONTRIBUTORS:END -->
