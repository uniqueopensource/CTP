# CTP for coding assistants

This plugin starts the public `@uniqueoss/ctp@0.1.0` package with npx and communicates over standard input and output. Install Node.js 20 or newer. No CTP account or API key is required.

For Claude Code use `/plugin marketplace add uniqueopensource/CTP` then `/plugin install ctp@uniqueoss-ctp`. For Copilot CLI use `copilot plugin marketplace add uniqueopensource/CTP` then `copilot plugin install ctp@uniqueoss-ctp`.

Restart the client and try `ctp_shield` on `dev@example.test`. Expect `[[EMAIL_1]]`. Text already in a conversation may have been sent to the model. Run `ctp pipe` outside the client for private originals. Local restoration is blocked by default. Review the [setup instructions](https://uniqueopensource.github.io/CTP/mcp.html) before working with private data.
