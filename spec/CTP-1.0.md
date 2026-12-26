# Context Transport Protocol 1.0

Status: implementer specification, December 2026. The words MUST, SHOULD and MAY use BCP 14 meanings. This specification and its examples are available under MIT OR Apache-2.0. No provider, tokenizer or particular programming language is required.

## 1. Purpose and boundaries

A producer converts a UTF8 document into a readable view. A consumer can use the view without resolving it. An authorized local resolver can reproduce the document exactly while the associated state exists. The model sees less information where a block is folded. Compression here measures prompt length. It does not measure total storage or guarantee equivalent answers. CTP relies on an authenticated transport such as TLS for network privacy.

## 2. Data model

A document is a single valid UTF8 byte string. Preserve BOM, NUL, line endings, whitespace and normalization. Reject invalid UTF8. JSON uses RFC 8259 without BOM. CBOR uses RFC 8949 text keys, unsigned or signed integers and text strings with the same data model. Producers MUST emit one definite object. Readers MUST reject trailing bytes, duplicate known fields, unsupported versions, invalid modes, nonintegral counts and unrecognized mandatory semantics. Limit decoding before allocation. The reference input limit is 16 MiB. Treat compressed upstream bodies and nested data as untrusted.

The normative field types are in [envelope.json](schemas/envelope.json), [receipt.json](schemas/receipt.json) and [policy.json](schemas/policy.json). Media types for explicit envelopes are application/ctp+json and application/ctp+cbor. The wire object contains the following fields.

| Member | Semantics |
| :--- | :--- |
| ctp_version | Literal "1.0" |
| mode | pack, shield, pack+shield or passthrough |
| payload | UTF8 view, possibly empty |
| pointers | Optional array in increasing byte order. Each element contains id, start, end and digest |
| stats | input_bytes and output_bytes count document bytes before and after, excluding framing. est_tokens_in and est_tokens_out count the same strings. savings_pct is a signed integer truncated toward zero from 100 times the difference divided by input tokens, or zero for empty input. masked_count counts occurrences. latency_us is elapsed microseconds, zero if unavailable. content_type identifies the selected engine |
| receipt | Integrity record defined in section 6 |

A local context MAY additionally bind vault_ref, an opaque random identifier of at least 128 bits, to a vault, block store, expiry and envelope. vault_ref MUST NOT be serialized on the wire, sent to a model, placed in a receipt, shared clipboard or audit log. A locally authenticated program can accept this identifier through a private handle. Do not use a pointer as an access credential.

## 3. Transform and inverse

1. Select policy and content type from the original input. In passthrough mode emit it unchanged. Pack alone offers no privacy. Shield alone does no folding.
2. In combined mode apply Shield first. Only the masked document may reach the Pack store. Never expand an unmasked document for a remote peer.
3. Pack chooses disjoint source intervals on Unicode scalar boundaries. Copy intervening bytes unchanged. Replace each selected interval by a readable view containing its marker. Skip replacements that do not reduce length. A whole document is a valid interval. Include its entire replacement, including a preview, in [start,end) byte offsets in the **output**. Views for identical bytes and fixed policy and engine versions MUST be deterministic. Different encoders MAY choose different intervals.
4. Store the exact interval bytes locally under digest, the lowercase 64 digit hexadecimal BLAKE3 hash. The short id is its first eight digits. A short id has only 32 bits. In the same document if two different digests have that prefix, abort packing with a collision error. Always compare the full digest during expansion. IDs are scoped to an envelope.
5. A marker contains ASCII @ref: followed by the id. Examples are `[... 142 lines omitted | expand: @ref:a4f2c91e ...]` and `/* @ref:a4f2c91e (48 lines) */`. Literal markers have no effect outside indexed intervals. Resolve the envelope by checking its payload hash, offset order, UTF8 boundaries, marker, id and digest, copying gaps and substituting verified bytes exactly once. Never recursively interpret resolved content. Missing data, overlaps, excessive expansion, ambiguous ids or expiry MUST fail with no partial result.
6. Inverse Shield runs after expansion. Validate the input digest after complete restoration. The invariant is restore(transform(x), local_state) = x byte for byte. Do not claim recoverability after deletion. A request for a specific block returns only its local stored bytes, without unmasking.

## 4. Shield profile

Token syntax is two opening brackets, TYPE, underscore, an unsigned positive decimal ordinal without leading zeros and two closing brackets. TYPE matches [A-Z][A-Z0-9_]*. Types include KEY, EMAIL, IPV4, IPV6, PHONE, SSN, CC, JWT, URL_INT, DB_URI, IBAN, CUSTOM and LIT. Number each type independently from one in first occurrence order. The same bytes keep one token across the session. New sessions start empty. Literal token prefixes MUST be escaped with LIT mappings. Resolve token strings in one pass only. Unknown tokens remain literal. A stream decoder MUST buffer incomplete UTF8 and possible token prefixes across chunks and flush incomplete literals unchanged at EOF. Bound prefix retention and reject invalid UTF8. Maintain independent decoders per output stream, choice and field.

Select candidate intervals before rewriting. Merge overlapping protected intervals to their union so a less specific rule cannot expose part of another match. Prefer a specific detector over entropy for coincident candidates. Never allow an email domain exception to exempt an enclosing credential. Validate cards with Luhn and IBAN with mod 97. A disabled detector provides no protection. A fail closed policy MUST stop dispatch on invalid rules, storage errors or violated hard budgets. Pattern matching cannot guarantee discovery of all private data. Treat restored model replies as untrusted local display data. Never automatically dispatch restored text to tools. Local unshield tools require explicit trust.

## 5. Profiles and policy

The optional ctp.toml is decoded as the object in policy.json. Unknown configuration fields fail validation. Defaults are shown in the example at repository root. A policy identifies its revision with id. Pack min_bytes, max_tokens (zero means unlimited), content_type, preserve regexes, globs and focus names control folding. Preserve rules take priority over the budget. Implementations MAY retain more surrounding text. JSON arrays may be rendered as schema and rows. Code retains declarations and folds bodies. HTML retains visible text. Logs keep warning and error traces. Tables retain representative rows. Text folds duplicates. These views are model context, never executable substitutes. Shield supports disabled categories, domain exceptions, custom expressions, entropy threshold and ttl_secs. Receipt signing keys and audit files are local paths in trusted policy only. A host MUST prevent untrusted projects from choosing its signing keys or log paths.

The portable estimate is ceil(UTF8 bytes / 4). Hosts MAY provide exact cl100k_base and o200k_base counts separately. Compare the same tokenizer on both sides. A budget failure MUST block in closed mode. Warn mode may report an overrun without trimming data.

## 6. Receipt

hash_in, hash_out and policy_hash are lowercase hexadecimal SHA256 of the exact original bytes, payload bytes and exact policy source bytes (empty for built in defaults). policy_id is a public revision label. timestamp_rfc3339 is UTC. mode, input_bytes, output_bytes, est_tokens_in, est_tokens_out, masked_count and pointers_hash bind the operation, counts and ordered index. pointers_hash uses SHA256 of the canonical JSON array, empty array if omitted. No path, literal match or document text is included.

Canonicalize by omitting signature_ed25519, recursively sorting object keys and encoding compact UTF8 JSON without extra escapes or whitespace using RFC 8785 for this restricted schema. All keys are ASCII, all numbers nonnegative safe integers. Sign those bytes directly with Ed25519. Encode the 64 signature bytes in lowercase hex. Public keys are 32 bytes encoded as lowercase hex. Reject unexpected fields, malformed signatures and key mismatches. Verification MUST use an independently trusted public key and reject unsigned records when a key is required. An unsigned receipt supports comparison to independently supplied bytes only. Verifying a signature authenticates the signer's assertions. It cannot establish detector quality, freshness or execution by trusted code. Hashes of predictable inputs can disclose guesses. Keep receipts private when needed.

## 7. Transport

Negotiate Accept-Encoding: ctp only between CTP peers. A peer selecting Content-Encoding: ctp transmits the JSON envelope by default, or CBOR by explicit agreement. Use Vary: Accept-Encoding. Return 415 on unsupported coding and 406 if no acceptable response exists. Provider APIs that expect ordinary JSON receive only rewritten text fields and no CTP content coding. Local responses may include these advisory headers.

```http
X-CTP-Version: 1.0
X-CTP-Mode: pack+shield
X-CTP-Receipt: <unpadded base64url of compact receipt JSON>
X-CTP-Stats: in=42810;out=9420;masked=3;ms=2.8
```

Here in and out are bytes. Limit header sizes. Never put raw values in headers. SSE adapters parse complete data events, restore text deltas and reserialize JSON before delivery, preserving framing and termination. Opaque binary media is outside this text profile. Use loopback binding and reject foreign origins. Local health and aggregate statistics use GET /ctp/health and /ctp/stats. POST /ctp/expand takes a scoped id and digest or a validated envelope and returns masked content. MCP tools use tools/call and text results. The reference profile offers ctp_pack, ctp_expand, ctp_shield, ctp_unshield, ctp_stats and ctp_verify_receipt. Scope stores by principal and reject untrusted unshield operations.

## 8. Errors and conformance

Use errors for invalid input (400), forbidden capability (403), missing or expired state (404), integrity failure (409), excessive size (413), or policy denial (422). Never echo source text in diagnostics. CLI codes are 0 success, 1 operational failure, 2 policy denial, 3 integrity failure. Audit only counts, categories, hashes and times. A conforming reader MUST implement section 3 independent of folding heuristics. Test each file in vectors with fresh state. expected is an exact payload, contains is a required substring and digest is a required full block digest. split exercises each byte boundary. block expects policy denial. Receipt vectors use independent expected hashes. Profiles should publish measured limits and engine versions.
