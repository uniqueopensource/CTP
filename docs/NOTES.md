CTP 0.1.0 brings local masking, reversible context packing and optional Ed25519 receipts to the command line and a shared Rust library.

### Get started

1. Download the `ctp-0.1.0` archive for your operating system and CPU. Use the Windows zip on Windows, the Apple archive on macOS and the musl archive for a standalone Linux executable.
2. Check the archive digest against `SHA256SUMS`. Extract the binary, then run `ctp doctor`.
3. Try `ctp pipe sample.txt` on a file with invented data. Review the output before copying it into a model.

To try it in a browser, unzip `ctp-playground.zip` and open `index.html`. The demo runs locally. The VSIX, browser bundles, SDK archives, Wasm modules, C libraries and package manager manifests are separate downloads.

[Usage guide](https://github.com/uniqueopensource/CTP/blob/v0.1.0/docs/USAGE.md) · [Security boundaries](https://github.com/uniqueopensource/CTP/blob/v0.1.0/SECURITY.md) · [Protocol](https://github.com/uniqueopensource/CTP/blob/v0.1.0/spec/CTP-1.0.md)

### Before sharing

Pack can leave private values visible. Pipe applies Shield first. Rules can miss sensitive text. A model cannot see omitted blocks. Keep the original file and retain local state until you finish restoring. Test provider integrations with invented examples before using real material.
