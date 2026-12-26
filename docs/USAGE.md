# Local usage

[Illustrated guide](https://uniqueopensource.github.io/CTP/CTPguide.pdf) · [38 second demo](https://uniqueopensource.github.io/CTP/demo.html) · [Get CTP](../reports/CHANNELS.md)

## Start with a file

Run `ctp init` once in an empty project directory. The command writes a local policy file and reports the public key path. Supply the policy explicitly to enable signing. Use file paths that do not already exist for new output. Plain text goes to stdout. Diagnostics and the local session handle go to stderr. All commands accept `--json`, `--quiet` and `--policy PATH`. Protocol transports keep their required framing.

```sh
printf 'Contact ops@example.test\n' > sample.txt
ctp pipe sample.txt --policy ctp.toml --json --receipt proof.json -o context.json
ctp unpack context.json -o restored.txt
cmp sample.txt restored.txt
ctp verify proof.json --pubkey "$HOME/.ctp/signing.pub" --input sample.txt
```

The receipt output hash covers only the transformed payload. To check it with `--output` use the raw output without a trailing newline or JSON envelope. Signed verification requires the public key. An unsigned receipt requires at least one comparison file. The signature covers the hashes, mode, revision, byte and token counts, mask count, reference index digest and time.

| Command | Use |
| :--- | :--- |
| `ctp pack file` | Reversible packing alone. Sensitive values may remain |
| `ctp shield file` | Print only masked text. Keep the local session handle |
| `ctp unshield reply.txt --session ID` | Restore known placeholders in an arbitrary local reply |
| `ctp pipe file --json` | Apply Shield first, then Pack. Produce a wire envelope |
| `ctp unpack file` | Restore an envelope or a uniquely identified Pack result |
| `ctp unpack --session ID --reference 1234abcd < /dev/null` | Read one block. Pipe blocks remain masked |
| `ctp diff before after` | Compare bytes, detections, cl100k and o200k counts |
| `ctp bench --json` | Print exact cl100k results for the seven workloads |
| `ctp stats --live` | Read cumulative local counters. Press q to exit |
| `ctp doctor` | Check the local store, current architecture, supplied policy and port 7700 |
| `ctp receipt verify proof.json --pubkey key.pub` | Check a signed receipt offline |
| `ctp proxy --port 7700` | Serve the local proxy |
| `ctp wrap -- command arg` | Give a child process local API base URLs |
| `ctp mcp` | Serve six local tools on stdio |
| `ctp mcp --port 7710` | Serve Streamable HTTP at /mcp |
| `ctp mcp-wrap -- command arg` | Wrap a local MCP server and filter tool result strings |

Use `--exact` with text transforms to add cl100k and o200k counts in the local diagnostic stream. Default envelope counts are estimates. `--cbor` writes or reads binary envelopes. `--no-store` skips session persistence and prevents later recovery. An ambiguous raw view requires its original session ID. For Shield and Pipe raw results always supply the ID. Exit codes are 0 for success, 1 for operational failure, 2 for policy denial and 3 for failed integrity checks. Wrapped programs pass through their own status.

CTP_USD_PER_MILLION configures the price used by stats. The default of one US dollar per million estimated tokens is an illustrative assumption. Savings exclude network charges, follow up expansion, cache discounts and provider billing differences.

## Model proxy

```sh
ctp proxy --policy ctp.toml
```

| API | Local address | Trusted override |
| :--- | :--- | :--- |
| OpenAI | http://127.0.0.1:7700/v1/chat/completions or /v1/responses | CTP_OPENAI_UPSTREAM |
| Anthropic | http://127.0.0.1:7700/v1/messages | CTP_ANTHROPIC_UPSTREAM |
| Gemini | http://127.0.0.1:7700/v1beta/models/NAME:generateContent | CTP_GEMINI_UPSTREAM |
| Ollama | http://127.0.0.1:7700/api/chat or /api/generate | CTP_OLLAMA_UPSTREAM |

The proxy processes JSON string values and forwards a JSON request. Ordinary provider traffic does not use CTP content encoding. Credentials in approved authentication headers travel to that provider. The header receipt covers the incoming JSON body and the outgoing serialized body. Its time is local transform work. Each request has its own vault.

For a local protocol exchange, POST UTF8 text to /ctp/transform with Accept-Encoding set to ctp. Use Accept application/ctp+cbor for CBOR. The endpoint returns a masked envelope. POST one pointer object from its index to /ctp/expand to retrieve the masked block while available. GET /ctp/health and /ctp/stats return JSON. This service caps block storage at 64 MiB and 1024 entries. Only model response strings are restored automatically. Always review a restored reply before sharing it.

## MCP

Use the [client configurator and native desktop downloads](https://uniqueopensource.github.io/CTP/mcp.html) or the [manual setup guide](../llms-install.md).

The modern transport accepts the version 2026-07-28 using server/discover, tools/list and tools/call. HTTP checks MCP-Protocol-Version and Mcp-Method headers against the body and Mcp-Name for tools/call. Supply the version, client information and capabilities in params._meta. A legacy initialize response is available for stdio clients. Use one local server per trust boundary. The unshield tool is disabled unless explicitly enabled for a trusted local client.

```json
{"mcpServers":{"ctp":{"command":"ctp","args":["mcp"]}}}
```

The pack tool includes masking before folding. ctp_expand takes an id. ctp_verify_receipt takes a receipt JSON string and public key in hex. Text commands take a text argument. ctp_stats needs no arguments. The transparent wrapper processes tool result strings. Binary attachments and protocol metadata are outside its coverage.

## SDK examples

```js
import {pipe, unpack, unshield} from '@uniqueoss/ctp'
const result = pipe('Contact dev@example.test')
console.log(result.payload)
const original = unpack(result)
const reply = unshield('Ask [[EMAIL_1]]', result)
```

Set CTP_BIN to a trusted binary path in a source checkout. The Node SDK stores the local handle on a nonenumerable property. Keep the original object until you have restored the text.

```python
from ctp_protocol import Session
ctx = Session()
view = ctx.pipe("Contact dev@example.test")
assert ctx.unpack(view) == "Contact dev@example.test"
```

Python adapters accept text chats through Session.openai, Session.anthropic and Session.langchain. The first two transform the messages argument. Other keyword arguments pass through. The adapters expect synchronous text responses. The uvx entry point is ephemeral.

```js
import init, {Session} from '@uniqueoss/ctp-wasm'
await init()
const seconds = () => Math.floor(Date.now() / 1000)
const local = new Session('', seconds())
const view = local.transform('hello', 'pack+shield', seconds())
console.log(local.unpack(view, seconds()))
local.free()
```

WASI reads newline delimited JSON requests with mode and text or mode unpack and envelope. Its process owns the state and uses a fixed logical time of zero for reproducible runs. End the process to clear it. For C use the header and smoke program in crates/ctp-ffi. A null result signals failure. Every returned string must be released exactly once. Never use the same session from concurrent foreign calls.
