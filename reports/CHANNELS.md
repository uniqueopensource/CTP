# Where to get CTP 0.1.0

Checked on 26 December 2026. [Try the playground](https://uniqueopensource.github.io/CTP/) · [Watch the short demo](https://uniqueopensource.github.io/CTP/demo.html) · [Follow the guide](https://uniqueopensource.github.io/CTP/CTPguide.pdf)

The [release](https://github.com/uniqueopensource/CTP/releases/tag/v0.1.0) uses [commit 1cc3a0c](https://github.com/uniqueopensource/CTP/commit/1cc3a0c08491de427b79e3883e05446af0415984). The [build](https://github.com/uniqueopensource/CTP/actions/runs/51905304329) and [download checks](downloads.txt) cover all 35 files in [SHA256SUMS](SHA256SUMS). The links below identify the versions checked. A downloadable archive, an accepted store listing and a test on a specific device are separate checks.

## Published software

| Channel | Evidence for this version |
| :--- | :--- |
| [GitHub Releases](https://github.com/uniqueopensource/CTP/releases/tag/v0.1.0) | Seven CLI archives. Linux x64 and ARM64 with musl or glibc, macOS x64 and ARM64, Windows x64. [Linux musl run](verified-linux.txt) |
| [Rust CLI](https://crates.io/crates/ctp-cli/0.1.0), [core](https://crates.io/crates/ctp-core/0.1.0), [bench](https://crates.io/crates/ctp-bench/0.1.0) | All three published on [crates.io](https://github.com/uniqueopensource/CTP/actions/runs/51906605055). CLI installed from the registry and exercised on Linux |
| [npm CLI and SDK](https://www.npmjs.com/package/@uniqueoss/ctp) | Version 0.1.0 and five native packages. [Linux x64 integration output](npm-integration.txt) covers JSON, CBOR, signed receipts, six local API routes and MCP |
| [npm Wasm](https://www.npmjs.com/package/@uniqueoss/ctp-wasm) | All 39 [vectors](../spec/vectors) passed with the published Wasm package. [Results](webchecks.txt) |
| [WASI](https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/ctp-wasi.wasm) | Download checksum matched and the stdin test passed under Node |
| [PyPI](https://pypi.org/project/ctp-protocol/0.1.0/) | [Five wheels](https://github.com/uniqueopensource/CTP/actions/runs/51905664897). The Linux x64 package passed local round trip and adapter checks |
| [C interface](../crates/ctp-ffi/ctp.h) | Seven FFI archives in the release. A compiled Linux C client passed. Direct bindings in Go, Swift, C# and Kotlin were not tested |
| [Docker Hub](https://hub.docker.com/r/uniqueoss/ctp) | [Image build](https://github.com/uniqueopensource/CTP/actions/runs/51906892138) for Linux amd64 and arm64, `uniqueoss/ctp:0.1.0` |
| [GitHub Container Registry](https://github.com/orgs/uniqueopensource/packages/container/package/ctp) | Public `ghcr.io/uniqueopensource/ctp:0.1.0` for both Linux architectures. The unpacked layers exceed 15 MB |
| [MCP Registry](https://registry.modelcontextprotocol.io/v0.1/servers/io.github.uniqueopensource%2Fctp/versions/0.1.0) | Active entry for `io.github.uniqueopensource/ctp`. The npm CLI listed six tools over stdio |
| [Visual Studio Marketplace](https://marketplace.visualstudio.com/items?itemName=uniqueoss.ctp) | Public 0.1.0 listing. Install the CLI separately. [Editor checks](webchecks.txt) use a simulated editor |
| [Open VSX](https://open-vsx.org/extension/uniqueoss/ctp) | Public 0.1.0 listing. The downloaded VSIX matched the GitHub release digest |
| [Homebrew tap](https://github.com/uniqueopensource/homebrewctp) | Public formula in the project tap. Archive digests checked. Native installation on macOS remains untested |
| [Scoop bucket](https://github.com/uniqueopensource/scoopctp) | Public Windows manifest in the project bucket. ZIP digest checked. Windows installation from Scoop remains untested |
| [UniqueOSS docs](https://uniqueoss.com/docs/ctp) and [GitHub Pages](https://uniqueopensource.github.io/CTP/) | Public documentation and local Wasm playground. [Desktop and mobile checks](webchecks.txt) used the offline build |
| [GitHub Actions Marketplace](https://github.com/marketplace/actions/ctp-context-check) | CTP context check is listed under Security and Continuous integration. [Action inputs](../action.yml). [All five modes](actionchecks.txt) passed locally with the downloaded archive. No PR comment was sent |

## MCP downloads and integrations

The [MCP setup page](https://uniqueopensource.github.io/CTP/mcp.html) provides client configuration and five unsigned desktop downloads. The browser prepares each bundle locally using the published native package and compares both input and output to recorded hashes. [Bundle digests](../docs/MCPB-SHA256SUMS) · [Client and archive checks](mcpcheck.txt)

| Integration | Scope of verification |
| :--- | :--- |
| MCP SDK | Version 1.32.3 listed all tools, checked masking and expansion, enforced default denial of restoration, accepted a signed receipt and rejected a changed count |
| Native MCPB | Verified the five manifests using MCPB 2.1.2 and compared their executables byte for byte to the npm archives. The extracted Linux x64 executable passed the client tests. GUI installation remains unverified |
| GitHub Copilot CLI | The local plugin was discovered as CTP 0.1.0. Both Agent Plugins 1.0 schemas passed |
| Claude Code | The CLI validated the [UniqueOSS catalog](../.claude-plugin/marketplace.json) and [plugin](../plugins/ctp). Third party marketplace review is separate |
| Gemini CLI | A [root extension manifest](../gemini-extension.json) uses the pinned npm launch command. The repository has the discovery topic. Automatic gallery inclusion remains unconfirmed |
| Codex, Cline, Cursor and VS Code | Client instructions and copyable configuration. Individual interactive installations remain unverified |

The [hosted MCP release run](https://github.com/uniqueopensource/CTP/actions/runs/51947474772) rebuilt all five bundles, verified the published checksums and ran the extracted Linux server with the MCP SDK. The package checks also run on changes to the MCP release scripts.

## Discovery and preservation

* [Software Heritage request 2810788](https://archive.softwareheritage.org/api/1/origin/save/2810788/) was accepted for processing. An archive snapshot still needs confirmation.
* IndexNow returned HTTP 202 for the five public entries in the [sitemap](https://uniqueopensource.github.io/CTP/sitemap.xml). This response confirms receipt only.

## Store and catalog checks

| Destination | Evidence and remaining step |
| :--- | :--- |
| [WinGet](https://github.com/microsoft/winget-pkgs/pull/517866) | Manifest submission open. Microsoft requested the [contributor agreement](https://github.com/microsoft/winget-pkgs/pull/517866#issuecomment-8089272915). Pending acceptance and catalog publication |
| [Chrome ZIP](https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/ctp-chrome.zip) | [Automated run](https://github.com/uniqueopensource/CTP/actions/runs/51943864713) loaded the released extension in Chromium and tested masking on six offline forms. Chrome Web Store publication unconfirmed |
| [Edge ZIP](https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/ctp-edge.zip) | Identical archive to Chrome. Manifest and icons checked. Edge runtime and store publication unconfirmed |
| [Firefox ZIP](https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/ctp-firefox.zip) | Firefox manifest and archive checks passed. Firefox runtime, signing and store publication unconfirmed |

Test with invented examples first. Pages can read what you type into their fields. Review [extension privacy](https://uniqueopensource.github.io/CTP/privacy.html), [security boundaries](../SECURITY.md) and the [full verification record](AUDIT.md) before handling private data.

## Repeat the release checks

Use a clean working directory for downloaded files. Compare hashes with the release before running downloaded code. From the repository root with the archive and a trusted native executable available, run the following commands.

```sh
python3 scripts/action_release_test.py /path/to/ctp-action.zip /path/to/ctp
python3 scripts/integration.py /path/to/ctp
```

The [browser workflow](../.github/workflows/browser.yml) downloads the three browser archives, verifies their digests and uses an isolated Chromium profile. It fulfills page requests with simple offline forms. No provider login, real prompt or live model request participates in this test. The [Wasm vector runner](../scripts/wasm_vectors.mjs) uses whole messages. Rust tests cover byte boundaries separately.
