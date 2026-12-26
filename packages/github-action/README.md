# Check context with CTP

The Action can scan tracked text, mask a file, pack a masked view, verify signed receipts or run the benchmark. This example pins CTP 0.1.0 and scans a single file. Choose a path that exists in your project.

```yaml
name: Check prompt
on: pull_request
permissions:
  contents: read
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          persist-credentials: false
      - uses: uniqueopensource/CTP@1cc3a0c08491de427b79e3883e05446af0415984
        with:
          mode: scan
          path: prompts/example.txt
          fail-on-secret: 'true'
```

Use a trusted CTP executable installed outside the checkout via the `binary` input for untrusted contributions. With no binary input the Action uses npx and the npm package for 0.1.0. Keep credentials out of pull request jobs.

| Mode | Behavior |
| :--- | :--- |
| `scan` | Report counts. Omit `path` to check tracked text files. Review detections locally |
| `shield` | Write an envelope with recognized values masked |
| `pack` | Mask first, then fold repeated material. The Action uses `--no-store` so retain your original |
| `verify-receipt` | Set `public-key` to a trusted public key file outside the checkout. Without `path` the Action looks for tracked `.ctp.receipt.json` files. It fails if none are found |
| `bench` | Write the bundled benchmark table to the step summary |

For `scan`, `pack` and `shield`, detections fail the step by default. Set `fail-on-secret` to `'false'` for reporting only. Inspect the `directory` output privately on the runner. Masking can miss sensitive data. Never upload these envelopes automatically.

Comments are off by default. An optional summary requires `comment` set to `'true'`, a `token` with pull request write access, and a trusted pull request event. [See all inputs](../../action.yml) and [local release test results](../../reports/actionchecks.txt).
