# Install the CTP MCP server

CTP runs locally over standard input and output. [Pick your client](https://uniqueopensource.github.io/CTP/mcp.html) for the matching configuration. Use a single installation method per client. CTP needs no service account, access token or private network endpoint.

## Connect a client

Use Node.js 20 or newer and npm with optional dependencies enabled. The first launch may download the SDK and your native binary. Review the public [npm package](https://www.npmjs.com/package/@uniqueoss/ctp) or [release checksums](reports/SHA256SUMS) first. For an offline client install a verified native executable separately.

Merge the `ctp` entry into the existing `mcpServers` object in a client such as Cline or Claude Desktop. Preserve existing entries. In VS Code use `servers` as the outer key and include `"type": "stdio"` inside the CTP object.

```json
{
  "mcpServers": {
    "ctp": {
      "command": "npx",
      "args": ["-y", "@uniqueoss/ctp@0.1.0", "mcp"]
    }
  }
}
```

If the host cannot find npx, use an absolute path to the installed CTP executable as the command and `["mcp"]` for the arguments. On Windows the executable is `ctp.exe`. A silent terminal after starting `ctp mcp` is expected. It waits for protocol input.

| Client | Installation |
| :--- | :--- |
| Codex CLI | `codex mcp add ctp -- npx -y @uniqueoss/ctp@0.1.0 mcp` |
| Claude Code | `claude mcp add --transport stdio ctp -- npx -y @uniqueoss/ctp@0.1.0 mcp` |
| Gemini CLI | `gemini extensions install https://github.com/uniqueopensource/CTP --ref=main` |
| GitHub Copilot CLI | `copilot plugin marketplace add uniqueopensource/CTP` then `copilot plugin install ctp@uniqueoss-ctp` |
| Claude Code using the project catalog | `/plugin marketplace add uniqueopensource/CTP` then `/plugin install ctp@uniqueoss-ctp` |
| Desktop app with MCPB support | Choose the matching platform on the [download page](https://uniqueopensource.github.io/CTP/mcp.html). Review the unsigned bundle, publisher and checksums before installing |
| Docker | Use `docker` with the arguments `run --rm -i uniqueoss/ctp:0.1.0 mcp` in the client |

The catalogs above are maintained by UniqueOSS. They reference the pinned npm version. The main branch can change. Review the configuration before installing it. The desktop download page fetches the selected native archive directly from npm, checks its pinned SHA256, builds the desktop archive in memory and verifies the resulting [bundle digest](docs/MCPB-SHA256SUMS).

## Check the installation

Restart the client, inspect its tools and try invented data. For example, call `ctp_shield` with `{"text":"dev@example.test twice dev@example.test"}`. Expect `[[EMAIL_1]] twice [[EMAIL_1]]`. If launching fails, try `npx -y @uniqueoss/ctp@0.1.0 doctor` in a terminal and check the executable path. Do not paste real credentials into a model to test masking.

| Tool | Arguments | Expected behavior |
| :--- | :--- | :--- |
| `ctp_shield` | `text` | Consistent placeholders in this session |
| `ctp_pack` | `text` | Masked text with local references when useful |
| `ctp_expand` | `id` | The corresponding masked block in the same process, until expiry |
| `ctp_stats` | None | Local totals |
| `ctp_verify_receipt` | `receipt` as a JSON string and trusted `pubkey` in hex | A valid signature returns `verified` |
| `ctp_unshield` | `text` | Denied by default. Keep it disabled for model clients |

A model may receive text before invoking tools. For an original that must stay on your machine, run `ctp pipe file.txt` locally first and inspect the output. Keep the session handle private. Read the [usage guide](docs/USAGE.md) and [security model](SECURITY.md). To remove the server, remove its entry or uninstall the plugin through the same client and restart it.
