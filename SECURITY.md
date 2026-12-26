# CTP security model

Use fake data when evaluating CTP. Send reports privately to contact@uniqueoss.com with a minimal synthetic example, platform and version. Never send keys, profiles, vaults, user data or restored replies.

## Trust boundary

The CLI, editor, browser, Python runtime and host OS are trusted. The supported service configuration is one user on a trusted local machine. A model, document, MCP tool and remote provider may all be untrusted. Treat tool content as data. Review a restored answer before copying, executing or sending it anywhere.

Pack can retain private values. Choose pipe for combined masking and packing. Shield is a set of pattern rules, with incomplete coverage. An allowlisted domain, disabled detector, obfuscated or incomplete value, data encoded into media, unexpected identifier, short secret or unsupported script can pass through. Check the result before sending it. Fail closed covers invalid policy and configured limits. It cannot identify every secret.

## Storage and keys

The default directory is ~/.ctp or the user profile equivalent. CTP_HOME overrides it. Keep this directory accessible only to the account that runs the CLI. Unix directories must be private. Windows inherits the user profile ACL. The local storage key and Ed25519 signing seed are separate files. A user who can read that directory can decrypt stored sessions and sign receipts. Vault records and blocks are encrypted together in SQLite with AES 256 GCM, a random 96 bit nonce and the session identifier as associated data. Database indices and cumulative statistics are metadata.

TTL defaults to 1800 seconds and is checked at use. Expired database records are removed during the next store operation. In memory vault values are zeroized when the vault is dropped or expiry is checked. Backups, swap, allocator copies, clipboard, host strings, crash dumps, shell history and previously written files are outside that protection. No physical erasure guarantee is provided.

Pass only trusted local policy files with `--policy`. This prevents a repository from selecting a key or audit path merely by including a file. Review custom regex cost, output paths and device permissions. Choose a public policy identifier. Never put private information in this identifier. Local session identifiers are printed to stderr unless quiet mode is used. Keep stderr private.

## Transport

The proxy and MCP HTTP service bind only to 127.0.0.1, check the Host header and reject browser Origin headers. Any local process with access to that port is inside the trust boundary. Do not expose these services over a LAN or to different users. Avoid shared workers. The MCP process keeps one vault for its lifetime or until expiry. The unshield tool is denied by default. Only use `--allow-unshield` with a trusted local client that will keep restored values off the network.

Provider authorization headers and query parameters are passed to the intended provider as necessary for authentication. They are outside text masking. Do not put private context in URLs or headers. The proxy trusts its configured upstream destinations. Redirects are disabled. Only use overrides controlled by the account owner. Responses are restored for display text. Some clients may automatically send a response back to a model. Test the full client workflow with synthetic data before use. Request routing depends on clients respecting base URL overrides. HTTPS remains required between network peers.

In a browser, the page can already observe anything typed into its own prompt. Use the local composer or the offline playground before inserting text. Content scripts cannot guarantee interception of all site events. Never treat the extension as an isolation boundary against a hostile page. Restore copies sensitive content to the local clipboard. Do not use synchronized clipboard services for secrets.

## Evidence

The receipt contains digests, counts, time, mode, signature when configured, policy revision and a digest of the reference index. Public hashes permit equality tests and guesses of low entropy inputs. Keep receipts private when this matters. Pin trusted public keys independently. Unsigned checks compare supplied content only. Signed checks authenticate the assertions of the key holder. Neither establishes semantic fidelity or independent attestation. The short pointer alone has 32 bits and is insufficient for identity or authorization.

## Release controls

Never commit a private key, credentials or local session storage. External release steps require an explicit workflow dispatch, channel, confirmation text and the applicable protected credentials or identity federation. Configure required reviewers for the release environment. Never run untrusted PR code with publishing credentials. Use a reviewed Action commit and a trusted binary. Keep PR comments disabled on untrusted jobs.
