# Maintaining CTP releases

For CTP 0.1.0 see the [published packages and outstanding reviews](../reports/CHANNELS.md). This guide describes the prerequisites for a release. Do not upload a new build under a version already published. Update pinned versions, checksums and confirmation text for the next release.

Normal checks have read access. The release workflow defaults to packaging only. Review data handling, the audit report and account ownership before approving external distribution. Configure reviewers for the GitHub release environment. The only publishing job accepts a manual request on main in uniqueopensource/CTP with publish enabled, the intended channel selected and the exact confirmation text `PUBLISH CTP 0.1.0`.

Every channel runs CI and the native build matrix first. Keep the source commit fixed across releases. Review the staging checksums for that run. Confirm ownership of each registry name before using a channel. A partial publication is not transactional. Inspect the registry for existing versions before a retry.

| Destination | Packaging or publication path | Prerequisite or check |
| :--- | :--- | :--- |
| GitHub Releases | github channel publishes GHCR and packages seven native targets and common artifacts with SHA256SUMS | Confirm visibility and selected commit |
| crates.io | crates channel publishes core, benchmark dependency, then CLI | Configure CARGO_REGISTRY_TOKEN and verify names |
| npm | npm channel publishes five native resolver packages, Wasm, then the JS SDK | Configure NPM_TOKEN for uniqueoss |
| PyPI | python channel publishes compiled wheels | Configure trusted publishing for ctp-protocol |
| Docker Hub | containers channel publishes uniqueoss/ctp | Supply DOCKERHUB_USER and DOCKERHUB_TOKEN |
| GHCR | github or ghcr channel publishes ghcr.io/uniqueopensource/ctp | Permit packages write for the workflow |
| MCP Registry | mcp channel uses GitHub OIDC and signed publisher binaries | Publish npm first, validate registry ownership |
| Visual Studio Marketplace | editors channel uses the packaged VSIX | Configure VSCE_PAT |
| Open VSX | editors channel reuses the VSIX | Configure OVSX_PAT and publisher rights |
| Homebrew | distribution.zip contains the rendered formula | Install ctp.rb in the controlled tap after checking actual hashes |
| Scoop | distribution.zip contains ctp.json | Place the tested manifest in the controlled bucket |
| WinGet | distribution.zip contains UniqueOSS.CTP.yaml | Validate on Windows and follow the official submission process |
| GitHub Actions Marketplace | action.yml at repository root and a separate action archive | Review marketplace terms and create the listing manually |
| Chrome | ctp-chrome.zip | Test in a clean profile and submit the privacy disclosure |
| Edge | ctp-edge.zip | Test the bundle and finish store review |
| Firefox | ctp-firefox.zip | Include reproducible sources in the review process |
| Firebase Hosting | Copy dist/web/ctp into the existing site's public directory | Use its existing deployment pipeline, preserving all other routes |
| C ABI | FFI archive per target includes header and available native libraries | Check ABI and platform signatures |

The formula contains verified digests for 0.1.0. Use `python3 scripts/manifests.py artifacts` after staging all target archives to produce the self contained formula and Windows manifests. It refuses to invent checksums for absent binaries. Each CLI archive contains the executable at its root. The musl FFI target produces a static library. The glibc target also supplies a shared library.

## Local packaging

```sh
cargo build --release --locked -p ctp-cli -p ctp-ffi
scripts/wasm.sh
npm ci
npm test
npm run package
maturin build --release --locked -m crates/ctp-py/Cargo.toml --out dist
```

The standalone firebase.json is for testing a dedicated site. Do not replace the existing UniqueOSS Hosting release with only this directory. The Docker Compose file uses the Linux host network so the service can stay on loopback. Both images are below 15 MB compressed and above 15 MB when unpacked. A compressed binary archive and the unpacked container have different sizes.

The scheduled benchmark is triggered by release publication or manual dispatch. For local regeneration run `target/release/ctp bench --json > reports/bench.json` followed by `python3 scripts/readme.py`. Keep machine, corpus, timer scope, outliers and any failed targets visible.

## Publish from the verified GitHub release

The second workflow, `distribute.yml`, lets a maintainer select one destination after the release. It checks out the tagged commit by SHA, pins the checksum list, downloads exactly the required assets and verifies them. It has the same confirmation phrase as the release workflow. The npm path stages all seven packages for review. A maintainer must approve the staged versions before the MCP publication. Cargo packaging uses the original tagged source. The registry credentials are restricted to the selected step. Revoke temporary grants after the release.
