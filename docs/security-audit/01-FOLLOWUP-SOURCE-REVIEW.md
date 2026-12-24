# Concat Security Audit — Follow-up Source Review

- Review date: 2026-12-24 (WIB)
- Target repository for audit records: `sabathuza/Concat-Audit-Fork`
- Source reviewed: upstream `jub0t/Concat`, default branch `main` at time of inspection.
- Important scope distinction: this is a follow-up review of current upstream `main`, not proof that every observation matches release `v0.2.14`. The v0.2.14 tag resolves to commit `ef21b1520bb72fd49f6db26191f80784f0ab491f`, but the GitHub Contents fetcher did not resolve source paths when addressed by that tag commit. Re-check exact tagged files before attributing main-branch details to the APK release.

## 1. Confirmed: configurable Hub accepts plaintext HTTP

**Status:** CONFIRMED RISK / patch not applied.

File: `src/crates/concat-host/src/account.rs`  
Observed source blob on upstream main: `43ae04b0dbc6f3cfd9b13b95d439c497a711fe06`  
Fork file observed: `src/crates/concat-host/src/account.rs`, blob `f474b3a1b4fb2260bf72fdabfc55aa6423c621de`.

`Hub::new()` reads `CONCAT_HUB` and accepts either `http://` or `https://`. The default Hub is HTTPS. Hub requests attach an Authorization Bearer header when a token is present and use `Trust::System`.

Impact: if a user/build environment points `CONCAT_HUB` at an untrusted HTTP endpoint, account tokens and account request/response contents can travel without transport encryption. This is a configuration-dependent risk, not evidence that the default official Hub uses HTTP.

Recommended mitigation: accept HTTPS only for production configuration; keep local HTTP testability behind an explicitly test-only constructor or test server path. Add tests that reject HTTP and non-HTTPS schemes in the environment-based constructor while preserving localhost test fixtures via the explicit test constructor. Do not silently break the existing HTTP mock tests.

No source patch was applied and no tests were run.

## 2. Pack/library ingestion: substantial path and resource validation observed

File: `src/crates/concat-host/src/packs.rs`  
Observed source blob: `7b2c41c562e41e73919edb6bb73e4a1fd5e8b9ef`.

Confirmed controls in the reviewed source:
- Signed index verification is performed through `index::verify`; index/key serial rollback is rejected.
- Pack/list response size limits: list 4 MiB; pack 32 MiB.
- Package/file limits: 2,000 packages per pack, 8 files per package, 2 MiB per file, 4 MiB per package.
- Package IDs and slugs use constrained lowercase/digit/hyphen forms; package IDs must be dot-separated and reject Windows device names.
- Package file names are constrained to simple bare names ending in `.toml`, `.wgsl`, or `.cube`; path separators, traversal segments, and duplicate names are rejected by the allow-list/validation.
- SHA-256 is checked for each file; the manifest is parsed and its effect ID must match the package ID.
- Package files are written into a staging directory and then renamed into place; package replacement removes the previous package directory first.
- The pack's own digest is checked against the signed index before parsing.

Limitations / remaining review:
- This is static inspection only; no adversarial filesystem/symlink tests were executed.
- Need inspect `src/crates/concat-effects` loader and shader trial/compilation path to determine sandboxing and resource ceilings for WGSL.
- Need inspect signed index key rotation/root trust implementation in `packs/index.rs` before rating the supply-chain trust chain complete.
- The source comments explicitly say packs are not trusted merely because they are signed; shader trial occurs before offering them. This is a defense-in-depth control, not proof that shader execution is fully sandboxed.

Current assessment: no path traversal flaw confirmed in the inspected pack filename/ID validation; continue audit of loader and shader execution.

## 3. Local MCP/TCP server: opt-in listener, token gate, plaintext transport

File: `src/crates/concat-server/src/lib.rs`  
Observed source blob: `859757949341a38e76a515a9095bdec4626a9f77`.

Confirmed:
- TCP listener is created only when `Config.json` contains an address; it is not automatically created by the default `Config`.
- Every connection authenticates with a token, including loopback connections.
- Missing/empty configured token causes a fresh OS-random token to be minted.
- API writes are confined to configured roots; empty roots default to the user's home directory.
- The source explicitly documents that TCP transport has no encryption and that non-loopback binds belong behind a transport that provides encryption.
- The source exposes `is_exposed(address)` to identify non-loopback binds.

Risk classification: a deliberately configured non-loopback TCP listener exposes the token and API traffic to network observation/modification unless protected by a separate encrypted tunnel/proxy. Token authentication does not encrypt traffic. No evidence in this inspection establishes that the Android app enables a non-loopback listener by default.

Follow-up: trace every UI/CLI/config call site that sets `Config.json`; verify non-loopback warning and default bind behavior in the actual shipped Android/desktop entry points.

## 4. Discovery file: owner-only mode and atomic replacement observed

File: `src/crates/concat-server/src/discovery.rs`  
Observed source blob: `aba0c6abf1d9a954f7befd2d6e1dfdfd931d30d4`.

Confirmed:
- Writes a staging file beside the target and renames it over the listing.
- On Unix, opens and resets permissions to `0600`.
- Flushes file contents with `sync_all` before rename.
- Listing includes the address and token, so owner-only permissions are an important control.
- Removal checks PID before deleting a listing belonging to another running process.

Limitations: this is source-level confirmation; runtime permissions and behavior on each platform were not tested.

## 5. CI and dependency supply-chain controls

Files:
- `.github/workflows/ci.yml`, blob `1a2e594a49bfc1175c7de5dddddf12d5fa2f013a`
- `.github/workflows/mobile.yml`, blob `675d25a2a0d4afce854fdec913800bf2b4790859`
- `.github/workflows/release.yml`, blob `5f2d3d337dc01adfc1654400fcf8f3655ef1d542`
- `.github/dependabot.yml`, blob `f66b9337dfe5487016d092f289e479791fa68b2a`
- `scripts/ci/deps.lock`, blob `6f122941d37e47236c574a632f72122dc83ed195`

Additional confirmed controls:
- Workflow actions are pinned to full commit SHAs in the inspected CI/mobile/release workflows.
- Dependabot is configured for weekly GitHub Actions and Cargo updates.
- Prebuilt CI libraries are pinned by SHA-256 in `scripts/ci/deps.lock`; fetch script verifies the digest before use.
- Mobile workflow comments/configuration describe ARM64 release build plus x86_64 emulator smoke testing on Android API 30 and 35.
- Release workflow waits for CI/build/mobile jobs before publishing; release publish job explicitly grants `contents: write`.
- Release artifacts are initially created as drafts for human review.

Gap:
- The inspected `ci.yml` does not declare an explicit top-level least-privilege `permissions:` block. Effective token permissions may therefore depend on repository/organization Actions settings and GitHub defaults. This is a hardening opportunity, not by itself proof of exploitable token access.
- No explicit `cargo audit`, `cargo deny`, or OSV scanner step was identified in the inspected CI workflow. This finding is limited to that workflow; it does not prove no scanner exists in any external service or other script.
- Dependabot's comments explicitly exclude prebuilt libraries in `scripts/ci/deps.lock` and the Rust toolchain from automatic update coverage; these require manual review.

Recommendation: set explicit minimal workflow permissions (for example, read-only contents for test jobs, with any required job-specific write scopes isolated), and add a scheduled dependency vulnerability scan with a documented policy for advisories and exceptions.

## 6. Repository comparison note

The fork's `src/crates/concat-host/src/packs.rs` and `src/crates/concat-server/src/lib.rs` had the same blob SHAs as upstream main during this inspection, so those exact files were byte-identical at the time checked. The fork's `account.rs` blob SHA differed from upstream main; its Hub constructor was inspected and also accepts both HTTP and HTTPS. Do not assume all fork files are identical to upstream.

## 7. Next work queue

1. Resolve and inspect exact v0.2.14 source files using the tag's commit/tree API; compare them with current upstream main and the fork.
2. Trace every caller that configures the MCP TCP bind; verify actual defaults and exposure warning.
3. Inspect `packs/index.rs` root keys, signature algorithm, key rotation, expiry, and rollback tests.
4. Inspect effect package loader, WGSL validation/compilation, runtime resource limits, and recall enforcement.
5. Review all network call sites for outbound project/media content; distinguish metadata/model/effect downloads from uploads.
6. Review CI token permissions and propose least-privilege changes separately; do not change workflow permissions without checking all required write steps.
7. Validate the HTTPS-only patch against exact fork source and tests before applying it.
8. Run or obtain CI/test results for the fork's proposed changes before calling any patch complete.

## Evidence and confidence

All items above are static source observations from GitHub file contents at the recorded blob SHAs. They are not dynamic test results, a full independent build, or proof of absence of other vulnerabilities. This follow-up is deliberately separated from the v0.2.14 APK assessment where current-main code could differ.


## 8. Critical scope correction after resolving the v0.2.14 tag tree

The tag was resolved through Git's ref/commit/tree endpoints:
- Tag: `v0.2.14`
- Commit: `ef21b1520bb72fd49f6db26191f80784f0ab491f`
- Commit date: `2026-12-07T15:39:25Z`
- Tree: `63e2a5246ec5c7ce2520a5d015efdc81f51d4760`
- GitHub's commit verification object reports `verified: false`, reason `unsigned`.

The recursive tree for this tag does **not** contain:
- `src/crates/concat-host/src/account.rs`
- `src/crates/concat-host/src/packs.rs`

Those files exist on the current upstream `main` branch and were also present in the fork's current `main`, but they must not be attributed to the v0.2.14 release. The v0.2.14 host tree instead includes `session.rs`, `net.rs`, `route.rs`, `models.rs`, `updates.rs`, and other modules. The v0.2.14 server does contain `concat-server/src/lib.rs` and `discovery.rs`.

This means the earlier checkpoint's account/token/Hub and effect-pack conclusions need to be treated as **current-main review only**, not confirmed release-v0.2.14 APK source findings. The source paths in the original checkpoint must be re-audited against the tag tree before any conclusion is attached to that APK. This is a material scope correction, not a cosmetic naming change.

The exact tag's `src/crates/concat-host/src/net.rs` was fetched successfully (blob `faf1eb2ecf1625100aa15d565725606c9cd024d0`). It documents a centralized network layer used for models, sounds, update checks, and manifests; it distinguishes system+shipped certificate roots (`Trust::System`) from shipped roots alone (`Trust::Shipped`) for manifests that vouch for downloads. The exact tag's `src/crates/concat-host/src/route.rs` (blob `d419250a7933b7cf91c1a5095d839a6eb9785cff`) describes proxy selection from environment/system settings and bypass for loopback. These are the correct v0.2.14 network source files to trace next.

The exact tag's `src/crates/concat-server/src/lib.rs` blob is `b9095ad49b064675974bf2a05db4db8395dfe2ea`; it documents token-authenticated JSON-RPC over TCP/Unix sockets and explicitly states TCP has no encryption, with non-loopback binds intended to sit behind an encrypted transport. The exact tag's `discovery.rs` blob is `aba0c6abf1d9a954f7befd2d6e1dfdfd931d30d4`.

Until the Android entry points and call sites are traced at the exact tag commit, the v0.2.14-specific status for Hub login, effect packs, and non-loopback MCP exposure remains **NOT VERIFIED**.


## 9. MCP remote transport and read-root boundary (2026-12-24)

Files and inspected blobs:
- `src/crates/concat-mcp/src/backend.rs` — `d228538fba2167e6a88904ff5a0df823e23c3c89`
- `src/crates/concat-server/src/lib.rs` — `859757949341a38e76a515a9095bdec4626a9f77`
- `src/crates/concat-server/src/json.rs` — `a85f78ad0e091bfd39ebec9702e6e5341ee74e6b`
- `src/crates/concat-api/src/lib.rs` — `8e648912e5471144a11459d2cdcdc1a54512bfb7`
- `docs/MCP.md` — `eb160d67c0480cc5d0f340d28d24ccc7aacba5df`

### Confirmed behavior
- The MCP `Window` backend can take `CONCAT_API_ADDRESS` and `CONCAT_API_TOKEN` from the environment and connects with `concat_server::client::Client::connect` over TCP. The JSON-RPC server uses `TcpListener`/`TcpStream`; no TLS layer is present in these paths.
- The server mints a random 128-bit token when none is configured and requires authentication before API calls. `Config::check()` validates a supplied token but does not reject a non-loopback TCP bind. `is_exposed()` identifies non-loopback addresses for a front-end warning; the UI call-site and warning enforcement were not traced in this pass.
- `docs/MCP.md` explicitly documents setting `CONCAT_API_ADDRESS` and `CONCAT_API_TOKEN` to reach a server elsewhere, but the inspected section does not warn that this TCP transport is unencrypted. On an untrusted network, the bearer token and API traffic can be observed or modified by an on-path attacker. This is a **confirmed configuration-dependent transport exposure/documentation gap**, not a claim that the default stdio MCP mode exposes a network listener.
- Default `--mcp` mode is stdio and selects the window backend if available, otherwise a headless in-process API. A TCP connection is used for the window backend or when the explicit remote address/token environment pair is set.
- The TCP JSON transport has concrete resource controls: 4 MiB request lines, 4 KiB authentication line, 5-second authentication deadline, 64 authenticated connections, 32 pending authentication slots, 10-second write timeout, and a bounded outbox of 256 lines.
- `Api::restrict_writes_to()` and `writable()` confine write destinations to configured roots, reject `..`, and resolve the deepest existing ancestor before checking containment. However, the source comment explicitly says reads are not confined. `Request::ProjectOpen` calls `open()` without a root check, and `Request::MediaProbe` calls `media::probe()` without a root check. Therefore configured roots are **write confinement only**, not a read sandbox. A caller with a valid MCP/API session can ask the API to open/probe paths outside the configured roots. This is an intentional source behavior but a meaningful trust-boundary limitation if the API is exposed to less-trusted agents or remote clients.
- The containment check canonicalizes the deepest existing ancestor, but file creation/open happens after the check; a concurrent local actor able to replace path components may create a TOCTOU race. No runtime exploit or race test was performed, so this remains a hypothesis for dedicated testing, not a confirmed vulnerability.

### Classification / recommendations
- `MCP-TCP-CLEAR-001`: **confirmed configuration-dependent confidentiality/integrity risk**. Keep TCP bound to loopback unless protected by an authenticated encrypted tunnel (for example, SSH port forwarding or a VPN). Document this beside the remote address instructions; do not imply the token itself encrypts traffic.
- `MCP-READ-ROOTS-001`: **confirmed read-scope limitation**. Either add an explicit read-root policy for `ProjectOpen`, `MediaProbe`, and other path-taking read operations, or clearly document that roots limit writes only and that the MCP client must be trusted with the user's full local read access. Audit every path-taking read operation before claiming complete coverage.
- `MCP-ROOTS-TOCTOU-001`: **unconfirmed hypothesis**. Test with a controlled symlink swap between authorization and file creation; if relevant, use directory-handle-relative/no-follow operations or equivalent platform-safe primitives.
- No code patch, TLS implementation, read-root restriction, runtime socket test, or race test was performed.

## 10. Effect-pack trust chain and input bounds (current fork/main only)

Files and inspected blobs:
- `src/crates/concat-host/src/packs/index.rs` — `30312d687ffb1a9ad765ae99c509c54ba9e7dad3`
- `src/crates/concat-host/src/packs.rs` — `7b2c41c562e41e73919edb6bb73e4a1fd5e8b9ef`
- `src/crates/concat-host/src/account.rs` — `f474b3a1b4fb2260bf72fdabfc55aa6423c621de`

Positive controls reverified:
- A compiled-in Ed25519 root key signs the working-key document; a working key signs the index. Context strings separate the keys and index signatures.
- The app rejects keys/index with invalid signatures or formats, checks monotonically increasing key/index serials against locally kept values, and stops offering new packs from an expired index.
- Network responses are bounded: index 4 MiB, pack 32 MiB; package count at most 2,000; at most 8 files per package; at most 2 MiB per file and 4 MiB total per package.
- Package IDs and file names are restricted to simple safe characters, path separators and `..` are not allowed, duplicate paths are rejected, file SHA-256 values are checked, and the parsed manifest ID must match the package ID.
- Pack content is staged and renamed into place; package shader trials are fingerprinted by build and file contents.

Residual risk re-confirmed:
- `Hub::new()` accepts `CONCAT_HUB` with either `http://` or `https://`. When the base is HTTP, pack sync explicitly allows HTTP pack-manifest URLs, and authenticated Hub calls set `Authorization: Bearer ...`. A custom HTTP Hub therefore exposes the bearer token and pack traffic to network observers/modifiers. The default Hub constant is HTTPS. Treat this as the same configuration-dependent HTTP transport issue, not a separate independent vulnerability.
- These account/pack files are current fork/main source only. The v0.2.14 tag tree does not contain them; do not attribute these findings or positive controls to the v0.2.14 APK.

## 11. Android FileProvider and manifest scope (current fork/main only)

Files and inspected blobs:
- `android-native/app/src/main/AndroidManifest.xml` — `d8908deca426b0fdea4bf29464be474bb3070a50`
- `android-native/app/src/main/res/xml/file_paths.xml` — `96df817113727e18bf9ba2e25a754e15880d11df`
- `android-native/app/src/main/java/app/concat/editor/ui/projects/ProjectsScreen.kt` — `10c966382017dbe822c9bb97892b9b86faa5d6a3`
- `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt` — `99bb9ac27a58081e935d4da09f2f7b9948f4a6f2`

Positive controls:
- FileProvider is `exported=false` with URI grants enabled. Its configured roots are limited to `cache/exports/` and `files/app.concat.editor/logs/`; no broad root or external-storage path is declared in this file.
- The reviewed app manifest declares microphone, internet, foreground-service/media-processing/data-sync, notifications, and legacy write-external-storage only through API 28. No SMS, contacts, location, or camera permission is declared in this manifest.
- The base manifest has no explicit `usesCleartextTraffic` or `networkSecurityConfig` attribute. For target SDK 35, Android's platform default is expected to disallow cleartext by default on supported API levels, but the merged manifest and runtime policy were not inspected; do not call this a full proof that every HTTP path is blocked.
- Project deletion removes the project directory only. Picked media is copied into app-private `filesDir/media`; no reference-aware garbage collector was located in the reviewed paths.

Android import observations remain as recorded in the main checkpoint: the 1 MiB `copyTo` argument is a buffer size, not a byte cap, and failed copies can leave partial files because the shared copy helper does not clean up its target on exceptions.

## 12. Workflow permissions and execution evidence

- The inspected CI and mobile workflows do not declare a top-level least-privilege `permissions:` block. Effective token rights can depend on repository/organization Actions settings; record this as hardening work, not proof of exploitability. The release publish job separately declares `contents: write`.
- Mobile workflow declares release signing secrets but only injects them into the dedicated signing step gated by `inputs.sign && matrix.ship`; the documented pull-request path does not receive the release keystore in that step.
- The CI workflow includes formatting, Clippy, workspace tests, GPU-required tests, corpus tests, doctests, and mobile emulator smoke tests in the separate mobile workflow. No successful run for the audit documentation commit was confirmed in this pass; source-level workflow design is not execution evidence.


### Addendum — write-root bypass confirmed from API dispatch (same 2026-12-24 review)

A deeper enumeration of every `self.writable(...)` call in `src/crates/concat-api/src/lib.rs` found only these guarded write destinations: project creation location, template-instantiation location, export output, and image/cover output paths. The `ProjectOpen` request dispatches to `open()` without a root check; `open()` calls `projects::open()` and then `adopt()`, which claims the project lock. `ProjectSave` dispatches to `save()` without a root check; `save()` calls `session_mut(path)?.save(...)`. `ProjectClose { save: true }` calls that same save method. The source comment on `restrict_writes_to()` says reads are not confined, but the consequence is broader: a project outside the configured roots can be opened and then saved, so this is not merely read access outside roots.

**New finding: `MCP-WRITE-ROOTS-001` — confirmed write-root enforcement bypass by source inspection.** A caller with a valid API/MCP session can provide an existing project path outside configured write roots to `ProjectOpen`, then modify the in-memory project and call `ProjectSave` (or `ProjectClose(save=true)`). The project lock acquisition may also write a lock file in that external project directory. This defeats the advertised write-root boundary for existing projects. No runtime proof-of-concept or patch was performed.

Recommended remediation: choose an explicit policy. If roots are intended as a security boundary, validate project paths on `ProjectOpen` and re-check the canonical project path immediately before every disk mutation (`ProjectSave`, close-with-save, and any other save path). If external project reads are a supported feature, separate `read_roots` from `write_roots`, and require the project to be under a write root before any save/lock mutation. Add regression tests for open-outside-root, save-outside-root, close-with-save-outside-root, symlinked paths, and allowed in-root behavior. Avoid relying on a check performed only at open time; re-check at the mutation boundary.

## 13. Focused regression tests added (current fork/main)

Test-only changes were committed:

1. src/crates/concat-api/src/project_close_tests.rs adds:
   - outside-root ProjectOpen must be refused and must not retain a lock/claim;
   - ProjectSave must be refused if the project is outside roots, even if opened before roots were restricted;
   - ProjectClose(save=true) must be refused on the same boundary and must leave the session/claim intact after the failed save.

2. src/crates/concat-effects/src/shader.rs adds one hostile-shader test covering:
   - if (false) { break; } inside an endless loop;
   - continuing { break if false; };
   - a break inside a switch nested in an endless loop.

The shader test is grounded in the observed implementation: breaks() recursively descends into Switch case bodies, although a WGSL break there terminates the switch rather than its enclosing loop. It also accepts a constant-false conditional break as a syntactic exit. The test deliberately asserts refusal; a robust fix must preserve valid bounded loops.

**Important limitations:** Neither test suite was run in this session. They are regression tests only, not a patch. Their compilation and expected failure remain to be verified in a Rust build environment. No runtime exploit, Android device test, GPU hang, or application behavior was reproduced. The two commits are d9b89e394060a505426817a17af34ee98b3256aa and dcaf71f6d8dfcd9c5e54c5864d9b2a1c31c5131f.

## 14. Android media import: partial-copy cleanup remediation (current fork/main)

The previous source review found that EditorViewModel.copyIn() created a target in app-private media storage and streamed into it without deleting it if the copy failed. A narrow fix is now committed:

- copyIn() opens the provider stream and delegates to copyToMediaDirectory().
- The helper sanitizes the display-name suffix, creates a unique temp file in the media directory, copies with the existing 1 MiB buffer, and deletes only that new file if the copy or resource closing throws.
- Unique temp creation also avoids collisions between repeated picks with identical names; it does not remove or overwrite older imported files.
- A local JVM test injects an IOException after partial bytes and checks that the directory is empty; a second test checks same-name picks yield distinct files.

Commits: 72e0f8fb48f31f6861d405e22baf50379b855770 (integration), 5a249d87129e481b0a54d50b8d41c7a662ca6754 (helper), 6691ae353d5802a2289e7345b57d5e0989595d94 (JUnit dependency), 255a55df6cf4eb2e14d841854b883cee3e787573 (tests).

Limitations:
- Tests were not run; GitHub reported no push workflow runs and no combined status checks for the test commit during this pass.
- This is not a runtime Android reproduction. It is a source fix plus unexecuted unit tests.
- If the copy succeeds but the subsequent API import/replace operation fails, the complete copied file may still remain unreferenced. Reference-aware cleanup is needed before addressing that lifecycle separately; do not delete media by filename or age.

## 15. MCP write-root enforcement patch and regression coverage (current fork/main)

A focused patch is committed:

- Api::open() calls writable(path) before the existing-session check and before projects::open()/adopt(), so the API refuses an outside-root project before it can create a session or acquire the project lock.
- Api::save() calls writable(path) immediately before Session::save(). ProjectClose(save=true) delegates to save(), so it receives the same check.
- The restrict_writes_to() API documentation was updated: opening a project is not a read-only operation because it creates a writable session and acquires a project lock; read-only media probes remain unrestricted.

Tests cover outside-root ProjectOpen, ProjectSave and ProjectClose(save=true), valid in-root create/edit/save/close, and a Unix symlink located inside the allowed root but targeting a project outside it. The test path was corrected to derive the project folder from the create location/name because EditorView intentionally does not expose a path field.

Commits: 59a91954c47412f2610514e7ec6e4228136a8a34 (guard), cc3cb799a6387b2682e8a1d4a376b98a7a60de98 (tests), e916227c84b451d0c7a7f33f3451445efae21774 (test correction).

**Limitations:** no Rust compilation or tests were run. This patch is not yet validated. Verify the configured roots are passed correctly by MCP/server startup, inspect every other project-file write path, and run the full concat-api test suite before closing MCP-WRITE-ROOTS-001.

## 16. Empty default write-root fail-open and remediation (current fork/main)

The API's empty roots vector means unrestricted writes. Before this patch, concat_server::home_root() returned an empty vector if neither HOME nor USERPROFILE was present. Server::start() selected that empty result as its effective roots and passed it to Api::restrict_writes_to(), whose empty vector is unrestricted. The MCP Headless::with_api() path likewise fell back to home_root() and passed the empty vector through. Thus a deployment without a configured home could silently run without the intended write confinement.

This is recorded as MCP-EMPTY-ROOTS-001, a confirmed configuration-dependent fail-open by source inspection.

Remediation committed:
- home_root() now prefers HOME/USERPROFILE and falls back to current_dir().
- Server::start() rejects startup if no effective root can be named.
- Headless::with_api() uses "." as a final non-empty fallback, which does not grant unrestricted writes if canonicalization fails.
- A unit test covers selection of home over current directory and fallback to current directory when home is absent.

Commits: 9867a60986134c6c841be953ff8c96845a0f6e03, e0afb397b37b77ad2a0179eec75d1e0ad4bc9652, c0dddfdd5f92ecf4b9cc2dcfc21174280e119903.

No build or test was run. Confirm that server startup and Headless API behavior fail closed under an environment with both home variables unset; only then mark this finding resolved.

## 17. Exact upstream v0.2.14 tag audit (upstream jub0t/Concat)

The correct release source was fetched from upstream repository jub0t/Concat at ref v0.2.14 (not from the audit fork's refs). Confirmed source evidence:

- src/crates/concat-api/src/lib.rs — blob 254a43051cc189b31ae80245d660b3e0042bbdff. ProjectOpen does not call writable() before projects::open()/adopt(); ProjectSave and ProjectClose(save=true) do not re-check roots before Session::save(). MCP-WRITE-ROOTS-001 is present in the exact release source.
- src/crates/concat-effects/src/shader.rs — blob 5fd17f045277b8ce303a4a09ac9f7c9cbe782b33. The blob SHA is identical to the fork/main shader file; the same bounded()/breaks() implementation and static validation weakness exist in v0.2.14.
- android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt — blob 5e04f1d7bd198a2bd7f699e17e07236d00179c12. copyIn() creates a target and copies the provider stream without deleting a partial target on copy failure. The 1 shl 20 argument is a copy buffer size, not a maximum byte count.
- src/crates/concat-mcp/src/backend.rs — blob d228538fba2167e6a88904ff5a0df823e23c3c89, identical to the inspected fork/main backend.
- src/crates/concat-server/src/lib.rs — blob b9095ad49b064675974bf2a05db4db8395dfe2ea. home_root() can return empty if HOME and USERPROFILE are absent; Server::start() passes this empty vector to restrict_writes_to(), which leaves writes unrestricted. This confirms MCP-EMPTY-ROOTS-001 in v0.2.14.
- src/crates/concat-server/src/json.rs — blob df0878855fa97d5e905b4ab6c19e4ff3d116d9b5.

Scope consequence: MCP-WRITE-ROOTS-001, MCP-EMPTY-ROOTS-001, SHADER-LOOP-001, ANDROID-IMPORT-PARTIAL-001, ANDROID-IMPORT-SIZE-001 and the reviewed MCP TCP cleartext transport behavior are present in the upstream v0.2.14 source. The fixes now committed to sabathuza/Concat-Audit-Fork do not change the published upstream release. HUB-HTTP-001 and the newer signed-pack trust chain remain current fork/main-only; the v0.2.14 tree lacks src/crates/concat-host/src/account.rs and packs.rs.

No Android APK binary was independently decompiled or matched against this tag. Source attribution is exact to the upstream tag, not a binary integrity proof.

### v0.2.14 Android manifest/FileProvider positive controls

The exact upstream v0.2.14 tag also confirms the Android positive controls:
- android-native/app/src/main/AndroidManifest.xml — blob 8c6279c76ebd0d30c26fd400b10f7e0fcaeba757. FileProvider is exported=false and grants URI permissions; the reviewed manifest has no SMS, contacts, location, or camera permissions. It declares RECORD_AUDIO, INTERNET, foreground service/media processing/data sync, notifications, and WRITE_EXTERNAL_STORAGE only through API 28.
- android-native/app/src/main/res/xml/file_paths.xml — blob 96df817113727e18bf9ba2e25a754e15880d11df. Only cache exports and app-specific log paths are exposed.
- android-native/app/build.gradle.kts — blob 6dc9611d245d31789929496888195d25f12d286d. Target SDK is 35. The base manifest has no explicit usesCleartextTraffic or networkSecurityConfig; Android's platform default is expected to disallow cleartext for this target, but merged manifest/runtime policy was not tested.

These are source-level positive controls, not a binary APK inspection or runtime URI-grant test.
## 18. Shader loop false-exit hardening (current fork/main)

A partial production correction is committed in `src/crates/concat-effects/src/shader.rs`:

- Loop analysis now receives the owning Naga expression arena and recognizes literal booleans and simple named boolean constants.
- A `break if false` no longer counts as a loop exit.
- A `break` inside a switch is no longer treated as a break from the enclosing loop.
- A `break` inside an `if false` arm no longer counts as an exit.
- Nested loops continue to own their own break statements.

Commits: e55cecd30eb4a522d853ebccab3593c291cdd624, eb77def4f3627ed6bbd5e082db1afd1f7b38eaad, 227e4f2cc139dc7cc103a789c0680d2dfcbdd723, 586fed8aff03cbb88dbbdf1a2b47e2310ee1cf18.

**Residual limitation:** this is not a termination proof. A break under a dynamic condition may still never execute, and a dynamic `break if` may remain false forever. The validator's acceptance of those cases remains an open security concern; do not close SHADER-LOOP-001 until a sound policy and runtime/resource tests are implemented. No Cargo tests or GPU tests were run.

## 19. CI token least-privilege defaults (current fork/main)

Added workflow-level `permissions: contents: read` defaults to `.github/workflows/ci.yml`, `mobile.yml`, `release.yml`, and `build-app.yml`. The release publish job retains its explicit `contents: write` override. Commits: ee3e1f5a42a1caa57a76d20fed084aada1a2c767, b615d794f6749904f96f9debee62590d3d70f89b, 186298c02ac3863270f7082ef28f1e071b5f3d14, c22ece43f880cc80ab105be0345e1130c7c44604.

## 20. MCP regression-test strengthening

The in-root MCP write-root test now closes and reopens a project before editing/saving, rather than only saving the session created by ProjectCreate. The outside-root open test also asserts that a refused open leaves no project lock file. Commit: 2904236880fb273e14a5d3d9171cca537bd5eb87. Tests remain unexecuted.

## 21. Full Actions workflow inventory and least-privilege permissions

The complete `.github/workflows/` directory was enumerated through the GitHub API: build-app.yml, ci.yml, mobile.yml, models.yml, nix.yml, release.yml, and terms.yml.

Current fork/main changes:
- Workflow-level `permissions: contents: read` defaults are present in build-app, ci, mobile, models, nix, and release.
- models.yml's mirror job explicitly requests `contents: write` for release asset publication.
- release.yml's publish job explicitly requests `contents: write`.
- terms.yml already uses top-level `permissions: {}` and separate job-level scopes (actions/contents/pull-requests/statuses for confirmation; pull-requests read for signoff).

The GitHub API reports all seven workflows as active, but `/actions/runs?per_page=10` returned `total_count: 0` at inspection time. There are no workflow logs or test results to inspect. CI-PERMISSIONS-001 is therefore a hardening change committed but not runtime-verified.

## 22. MCP TCP exposure warning traced to the UI (current fork/main and v0.2.14 source check pending)

The previously open UI-warning trace is now resolved for current fork/main:

- `ServerPrefs::default()` has `enabled = false` and listens on `127.0.0.1:7420`.
- The Automation settings UI derives `server_local` from `is_loopback(server_host)`.
- `settings.slint` renders a danger-styled `exposedAddressWarning` whenever the host is not loopback, with a one-click `thisComputerOnly` action that sets `127.0.0.1`.
- `concat-server::is_exposed()` independently classifies non-loopback addresses; the UI's warning uses its own host helper rather than calling this server helper directly.

This is a positive control: the TCP listener is opt-in and loopback by default, with a visible warning for LAN/public binds. The plaintext transport risk remains if a user deliberately exposes it without an encrypted tunnel; the warning does not encrypt traffic or force a secure tunnel. Exact UI attribution to upstream v0.2.14 is not claimed in this addendum.

### v0.2.14 confirmation of MCP loopback default and exposed-address warning

The same positive control is present in the exact upstream release tag:
- `src/crates/concat/src/prefs.rs`, blob `0f534b2ac13d28a53838d5e855b86c262325c808`: server defaults disabled and listens on `127.0.0.1:7420`.
- `src/crates/concat/src/panes/settings.rs`, blob `2e951040cc20e8434f9b73305ed130441cdd7b91`: computes `server_local` using `is_loopback()`.
- `src/crates/concat/ui/dialogs/settings.slint`, blob `da924e667f0eb2cfd74268debba036d3812e62c7`: displays the exposed-address warning and a one-click loopback reset for non-loopback hosts.
- `src/crates/concat-server/src/lib.rs`, blob `b9095ad49b064675974bf2a05db4db8395dfe2ea`: documents that TCP has no encryption and non-loopback use belongs behind an encrypted transport.

Therefore this warning/default positive control is confirmed for upstream v0.2.14 source too. The residual cleartext risk remains for deliberate non-loopback use without a tunnel; no TLS has been added to the TCP transport.

## 18. Empty and relative write-root normalization (current fork/main)

A further edge in the enforcement patch was addressed. Api::restrict_writes_to() previously retained PathBuf("") when canonicalization failed. Because an empty path can match as a component prefix, this is unsafe to retain as a configured boundary. Relative roots that do not yet exist were also left relative while requested paths are resolved as absolute paths.

The fork now maps empty root entries to ".", resolves relative roots against current_dir(), then uses the existing-ancestor resolver to canonicalize even not-yet-created descendants. Tests cover empty-root normalization and relative non-existent roots. Commits: dd7f268ca8434026db761a3cef01732011c1d95b and cee75422590f3cbf0b772ce4ea4aabe8a35b5d2c.

Tests remain unrun. This is fork/main-only; upstream v0.2.14 still has the original implementation.

## 18. CI permissions: corrected prior false positive (current fork/main)

A fresh complete review of all seven `.github/workflows/*.yml` files corrected the earlier CI-PERMISSIONS-001 statement:

- Six workflows default to `contents: read`; terms.yml defaults to `permissions: {}`.
- Write scopes are job-local for publishing and terms-confirmation jobs.
- The `pull_request_target` terms workflow does not check out or execute pull-request code. Its external action is pinned to a full commit SHA.
- Android signing secrets are present only in the dedicated signing step, gated by `inputs.sign && matrix.ship`.

CI-PERMISSIONS-001 is closed as **not substantiated** for current fork/main. Residual work is to audit the exact pinned contributor-assistant action and validate effective permissions via actual workflow runs. The Actions API returned zero workflow runs for main during this pass; no successful CI execution is claimed.

## 19. CLA contributor pagination gap in pinned workflow action (upstream v0.2.14 and current fork/main)

The upstream v0.2.14 `.github/workflows/terms.yml` and fork/main copy invoke `contributor-assistant/github-action` at immutable commit `ca4a40a7d1004f18d9960b404b97e5f30a505a08` (v2.6.1). The action manifest executes `dist/index.js`, not TypeScript source at runtime.

Inspection of the pinned compiled artifact (blob `00fffc311fbc3026bda4126528fa92f39264adf6`) confirms its `getCommitters()` GraphQL query uses `commits(first: 100, after: $cursor)` and asks for `pageInfo.endCursor` and `hasNextPage`, but passes an empty cursor once and never loops or requests later pages. Only the first 100 commits contribute to the action's CLA signer set.

The adjacent `signed-off` job does use `gh api --paginate`, but checks only the `Signed-off-by` trailer (DCO); it does not enumerate CLA confirmations. Therefore a PR with more than 100 commits can contain an additional contributor after page one who is not evaluated by the CLA action. Record as **CI-CLA-PAGINATION-001**, a confirmed contributor-policy bypass. It is not a Concat product/runtime vulnerability.

Remediation recommendation: replace or wrap the action with complete paginated commit enumeration and fail closed on incomplete pages. Add an integration test for a PR with >100 commits and a not-yet-confirmed contributor only on a later page. The workflow/action was not modified in this pass.

## 20. Exact workflow permissions scope and CLA pagination (upstream v0.2.14 + fork/main)

The exact upstream v0.2.14 workflow files were fetched from the tag. Four workflows (ci.yml, mobile.yml, build-app.yml, release.yml) have no workflow-level read-only permissions default; models.yml and nix.yml use job-level scopes; terms.yml sets top-level `permissions: {}` and grants scoped job permissions. The current fork/main has added top-level `contents: read` to ci.yml, mobile.yml, build-app.yml, models.yml, nix.yml, and release.yml, while terms.yml remains top-level `permissions: {}`. Write permissions remain limited to publishing/terms jobs. CI-PERMISSIONS-001 is therefore an upstream hardening gap with a workflow-level remediation on fork/main.

The terms workflow file is identical at upstream v0.2.14 and fork/main (blob `1f472af2bf9633b9a9891f5d31b0a50d2247cfcc`). It invokes `contributor-assistant/github-action` pinned to `ca4a40a7d1004f18d9960b404b97e5f30a505a08`. Its compiled runtime artifact `dist/index.js` (blob `00fffc311fbc3026bda4126528fa92f39264adf6`) queries `commits(first: 100, after: $cursor)` and retrieves `pageInfo.endCursor/hasNextPage`, but sends only one query with an empty cursor. No pagination loop follows. The separate DCO/signed-off workflow uses `gh api --paginate`, but validates only Signed-off-by trailers. This confirms CI-CLA-PAGINATION-001: contributors appearing only after the first 100 PR commits may not be required to confirm the CLA. The issue is a governance policy bypass, not a product runtime vulnerability.

No workflow remediation or test was performed. Recommended fix: enumerate every PR commit page, resolve unique contributors, and fail closed if pagination is incomplete; test a PR with >100 commits and a later-page unsigned contributor.
## 19. MCP TCP documentation mitigation (current fork/main)

The upstream v0.2.14 docs/MCP.md and current fork docs previously told users to set CONCAT_API_ADDRESS and CONCAT_API_TOKEN to reach a server elsewhere, without stating that the JSON-RPC TCP transport is plaintext. The server transport source explicitly documents that there is no encryption. Current fork docs/MCP.md now state that the token authenticates but does not encrypt, and recommend loopback or an authenticated SSH tunnel/trusted VPN instead of exposing the listener to an untrusted LAN/public internet. Commit: 2857c0b335028031a4e4453ca4c5b83c3a9abc8a. This is a documentation mitigation only; it does not add TLS or prevent a user from binding a non-loopback address.
## 20. Android media-copy cancellation checks (current fork/main)

The earlier copy cleanup helper has been extended to accept a cancellation callback. EditorViewModel.copyIn() supplies the current coroutine context's ensureActive() check; the helper checks before each read and after EOF, so cancellation observed during a multi-chunk copy deletes the newly created partial file and propagates CancellationException. A JVM regression test injects cancellation after the first chunk. Commits: bfcf3114dedddd706896b662c0231acce2264a25, a0f66350bef8bc7d64d67f810fd0216ed8f5a247, c8bbf33b5f153ba900ca4bc240478659df55094. No Gradle test execution has been performed. Cancellation after a completed copy but before the later API import/replace operation has committed remains an open lifecycle case.
### v0.2.14 Android component exposure review

The full upstream v0.2.14 AndroidManifest.xml (blob 8c6279c76ebd0d30c26fd400b10f7e0fcaeba757) was reviewed, not only the provider stanza:
- MainActivity is exported=true with only the standard MAIN/LAUNCHER intent filter; no custom deep-link or browsable filter appears in this manifest.
- ExportService is exported=false.
- FileProvider is exported=false with grantUriPermissions=true and the narrow cache exports/app log paths from file_paths.xml.
- Declared permissions are RECORD_AUDIO, INTERNET, FOREGROUND_SERVICE, FOREGROUND_SERVICE_MEDIA_PROCESSING, FOREGROUND_SERVICE_DATA_SYNC, POST_NOTIFICATIONS, and WRITE_EXTERNAL_STORAGE capped at maxSdkVersion=28. No SMS, contacts, location, camera, or broad media-read permission appears in this manifest.

This is a positive source-level result, not proof of merged-manifest behavior, runtime grants, or APK equivalence. The Android build's merged manifest and APK binary remain uninspected.
## 21. Shader compile-time boolean evaluation (current fork/main)

The loop validator previously recognized only boolean literals and named constants whose initializer was itself a boolean literal. A guard such as `if (1 == 2) { break; }` or a named boolean constant initialized from that comparison could therefore be treated as unknown and count as a possible loop exit. The fork now recursively evaluates scalar literal/named-constant expressions for logical negation, equality/inequality, ordered comparisons and logical AND/OR. Regression tests cover a constant-false comparison and a named constant comparison. Commits: 34323892edfae790feca0589c1ce1be45a5abc65 and c0d0c1f57d938656df08b0e179d6c9a8b0b1c374.

This is a partial hardening, not a termination proof. Runtime-dependent conditional breaks and runtime-dependent `break_if` remain accepted; SHADER-LOOP-001 stays open. The tests and build were not run. Confirm API compatibility with the repository's Naga 30 dependency and run the full shipped shader corpus before considering this remediation stable.
## 22. CLA action pagination guard (current fork/main)

The exact upstream v0.2.14 terms.yml pins contributor-assistant/github-action at ca4a40a7d1004f18d9960b404b97e5f30a505a08. Its dist/index.js GraphQL query requests pullRequest.commits(first: 100, after: $cursor) and requests pageInfo.endCursor/hasNextPage, but the executed function processes only the first response's edges and returns without following the cursor. This can omit a contributor whose commits appear after the first 100 from the CLA check. The separate DCO Signed-off-by step uses gh api --paginate, but that does not establish CLA confirmation.

Fork/main now inserts a fail-closed step before the pinned action: it queries the PR's commits(first: 1).totalCount and refuses the CLA check if the count query fails or the total exceeds 100. This does not implement full pagination, but prevents a >100-commit PR from passing on an incomplete first page. The upstream v0.2.14 workflow remains unchanged. Commit: 4e9d52cecac4b2178d6bcc1c473cbca3f11376b2 (guard), 3747607aff5415e7512357e1429a354f61d4f40b (explicit first: 1 query). No workflow execution has verified this guard; run it against PRs with 100 and 101 commits and an API error before closure.
Additional regression coverage now exercises the same constant-false comparison through `break if 1 == 2` in the continuing block, in addition to an ordinary `if` and a named constant. Commit: 1db1604e87c6a9d9d86720bba8fb2c33ebf4e374. This remains source-only until the Naga 30 shader tests run.
## 23. Android Auto Backup data-scope review (upstream v0.2.14)

The base manifest omits `android:allowBackup`, `android:fullBackupContent`, and `android:dataExtractionRules`; with targetSdk 35, Android's documented default is Auto Backup enabled (`allowBackup=true`) unless the user disables device backup. The merged manifest was not inspected, so a build-time override remains possible. No backup-rules XML exists at the conventional `res/xml/data_extraction_rules.xml` or `backup_rules.xml` paths.

`ConcatApplication.kt` (blob `9d6c2fdc47ec40041d6054243407a29fdf63bad9`) stores projects under `getExternalFilesDir(null)/Concat` (falling back to `filesDir/Concat`) and copies picked media under `filesDir/media`. Android's Auto Backup documentation says app internal files and app-specific external files are included by default; the documented quota is 25 MB per app. Therefore, if the user has Android backup enabled, some project/media data may be uploaded to the user's Google account backup and may be transferred to a new device. This is not evidence of third-party access or a runtime exfiltration vulnerability; backups are part of Android's standard data-preservation feature and the user controls device backup settings. It is a privacy/retention policy decision that the app does not make explicit in its manifest or rules.

Finding `ANDROID-BACKUP-001`: decide whether projects should be backed up, and whether large imported media, logs, caches, or temporary copies should be excluded. If changing behavior, add target-appropriate cloud-backup and device-transfer rules and test backup/restore on supported Android versions. No backup/restore test was run. Android platform source: `android-native/app/src/main/AndroidManifest.xml` blob `8c6279c76ebd0d30c26fd400b10f7e0fcaeba757`; backup behavior reference: Android Developers Auto Backup documentation.

## 21. Android media adoption failure cleanup (current fork/main)

The earlier helper cleaned a partial file when stream copy/close/cancellation failed. A second lifecycle edge remained: a fully copied file could be orphaned if the subsequent project API operation failed or was cancelled before adoption. The fork now wraps the copy and adoption together on the IO context for replace, cover-picture, normal import, overlay import, and subtitle import. The cleanup helper deletes only the newly-created copy when adoption fails; successful imports retain the file because the project media bin now references it; subtitles delete their temporary copy after parsing. Delete failures are attached as suppressed IOExceptions. JVM tests cover failed adoption, cancelled adoption, and successful retention. Commits: 8ead619c9e52d91d46248d01fa87584168bc521b, 5dae74ffacbe363d22675a711096da5ad9949289, 245eb9fb3203f15c1bfdb7eeebc6c74f2062b825, e118f05e7b2871d37a62685c7e0692a901b2c72c. No Gradle test execution has been performed.

## 22. Hub HTTPS-only production construction (current fork/main)

The current-main `HUB-HTTP-001` risk has been mitigated in source. `Hub::new()` now accepts only HTTPS `CONCAT_HUB` values and falls back to the built-in HTTPS endpoint for HTTP, FTP, malformed, or absent values. The only HTTP constructor, `Hub::at()`, is now behind `#[cfg(test)]` and is used by the local loopback HTTP test server only. Production code therefore has no constructor that can set the Hub base to HTTP; pack sync's legacy HTTP allowance is unreachable from production construction. Regression tests cover HTTPS normalization and HTTP/FTP/malformed fallback. Commits: 0f9bd49a4f740969b11563da660a955986c32d4d, f29e962b2b254b1c6093b971cc4cb6c9034e3423, 44e7780a8eeb4e9f1c98ed98a5b593c693b3fa4d. No Rust test/build run has been performed. This is current fork/main only, not upstream v0.2.14.

## 23. Windows updater drive-relative package filename (upstream v0.2.14 + current fork/main)

Exact upstream v0.2.14 `updates.rs::package_from_manifest()` rejected empty names, dot-prefixed names, slash and backslash, but not colon. On Windows, a path such as `D:evil.exe` is drive-relative (has a drive prefix) without containing a slash or backslash. `download_package()` joins the manifest filename to its updates folder for both the partial and final path, so a malicious/compromised release manifest could cause those writes to resolve outside the intended folder. The manifest itself is fetched over trusted HTTPS; this is therefore a release-metadata trust-boundary/path-hardening issue, not an unauthenticated network exploit. Current fork/main rejects colon and adds a regression test using `D:evil.exe`. Commit: 00a0b94ed77477999aaadde46593f6eb916d8e79. No Rust test/build run has been performed. The upstream tag remains unpatched.

## 24. Project lock symlink write-root bypass (upstream v0.2.14 + current fork/main)

`ProjectLock::acquire()` previously opened `concat.lock` with ordinary read/write/create options, then truncated and wrote the file. On Unix, a symlink at that path was followed; `same_file()` compared followed metadata and accepted the target. Thus opening a project directory within configured write roots could overwrite an arbitrary outside file if the project contained a `concat.lock` symlink to it. The exact upstream v0.2.14 `lock.rs` blob matches the vulnerable source. Current fork/main uses `O_NOFOLLOW` on Unix and `FILE_FLAG_OPEN_REPARSE_POINT` plus reparse-point rejection on Windows. A Unix regression test plants a symlink to an outside victim and asserts that acquisition is refused and victim bytes remain unchanged. Commit: 6b3984c990cc1b1c25fc25238648fd39bf8a63b6. No tests/build run. This is a local malicious-project scenario; the Windows implementation is not runtime-verified.

## 25. Opened-project snapshot destination symlink (upstream v0.2.14 + current fork/main)

`Session::open()` copied the project document with `std::fs::copy(&file, opened_copy_path(root))`. That API follows a symlink at the destination, so a project containing `project.opened.concat` as a symlink to an outside file could overwrite the target merely by being opened. This is a separate write sink from `concat.lock` and has the same local malicious-project threat model. Current fork/main replaces the direct copy with `projects::copy_whole()`, which streams into a unique `create_new` sibling temporary, flushes, then renames it over the destination entry. Unix regression test verifies an outside symlink target remains unchanged. Commits: 56075ab390df84e712108ed76a638e312ce5aa17, 504f2eefbdce0c9e57e09bc418077c24c3e22390, a771529560a10d625f1901cd6b92faa6879e154e. No Rust test/build run has been performed; upstream v0.2.14 remains unpatched.

## 26. Canonical project path adoption after MCP root check (current fork/main)

`Api::open()` now first validates the caller's original path (retaining rejection of parent components), resolves it to a canonical path, validates that canonical path against write roots again, and then uses the canonical string for the session key, `projects::open()`, lock acquisition, and session. This removes stable symlink aliases from later write operations and makes aliases converge on one session identity. A Unix test opens a project through an in-root symlink alias and verifies the canonical session key and lock are used. Commits: 0baa7619aa33783241b5f25ec9299e3b32a0f43a, 40ecb1923dd12189f43a546ffdcd9627cb6ef531. This is not a proof against a concurrent local path-component swap; MCP-ROOTS-TOCTOU-001 remains a hypothesis pending a race test or descriptor-relative path design.

## 27. Template-instantiation asset destination symlink (upstream v0.2.14 + current fork/main)

The API's template-instantiation path checked only the chosen parent location. `projects::create()` accepted an existing destination folder when it lacked a project manifest. `templates::copy_assets()` then used `create_dir_all(root/assets)` and `std::fs::copy()`; an existing `assets` symlink to an outside directory caused matching bundled asset files to overwrite files outside the configured write root. Current fork/main refuses every pre-existing project destination, creates the new root with `create_dir()`, creates the assets folder with `create_dir()`, and creates each copied asset with `create_new`. API create/instantiate also canonicalize and re-check the selected location. Tests cover the pre-existing destination symlink, symlinked asset directory, and canonical API create location. Commits: 042fd532701eff100bb50c15ccffff939e517063, 6cbea74f6c6dee57ee8102dc6945d4e6075e788e, 38171178966fba7ed80a9a176525355f4f4b2ee5, d183a99877ef71af0f4fb0575114f3402e3141c6, 9a8cd969982c135a265484807e82667feddaa145, 5755aca244a752cbe3d4060d9e3a3acc72b2489d. No Rust test/build run. Upstream v0.2.14 remains unpatched.

## 28. Current-fork carried-effects symlink write/delete boundary

This finding is current fork/main only; `carried.rs` is not present in upstream v0.2.14. `Session::write_save()` calls `carried::carry()`, which previously trusted `project/effects` and used `create_dir_all`, `std::fs::copy`, and pruning beneath that path. If `effects` is a symlink to an outside directory, saving a project that references a loaded library/user effect could copy files outside the project and delete external package folders. The fork now refuses a non-directory/symlink/reparse-point effects root before copying or pruning, creates effects/staging directories with `create_dir`, and uses `create_new` for destination files while skipping source symlinks. Unix regression test plants an outside package directory behind the effects symlink and verifies no write or prune occurs. Commits: d0e0a026403ef64d02eaebddc7130d3ff0a1e970, 3348685ead64366a27887020164ee33a8138b05c. No Rust tests/build run.
## 21. Model and updater partial-download symlink write (upstream v0.2.14; fork mitigation)

Upstream v0.2.14 `src/crates/concat-host/src/models.rs` (`ba55bbb1247e7f85443db82614c529c4e0e21a35`) obtains `already` using `std::fs::metadata(partial)`, then opens the same path using `OpenOptions::append(true)` for a 206 response or `File::create(partial)` for a full response. Both operations follow a final-component symlink. `src/crates/concat-host/src/updates.rs` (`d1cb69c72df29c32c7d7a68eea3b641880bf1633`) uses `<package.file>.part` under the updates folder and calls this downloader. A local actor able to plant a symlink in the app data folder can redirect a later download's writes to the symlink target. This is a local same-user data-directory attack surface, not a remote unauthenticated exploit.

Current fork/main `models.rs` now opens the partial once with `open_partial()`, using `O_NOFOLLOW` on Unix and `FILE_FLAG_OPEN_REPARSE_POINT` plus metadata rejection on Windows, rejects link counts greater than one (Unix `MetadataExt::nlink`; Windows stable `GetFileInformationByHandle`), verifies the handle is a regular file, obtains its length from that handle, and keeps the same handle through the transfer. Unix regression tests assert both symlink and hard-link targets remain untouched. Commits: 17837e993281a505024ad0bcdda42add544563d3, 625197ff8d87a847dcf31d0c9c20fab7e1cb47bd, 6eb53f76d571893ad3afb9da94b3c5bba4f7b7e8, 88b300e455c0b43d0ffdf48d716cedda5e2068c1, and 950aedc02755aed8142096e8238d8713512922df. Tests/build not run. The verify-then-rename path can still be subject to concurrent local replacement of the pathname; no race proof is claimed.

### Addendum: project lock hard links

The same lock path was also hardened against hard links. A project-local `concat.lock` hard link to an outside file is not blocked by O_NOFOLLOW; truncating the opened inode would still overwrite the shared target. The lock opener now rejects `nlink > 1` on Unix and queries `nNumberOfLinks` with stable Win32 `GetFileInformationByHandle` on Windows before mutation (avoiding the nightly-only Windows `MetadataExt::number_of_links` API). Unix regression test verifies a hard-linked outside victim is unchanged. Commits: 5e099386de2e5ee46b457ed84533c2450866872b and a6e8da0c25c7f5e391cafa9ae789661111661207. No test/build run.


## 29. User-model adoption temporary symlink write (upstream v0.2.14 + current fork/main)

A targeted re-review of the model downloader's separate "adopt a supplied model" path found a write sink not covered by the earlier `.part` hardening. The exact upstream v0.2.14 blob is `ba55bbb1247e7f85443db82614c529c4e0e21a35`; current fork/main after remediation is `3e9ab682d5f26757572b8b5516d9684163abf3fe`. `models::adopt()` used `partial.with_extension("chosen")` and `std::fs::File::create(&copy)`. On Unix and Windows, ordinary create follows a pre-existing final-component symlink/reparse point and truncates its target. A local actor able to plant that predictable sibling in the app's private model folder could redirect writes outside the folder when the user adopts a model from disk. This is distinct from MODEL-PARTIAL-SYMLINK-001: the latter protects the streamed download partial, while this finding concerns the adoption-copy temporary.

Current fork/main remediation: commit `f5acf8a0627034460f941ff7bcd4b6065f07eb7d` adds `create_adoption_temp()`, which tries unique same-directory names and opens them with `OpenOptions::create_new(true)`; the returned file handle is used for all copy writes. A Unix regression test plants a symlink at the former predictable `.chosen` name, adopts a known-digest file, and checks the outside victim bytes remain unchanged and the adopted bytes are correct. The change and test are source-committed only; Cargo tests/build and Windows runtime behavior have not been verified. The generated temp path is still renamed by pathname after the handle is closed, so a hostile concurrent writer with access to the private directory remains part of the broader local TOCTOU threat model; no race-proof descriptor-relative rename claim is made.

## 30. Follow-up review of model/updater completion boundary

The downloader now keeps an opened partial handle during network writes, but `models::fetch()` subsequently verifies the pathname with `verify(partial, sha256)`; updater `download_package()` similarly verifies the pathname and then renames it. The verified file identity is therefore not cryptographically bound to the inode later consumed/renamed if a concurrent local actor can replace the directory entry between write completion, hash open, and rename. This is retained as an **unconfirmed local TOCTOU hypothesis**, not a confirmed exploit: exploitation requires concurrent write access to the app's private data directory, and a safe fix likely needs an opened-handle hash plus platform-appropriate handle-relative publication or a carefully controlled private staging directory. Do not close this item based on the static symlink/hard-link checks alone.


## 31. AppImage update staging symlink write (upstream v0.2.14 + current fork/main)

The exact upstream v0.2.14 source blob for `src/crates/concat-host/src/updates.rs` is `d1cb69c72df29c32c7d7a68eea3b641880bf1633`. Its `replace_appimage()` formed a predictable sibling path by appending `.new` to the `APPIMAGE` path, then called `std::fs::copy(package, &staged)`. The copy operation opens/truncates the destination and follows a pre-existing final-component symlink. A local actor able to create a symlink at that staging path in the directory containing the AppImage could redirect the update write to another file. The same vulnerable implementation is present in the fork before remediation. This requires local write access to the AppImage directory and a user-triggered update; it is not a remote unauthenticated path.

Fork remediation: commits `a118091de264b4609b79fd6539ec36ed6a27c63c` and `4f465ca5f4ef92a480b94682abd6d45a39949cbb` replace pathname-based `std::fs::copy` with a unique sibling reserved by `OpenOptions::create_new(true)`. The package is copied through the returned open handle, executable permissions are set on that handle, bytes are synced, the handle is closed, and the temporary is renamed over the AppImage. A Unix regression test creates the former predictable `.new` symlink to an outside victim and asserts that the victim remains unchanged, the AppImage receives the new bytes, and the planted symlink remains. Current fork blob after the final source adjustment: `aff37ea1ecf9cc377b5f6f4e58e78702ad6ff0aa`. The staging file is also created with Unix mode `0700` while incomplete. The test is source-committed but not executed; no Rust build/test or Linux runtime update has been run. The rename publication boundary is still pathname-based; this patch closes the pre-existing predictable staging symlink sink, not every possible concurrent directory-entry race.


## 32. Updater staging directory symlink can redirect stale-file cleanup (upstream v0.2.14 + current fork/main)

The exact upstream v0.2.14 `updates.rs` blob is `d1cb69c72df29c32c7d7a68eea3b641880bf1633`. In `download_package()`, the updater called `create_dir_all(folder)`, then enumerated `folder` and called `remove_file` on every entry except the current package's partial. If the expected app-owned `updates` directory is replaced with a symlink to another directory, `create_dir_all` follows it successfully and the cleanup loop operates on the symlink target. A local actor who can plant the link and cause an update could therefore delete files in the target directory (non-empty subdirectories are not recursively removed by this loop). This is a local filesystem threat requiring write access to the relevant app-data parent; it is not remote unauthenticated.

Fork remediation: `ensure_update_folder()` now creates the directory if absent, then uses `symlink_metadata()` to reject a final-component symlink, non-directory, and Windows reparse-point directory before enumeration. Unix regression test `downloading_a_package_refuses_an_updates_directory_symlink` creates an outside directory with a sentinel, symlinks the update folder to it, calls `download_package()`, and asserts the operation fails while the sentinel remains unchanged. Commits: `033bb7bd3fa0ea2b24e9d5127c91b4215e390262` and `bba844e2499e77b2f7605555777c1eabf4a2b5b9`. Current fork blob after formatting follow-up: `cd77f5e4c8ea7ec3d79bc476f192e49703a0ae85`. The test is source-committed but unexecuted. This is a final-component check, not descriptor-relative filesystem confinement: a concurrent local actor able to replace the directory after validation may still race the subsequent enumeration and file operations. Parent-directory trust and race-resistant directory-handle operations remain review items.


## 33. Model and update package verify-then-publish boundary (hypothesis; unconfirmed)

The current fork's model downloader in `src/crates/concat-host/src/models.rs` opens a partial file with symlink/hard-link checks and retains the handle while streaming. However, after the attempt returns, `fetch()` calls `verify(partial, sha256)`; `verify()` hashes by reopening the pathname with `File::open`. The updater follows the same pattern in `src/crates/concat-host/src/updates.rs`: `download_package()` calls `models::download()`, then hashes the partial by path, then renames the partial path to its final package name. The settings UI's `install_version()` then passes the returned path directly to `updates::install()` in the same worker flow (`src/crates/concat/src/panes/settings.rs`).

A concurrent local actor with write access to the staging directory may be able to replace the partial directory entry after verification but before the rename, causing an unverified replacement to be published and installed. This is **not confirmed**: no race reproduction or filesystem-handle-relative publication analysis has been completed, and the actor needs local write access to the app's private staging directory. Keep it as a TOCTOU hypothesis, not a confirmed vulnerability. The current symlink/hard-link checks protect the open used during streaming, but do not by themselves prove the pathname still names the same inode at the later hash and rename steps.

Potential robust direction: hash the already-open file handle, preserve identity through the final publication step, and use platform-appropriate directory-handle-relative operations or another race-resistant publication primitive. Do not mark resolved by adding another pathname `symlink_metadata` check alone.

## 34. TEMPLATE-SAVE-SYMLINK-001 — template save path follows a pre-existing bundle symlink (confirmed source finding; patch committed)

Upstream `v0.2.14` `src/crates/concat-host/src/templates.rs` blob `c981f9538a191b97034639aa67edc791b018ebf9` and the fork's pre-patch source had the same unsafe setup in `save()`: `root.join(MANIFEST).exists()` was the only collision check, followed by `create_dir_all(root/assets)`. Two cases are relevant: a pre-existing symlink at `root` redirects creation into its target; and an existing root with a dangling symlink at `template.json` is not detected by `exists()`. Later bundle file copies and writes could follow attacker-planted links and affect files outside the template library. The attacker needs local write access to the app config/template directory and the user must invoke template save; no remote attack path is established.

Fork patch commits: `5a7b4187fbd5b8cb0299bad9460072585c0442d6` adds `projects::write_bytes_whole()` on the existing temp/create-new/rename primitive. `f166d9dc82ea5c5da131b91660dbdff1cbb3b10a` changes template save to create the library, reserve the bundle root with exclusive `create_dir()`, create the assets child non-recursively, write manifest/poster via the whole-file helper, and copy asset files via `projects::copy_whole()`. Two Unix tests cover a pre-existing bundle-root symlink and a dangling manifest symlink in an existing bundle root. Verified current fork blobs: `projects.rs` `c1208ad200c4cf9bcd5f7c4f04abcf21d1386c35`; `templates.rs` `5ffa12b551ee332496ae65c36ae0fff92b542a7e`. Tests are committed but unexecuted. This is not a claim of race-free confinement against a concurrent actor replacing the newly-created root; descriptor-relative directory operations remain a hardening opportunity.
## 35. PACKS-METADATA-SYMLINK-001 — pack metadata writer follows a planted final-component symlink (confirmed fork-local finding; patch committed)

The fork's `src/crates/concat-host/src/packs.rs` uses `Kept::write()` to persist `effects.json` and `Trials::save()` to persist `trials`. Both call `write_whole()`. Before remediation, `write_whole()` used `std::fs::File::create(path)`, which follows an existing final-component symlink and truncates its target. `bring_level()` calls `kept.write(root)` as part of processing a verified index, so an attacker with local write access to the packs directory could plant `effects.json` as a symlink to another file writable by the app and have a subsequent sync overwrite it. The trials file used the same unsafe sink. This is local and user/app-operation dependent, not a remote unauthenticated issue. This implementation is in the fork's current pack subsystem; it is not asserted as an upstream v0.2.14 finding.

Patch commit `e131071bcf6f9ae939e03e2576c037322da1f9bc` changes `write_whole()` to delegate to `projects::write_bytes_whole()`, the temp/create-new/rename primitive. Unix test `pack_metadata_write_replaces_a_symlink_without_following_it` plants `effects.json` as a symlink and checks that the external victim is unchanged and the metadata entry is now a regular file. Verified fork blob: `1f8cc3c92527673ae8e36b5ef2246f5f9e198897`. Test and build are not run. Parent-directory symlinks and concurrent directory replacement remain outside the claim.
## 36. PACKS-DIR-SYMLINK-001 — pack sync follows a symlinked effects directory during package cleanup (confirmed fork-local finding; patch committed)

The fork's pack `take()` formed `folder = root.join("effects")` and `staging = root.join("staging")` without validating either directory. `write_package()` may call `remove_dir_all(folder.join(id))` when replacing an existing package; the stale-package cleanup loop calls `remove_dir_all(folder.join(gone))`. If the final `effects` component is a symlink to an external directory, these child paths resolve through it and a normal signed pack update/removal can recursively delete an external package-named directory. The threat requires local ability to plant the symlink under the app's packs directory plus a sync that processes the relevant package; it is not remote unauthenticated. This is a fork-local pack subsystem finding, not attributed to upstream v0.2.14.

Patch commit `f89f7abff8241cbf7f47ba92c58248f0c4e40902` adds `ensure_pack_directory()` and makes `take()` validate both `effects` and `staging` before any package state or mutation. It rejects a final-component symlink/non-directory and Windows reparse point. Unix regression test `pack_sync_refuses_a_symlinked_effects_directory` checks an outside sentinel remains intact. Verified fork blob: `14a7101eaa5cbc0451f2c226d151c2057f6badfa`. Tests/build are unexecuted. Parent-directory symlinks and a concurrent replacement after validation are not covered by this path-based guard.
## 37. PROJECT-CACHE-SYMLINK-001 — Clear Cache follows a symlinked cache root (confirmed upstream v0.2.14 and fork; patch committed)

Exact upstream v0.2.14 source: `src/crates/concat-host/src/projects.rs`, blob `5c8776fee33893a9206959943b00dc7eca7fd343`. The code checked `cache_dir.exists()` and then passed the path to `sweep_dir()`. `exists()` follows a symlink, and `read_dir()` follows a symlinked directory. The sweep recursively removes unreferenced files and empty directories; a planted `project/cache` symlink can therefore cause Clear Cache to remove data from the symlink target outside the project. The same unsafe pattern existed in the fork before this patch. A local actor must be able to modify the project directory and the user/app must invoke cache clearing; this is not remote unauthenticated.

Fork patch commit `7a2cd7a878bfa8e377f69ce3dff897bb54e09f91` replaces the `exists()` check with `symlink_metadata()`, rejects symlinks/non-directories, and rejects Windows reparse points. Unix test `clear_cache_refuses_a_cache_directory_symlink` creates an outside sentinel and asserts it survives. Verified fork blob `projects.rs`: `8c1a0d90a7dcbfee1b5658cde276211dc0dba30c`. The source and test are committed but unexecuted. This is a final-component guard; concurrent replacement after validation and symlinks in parent components remain open hardening concerns.
## 38. DATA-MIGRATION-SYMLINK-001 — Windows legacy data migration adopts symlinked folders (confirmed upstream v0.2.14 and fork; patch committed)

Exact upstream v0.2.14 source `src/crates/concat-host/src/dirs.rs`, blob `17ab10fba7e1924c51ab014f7edca0840a4c2eb0`, used `old.is_dir() && !new.exists()` before `rename(&old, &new)`. `is_dir()` follows directory symlinks/junctions; rename moves the symlink entry. `AppDirs::locate()` invokes this migration on Windows between roaming `%APPDATA%` and local `%LOCALAPPDATA%`. A local actor able to plant a symlink/junction in a legacy child folder (for example `whisper-models`, `updates`, or `voices`) can cause that link to be migrated under the new data root, after which later app operations may write through it to an external target. The destination `exists()` check also fails to detect dangling symlinks. This is a local Windows startup/migration scenario, not remote unauthenticated.

Fork patch `e5cbbc6938fb9db0cc7cf09b879d23fa0de5352c` adds `is_real_directory()` based on `symlink_metadata()`, rejects symlinks/non-directories and Windows reparse points, and changes destination occupancy detection to `symlink_metadata()` so dangling links are not treated as absent. Unix regression test `migration_does_not_adopt_a_symlinked_data_folder` verifies the link stays behind and an outside sentinel is unchanged. Verified fork blob `dirs.rs`: `17a852d50cf480f1550827089da3d591a590a0ce`. Tests/build unexecuted. The path-based check is not claimed race-free against a concurrent local replacement.
## 39. MEDIA-CACHE-SYMLINK-001 — artwork/waveform cache writes follow a symlinked project cache directory (confirmed fork-local; source patch and test committed)

Fork pre-patch `media.rs` used `artwork_file()` to form `project/cache/<key>` without checking `cache`; `peaks()` created the parent and wrote the cache file directly, while `write_artwork()` created the parent and wrote a predictable `.part` path. A local actor able to plant `project/cache` as a symlink could redirect cache writes outside the project when waveform/artwork generation runs. This is a local project-folder threat, not remote unauthenticated. Upstream v0.2.14 parity is not asserted because the exact tag source was not successfully fetched in this batch.

Patch `68acba1d71ddb407dd2590a964224e38d6380a08` adds `symlink_metadata()` validation for the cache root (including Windows reparse-point rejection), creates a missing cache directory non-recursively, and routes waveform/artwork writes through `projects::write_bytes_whole()`. Test commit `8c3cf5cc61d781ad6c5f0d33cbaf19dbd46b4779` adds Unix test `artwork_cache_refuses_a_symlinked_cache_directory`, which checks an outside sentinel remains unchanged and the cache symlink is refused. Current `media.rs` blob `d78c1659395154fda11f5d516f87bfbb948f7637`. Source/test presence verified; Rust test/build/format/runtime execution not available. Static path validation is not claimed race-free against concurrent replacement or parent symlinks.

## 40. ACCOUNT-TOKEN-SYMLINK-001 — sign-in persistence follows a planted token-file symlink (confirmed fork-local; source patch and test committed)

Fork pre-patch `account.rs::write_private()` opened the final token path with `create(true).truncate(true)`, which follows a pre-existing symlink and truncates its target before writing the sign-in bearer token. A local actor able to plant a symlink in the app config directory could redirect a later successful sign-in write to another app-writable file. This requires local config-directory write access and a sign-in completion; it is not remote unauthenticated. Upstream v0.2.14 parity is not asserted because the exact tag source was not verified in this batch.

Patch commits: `9c51975b7db48a04561aeaa917bdfae7e1f2812c` adds `projects::write_private_bytes_whole()`, which uses the existing exclusive sibling temporary, sets Unix mode `0600` before writing, flushes, and renames over the destination; `a629915d52f47585d173b87a0767beb7a14bff40` switches `write_private()` to the helper and adds Unix regression test `saving_a_sign_in_does_not_follow_a_symlink_at_the_token_path`. Current blobs: `projects.rs` `363bd548377acb29367d1995acdc4599b2998dde`; `account.rs` `4523b15e9b2e5cc3712926d77c4298a61f1fb878`. Source/test presence verified; tests/build/format/runtime execution not available. Parent config-directory symlinks and concurrent replacement are not covered.

### MEDIA-CACHE-SYMLINK-001 follow-up — poster cache sink included (2026-12-24 17:27 WIB)

A further sink in the same cache root was found during the post-patch grep: `poster_frame()` previously wrote `cache/poster.jpg` after `create_dir_all()` using `std::fs::write`, independently of `artwork_file()`. Commit `d042ca9d9474fe4bc7d7486fdeae16cba4d1ffc3` now obtains the poster destination through `artwork_file(project, "poster.jpg")` and publishes bytes through `projects::write_bytes_whole()`. Current `media.rs` blob: `0cba8fe8f1f568278bb283c576d6518c4d305c19`. Re-fetched source confirms the poster path uses the guard and safe writer. Push workflow query returned zero runs; tests/build remain unexecuted. The prior Unix regression test covers the shared artwork-root validation helper, but there is no isolated poster-frame symlink test yet.

### MEDIA-CACHE-SYMLINK-001 regression coverage extension (2026-12-24 17:29 WIB)

Commit `80175029772452531ae6de4f2f4ed802659218df` extends `artwork_cache_refuses_a_symlinked_cache_directory` to assert `poster_frame()` also refuses the planted cache symlink before attempting poster extraction. Current `media.rs` blob: `dc13383d8fb26692e66e59eac9cd0509e75034e5`. Re-fetched source confirms the assertion and guarded poster destination; push workflow query returned zero runs. This remains source-level test coverage only; it has not been executed.

## 41. VOICE-LIBRARY-SYMLINK-001 — voice root symlink redirects saved recordings and recursive deletion (confirmed upstream v0.2.14 and fork; fork patch/test committed)

Upstream tag `v0.2.14` exact blob `039d4b3099528acd99e44ec59c03498c6e8b0d6d` was fetched and compared to the fork's pre-patch blob (same blob). `voices::save()` did not validate the `<data>/voices` root and used a predictable staging path with `remove_dir_all()` then `create_dir_all()`. `voices::list()` used `read_dir()` through a symlinked root and did not require each entry to be a real directory. `voices::remove()` recursively removed the listed `voice.dir`; with the root redirected to an external directory, a listed external voice could therefore be deleted on user request. Saving could similarly place WAV, JSON and picture data outside the app library. Local write access to the data directory and a user/app voice operation are required; no remote unauthenticated attack is implied.

Fork patch `4fe058ffca6f12c313980692fa9a178ac47571a0` validates the final voice-library component with `symlink_metadata()` (and Windows reparse-point checks), refuses symlinked child folders, and reserves staging using exclusive `create_dir()` rather than following a predictable pre-existing path. Test fixture refinements: `55ace087718fbfe7c2287c4b6f0e05b4912bf38b`, `a18df79e21b0c08002b6f33331ffb6199150ac4a`, `87e5242fda848fce8248e79df29423cd316c1921`. Current fork blob `84b19896a7fee323788d5e48b81d375d59f42592`. Unix regression test checks the symlinked root is not listed or written through and that removal cannot traverse it. Test/build/format/runtime execution not available. This is path-based final-component hardening, not a descriptor-relative guarantee against concurrent swaps or symlinked parent components.

## 42. SOUND-LIBRARY-SYMLINK-001 — user audio library root, index temp and import destination follow symlinks (confirmed upstream v0.2.14 and fork; fork patch/test committed)

Upstream v0.2.14 exact blob `5758fd7fb2e8c0ed25800a5c068efee1bfa6aba4` was fetched and compared to the fork's pre-patch source. `Library::at()` followed a symlinked `audio` root and accepted symlinked files. `prepare()` followed a symlinked root via `create_dir_all()` and used `std::fs::copy()` to a name selected with `.exists()`, which misses dangling symlinks. `Library::save()` used predictable `library.json.partial` with `std::fs::write()`, following a planted symlink and truncating its target. The result is external file creation/write on import or arbitrary file overwrite during index persistence, plus app reads of audio outside the intended library if the root is redirected. Requires local write access to app data and an ordinary audio import/library operation; not remote unauthenticated.

Fork patch `5147a7586707736bf01b2e64275dc0544b61c46d` validates final audio-root and regular-file entries, refuses symlinked index/audio files, replaces index writes through `projects::write_bytes_whole()`, and copies imports through `create_new()`. Tests: `af39874bddfe110420506e1670819e19d2cb0235` (root symlink and dangling symlink name), `6442930492256fbb80be79a234954686a58bc9bc` (partial index symlink), and `8c31681f60042804d09ab0afc6909d83ba58c12f` (trait import required by copy). Current source blob `91dee31e6d70c04d8eccf683254fd06520ffd687`. Tests/build/format/runtime execution not available. The guard is path-based, final-component only, and not race-free against concurrent path replacement or symlinked parent components.

## 43. SOUND-CACHE-SYMLINK-001 — downloaded sound cache root and cached file entries follow symlinks (confirmed upstream v0.2.14 and fork; fork patch/test committed)

Upstream v0.2.14 exact source blob `5758fd7fb2e8c0ed25800a5c068efee1bfa6aba4` matches the fork's pre-patch `sounds.rs`. `fetch_catalogue()` created `<data>/sounds` recursively and wrote `manifest.json` directly; `cached_catalogue()` read it without checking the cache root or manifest entry. `fetch_sound()` accepted `target.is_file()` as a cache hit without digest verification, which follows a symlink and could return arbitrary local file content as an official sound. Cache downloads also followed a symlinked `sounds` root. Local app-data write access plus sound catalogue/download use are required; not remote unauthenticated.

Fork patch `8240ded9d3551c11393199957f2f94c39ec16997` adds a real-directory guard for the cache root, regular-file checks for cached manifest reads, and writes the manifest through `projects::write_bytes_whole()`. `d2a8b82706bf8a058b877485d1f4a3f700f9cd1f` adds Unix tests for a symlinked cache root and manifest. `42c53697675bd830ba57ae929f1c49c95ca213ea` adds `accept_cached_sound()`: cache hits must be regular files whose digest verifies; symlink entries are unlinked without reading their target; invalid regular cache files are discarded. It adds `cached_sound_rejects_symlink_without_reading_its_target`. `23de05b350313f12518afc3bd187e990ac2c6b65` is a cleanup-only binding change. Current `sounds.rs` blob `1f543aea5937e56477bc06dd94597eb2f6e64383`. Source/test presence verified, but no Rust tests/build/format/runtime execution. Verification still reopens a pathname and is not claimed race-free against concurrent replacement; cache-root parent components are not fully descriptor-confined.

### VOICE-LIBRARY-SYMLINK-001 follow-up — reject linked voice metadata, samples and pictures (2026-12-24 18:17 WIB)

A second-order read path was found inside otherwise real voice folders: `list()` previously read `voice.json` through a symlink, accepted `sample.wav` via `is_file()` (which follows symlinks), and exposed picture paths without checking their file type. This could make the voice shelf read external metadata/audio/picture files. Commit `4301d38d806934b77ae4ab9e2b3f42e676e9d56a` now requires `voice.json` and `sample.wav` to be regular non-symlink files, checks that the metadata ID matches the child folder name, and omits linked/non-plain picture paths; commit `fd84cde0ef6be41ae2d94d9828e396a91d4293e5` normalizes the folder-ID comparison. Unix regression test `voice_listing_never_reads_symlinked_metadata_sample_or_picture` covers linked manifest/sample rejection and linked picture omission. Current `voices.rs` blob: `65a82a41e72db02e46716979d38cb61afa8ca77f`. Source/test presence verified; tests/build/format/runtime not run. This extends `VOICE-LIBRARY-SYMLINK-001`; it is not a separate finding ID.

### SOUND-LIBRARY-SYMLINK-001 follow-up — preserve safe cleanup semantics (2026-12-24 18:24 WIB)

A review of the new exclusive-copy path found a cleanup edge case: if `create_new()` failed because the selected destination already existed, unconditional error cleanup could remove an entry the current operation had not created. Commit `27593ea49dc114fa427db98f1ce19d74c53f8f79` now removes a partial destination only after this operation successfully reserved it. The same commit preserves the documented behavior that deleting a sound whose copy is already missing still forgets it from the index; regression coverage was added in `803c574e85337e4acfda286cc42f7313fb35f884`. Current `sounds.rs` blob: `986153c22f4a6a6c8346ac1b35457f75109834ea`. Source/test definitions re-fetched; test execution unavailable. This is a correctness follow-up to `SOUND-LIBRARY-SYMLINK-001`, not a new security finding.


## 37. TITLE-CACHE-SYMLINK-001 — title cache root and file writes

Compared upstream `jub0t/Concat@v0.2.14` `titles.rs` blob `57928ee63ca67a1f423d2b834573ad3b5d4e431f` with fork pre-patch blob `3d87998e6a93ca865d66624625a100c25de70ee1`. Both had the same vulnerable cache operations: `Titles::new` swept `data/titles` without rejecting a symlink; sweep traversed the directory and deleted stale PNG/JSON entries. Painting wrote predictable PNG and JSON paths with `std::fs::write`; caption preview and caption-card caches similarly wrote under `data/caption-previews`. A local actor able to replace the final cache root with a symlink could redirect writes and cleanup outside the intended cache.

Fork fixes: commit `225599216f85d46ee3809cef5692c7218ae0bb10` adds final-component real-directory checks, fail-closed sweep, regular-file checks, and exclusive-temp replacement for cache artifacts. Commit `d0c27c295007fba58d5fe6350d3977848d00f90d` adds a Unix regression test for a symlinked title cache root and an outside sentinel. Current blob `474edc93beea3f41f2ad62967ec5816f4bdccfae`. These are source-level changes only: tests/build/format/runtime were not executed. Parent-component symlinks and TOCTOU replacement remain open limitations.


TITLE-CACHE test correction: commit `0193fd6b2aef9f593df856724111a729dbf88e41` replaces the earlier preview-call assertion with direct assertions against the `titles` cache root guard and `sweep`. Latest source blob is `8a7bc8cbdf7569b6e71416b16032b028a866f2bb`. Not executed.

## 38. TEMPLATE-LIBRARY-SYMLINK-001 — templates library root

Compared upstream `jub0t/Concat@v0.2.14` `templates.rs` blob `c981f9538a191b97034639aa67edc791b018ebf9` and fork pre-patch blob `5ffa12b551ee332496ae65c36ae0fff92b542a7e`. The prior fork patch protected a bundle's final directory but did not validate the parent library `config/templates`. Save/list/delete therefore followed a symlinked library root and treated the external target as the app's template library. A local actor able to plant that final-component symlink could redirect save and cause list/delete operations to operate on external template content.

Fork commits `26dada310d222c71998d1c4ce318d353dc20e78e` and `8a57be5ce6bdeead599201eba1dcf6c7017f434c` add root validation to save/list/delete and a Unix regression test. Latest source blob `bf8e6afb3b42e6b3878085cfe283c3bce8b9ed87`. The test is unexecuted; parent-component symlinks and TOCTOU remain limitations.


Formatting-only follow-up: `titles.rs` now at blob `0d9c7431e2e9ee905ef2b6d35b1333f867e80b46` (commit `03f2244bbfb767b6f7ca31bade0900fa9d889fb6`); `templates.rs` at blob `d9e96c9d37fb8fbf11699f26b8c6926bdc07b967` (commit `ef9c26588c60ccc3862b7e12c507c67cf16926cd`). Semantics unchanged; no formatter or tests executed.

## 39. CARD-CACHE-SYMLINK-001 — card/still cache symlink writes

Compared upstream `jub0t/Concat@v0.2.14` `cards.rs` blob `f63edf6a426c97a454e12eb7629f6ebe6b9234b9` with fork pre-patch blob `5650a6927796a0eaafa10ec2afcef3e5fd45272b`. The same unsafe sinks exist in both: `write_card()` writes a predictable `.jpg.part` via `std::fs::write`; `still_in()` writes predictable `still.jpg`; neither validates the card-cache root. A local symlink at the partial file can redirect the write to an external target; a symlinked cache root redirects cache operations. `prune()` and `Card::is_drawn()` also followed the cache root/card file without rejecting symlinks.

Fork remediation: `24f74852e06d77e2e5fc965cf9cf1cee385f879a` adds final-component directory and regular-file checks, fails closed before pruning a linked root, and uses the existing exclusive-temp replacement helper for card and still writes. `56099268d934d639d6a87692294e2ad2f911dbea` adds Unix tests for linked root, linked still, and planted partial-file symlink. Latest `cards.rs` blob `89c234ac1d2e21571310857f42efc24ca3d009da`. This is source-level remediation only; no Rust tests/build/fmt/runtime run. Parent symlinks and TOCTOU remain limitations.


## 40. RECORDING-OUTPUT-SYMLINK-001 — recording output and WAV repair

Compared upstream `jub0t/Concat@v0.2.14` `record.rs` blob `c16768784a77d0eca2c3c4d20963019083707de3` with fork pre-patch blob `aa8e945ef5e2063fe0f9193e1ef04fc17f40bb4d`. `WavWriter::create()` used `File::create(path)` on a new recording destination, following a pre-planted symlink and truncating its target. `repair()` likewise read through a symlink and reopened the path for header writes.

Fork commits: `9a7e0dbb2a3407dfc3e04f122c83729be411c2df` changes new recording creation to `OpenOptions::create_new(true)`; `f4f72398da3865ecdb4907e1f9e1ceff831326c8` adds existing-file and Unix symlink regression tests; `c63c60d5e84eaccbd6d92f9deb6e1ae98b16534f` preserves read-only no-op repair while checking the path before any mutation. Latest `record.rs` blob `49e4721a48d6cf7e0a4a8fedad98d852151ad4e5`. Source/test definitions committed only; not executed. `repair()` still uses path-based validation and is not claimed race-free. Note that `create_new` changes overwrite semantics: an already-existing chosen destination now returns an error rather than being truncated; verify the UI handles that clearly.


## 41. ENHANCE-OUTPUT-SYMLINK-001 — enhancement partial output paths

Compared upstream `jub0t/Concat@v0.2.14` `enhance.rs` blob `a7ac19d70b68e70aa902239c4ab2521cbebf63f4` with fork pre-patch blob `c1ed294e8ff9ca2f120a8e5f0107117236876e79`. The still branch used `File::create` on predictable `part.png`; footage and audio/mux branches sent predictable `part.mp4`, `part.m4a`, and `muxed.part.mp4` paths to output writers. The project `cache` directory was not checked here, despite `projects::clear_cache()` having its own root guard. The cache-hit test used `Path::is_file()`, which follows symlinks.

Fork remediation: `54566a7d558f1fc0711d76266249d581318a260e` adds final-component cache-root validation, regular-file cache-hit checks, and exclusive reservation for each partial output before the writer opens it. `e3f3e4570a3a5e7aa20467dfae87829323fc49db` adds Unix regression tests for a linked cache root and linked partial output. Latest `enhance.rs` blob `a0b08f71de564e924c46c6f96b8a8ff102817f66`. Source/test definitions committed only; not executed. FFmpeg/audio writers reopen the path after reservation, so concurrent replacement is not claimed fixed; parent path components remain outside descriptor confinement.


## 42. LOG-FOLDER-SYMLINK-001 — log folder and active log path

Upstream `jub0t/Concat@v0.2.14` `src/crates/concat-log/src/file.rs` blob `b11623c853bf1f719077951079a55f3240db7eac` matches the fork pre-patch implementation. `RunFile::create()` created and pruned the log folder without rejecting a symlink; `runs()` traversed linked roots and included symlinked log files; `previous()` could read those files; and `drop_the_middle()` reopened the active log pathname for rewriting. A local actor with write access to the app data folder could redirect log creation/pruning/read or, after replacing the active path, the cap-rewrite operation.

Fork commits: `458fcd74070dd741bc937419389ab8aafbb5b250` validates the final log directory, rejects linked/non-regular run entries, and uses a cloned read/write handle for truncation rather than reopening the path. `8b344c2fb6c703e1472cdf34cc25ba102d5c3619` adds Unix tests for linked root and linked log entries. Latest `file.rs` blob `837d91758274558e930254994a2869ca62a467e6`. Tests/build/format/runtime remain unexecuted; parent-component symlinks and concurrent replacement are still limitations.


## 43. MASK-STORE-SYMLINK-001 — cutout mask and smart-stroke cache

Upstream `jub0t/Concat@v0.2.14` `src/crates/concat-vision/src/store.rs` blob `693d9439a07d890366568afe17648cd26c604937` matches the fork pre-patch source. `MaskStore::open()` traversed a symlinked mask store and read `model`/PNG entries through symlinks; `set_model()` and `put()` wrote with `std::fs::write`; `clear()` deleted masks and recursively removed `strokes` without validating the root. Stores live under the project cache, with smart-stroke region stores nested below them.

Fork commits: `b870efd2a4acf3db354d712f01979704135cb89f` adds cache-chain validation, regular-file filtering, and exclusive creation for regenerable artifacts; `f3e3e8d2f4549402e1f3e38fbf81e5491abbcdfe` adds Unix root/file symlink tests; `cbd9590140b71a93e9defb7c8817b0562297d08e` adds parent-chain validation to mask loads. Latest `store.rs` blob `a124b228a004ded715c11002ff25444ebe2acfee`. Tests/build/format/runtime remain unexecuted; concurrent path replacement remains a limitation.


## 44. TRIPWIRE-SYMLINK-001 — cutout/stabilization job marker

Upstream `jub0t/Concat@v0.2.14` `src/crates/concat-host/src/jobs.rs` blob `9e82ba932dab5a716563fad1f5be2504cded22e5` matches the fork pre-patch source. `Tripwire::arm()` followed a linked job directory and wrote the predictable `running` marker with `std::fs::write`; `tripped()` read through a linked marker; `clear()` and `Drop` removed the marker without validating the parent directory.

Fork commits: `57ca33e00cb2c49876a59e603e76c81f04525b2c` validates the directory chain, creates markers exclusively, and fails closed on linked marker files; `a3026bdcad9b8feca94f17f21033be5ff1f151a3` adds Unix tests for linked directories and marker files. Latest `jobs.rs` blob `ec4f7aeaffefac81f53a7203327c825ab42c6a4c`. Source/test definitions committed only; not executed. Parent path and concurrent replacement races remain open.


ENHANCE follow-up: commit `b3ab0a6ceaba6d78142371268e6024ba37212b00` releases the reservation handle as soon as FFmpeg has opened the partial video output, before encoding and final rename. Latest `enhance.rs` blob `6c82a62a4374553300039335bea2675a18245e7e`. No tests/build/format/runtime run; concurrent path replacement remains possible.


## 45. PROXY-CACHE-SYMLINK-001 — proxy outputs and sweep

Upstream `jub0t/Concat@v0.2.14` `proxy.rs` blob `b7a26bd6ee7909bba90bfd5168bbab9f71ba0a49` and fork pre-patch blob `0d7af8c1bb523384d6963d58dee3d8a53e690863` show predictable `part.mp4` passed to FFmpeg without exclusive reservation, unvalidated `cache/proxy` traversal during sweep, and `is_file()` cache-hit checks that followed symlinks. Fork commits `7c662b238013db19391b4254271ba4f2f42582a7` (source) and `61fc3bef561cee8eb04827dc949c2f4f1b3377ca` (Unix regression tests); latest blob `7d1783a59ea39b5e925aa17655b8798b556740bd`. FFmpeg reopens the reserved path, so concurrent replacement remains open; tests/build/runtime not run.

## 46. REVERSE-CACHE-SYMLINK-001 — reverse audio/video/segment outputs

Upstream `jub0t/Concat@v0.2.14` `reverse.rs` blob `92dfad2ac225d89e16e10ece2dbe9f3bd7c7b255` and fork pre-patch blob `ae4555bb468f2fd4ab904d74089fbb2d0432fb25` show deterministic partial audio/video/mux/segment paths passed to writers without exclusive reservation and `is_file()` cache-hit checks. Fork commits `5b56692d9f70dc03a2c8cfa805317df44bb63888` (source) and `f756175d954d65dacba5ca7a7a5a2e8a51dcba2d` (Unix regression tests); latest blob `2f5d397c714bef5ea5d818e0203b99c8492ac602`. Writers reopen reserved paths, so concurrent replacement remains open; tests/build/runtime not run.

## 47. PLAYBACK-PCM-CACHE-SYMLINK-001 — decoded audio cache

Upstream `jub0t/Concat@v0.2.14` `playback.rs` blob `68109026949037ac22880ae600c257001e3ccee2` matches fork pre-patch. `decode()` followed symlink cache hits and wrote predictable `{key}.wav.decoding` with `File::create`; `sweep_plan()` traversed cache directories and `Pcm::open()` followed final symlinks. Fork commits `603aca897ba61fe2f03db9b01145a56af01740da`, `58771a3e449c7992f0dd8b76d6ba8e8ed3af7557`, and `5065bccd5c0bdb813ea92e473c9a5d328e595c3e`; latest blob `e77234c9ba3b6a9a6196e449427c3a2a90598461`. Unique create-new temporaries and cache-chain/file checks are source-level only; tests/build/runtime not run.


PLAYBACK follow-up: `ddea75f887c874e5d9d44116ca5209a72d74ef2d` changes the exclusive temporary helper to return typed I/O errors; collision handling now uses `ErrorKind::AlreadyExists`. Latest `playback.rs` blob `1c1cabf8bc95396fb6b444bfa85f3d509d794908`. Tests/build/runtime not run.


## 48. STABILIZE-MOTION-CACHE-SYMLINK-001 — motion analysis cache

Upstream `jub0t/Concat@v0.2.14` `src/crates/concat-vision/src/stabilize/store.rs` blob `768a28f06c1dd9472b43c17e2aca0cc454fa5ecd` matches the fork pre-patch source. `Motion::read()` followed linked motion directories/files; `Motion::write()` created a predictable `motion.part` with `std::fs::write`, then renamed it. A symlink at the partial path could redirect the write, and a linked cache root redirected motion cache access.

Fork commits: `69596f59350315ab8d9b17d6ba27979ccc455b85` validates cache components and file types and uses exclusive partial creation; `2b85ef980961549f2a18d56fc15c25240c557540` adds Unix tests for linked cache root and partial file. Latest `store.rs` blob `1776f9b7484f1d10d5f43ffe40f79a789a246f9a`. Source/test definitions committed only; not executed. Concurrent path replacement remains possible.


REVERSE follow-up: `5405a2f9ad76c8d71a4c361ed6b5f8491529e8be` moves mux-output reservation before the audio mix and drops the reservation when the mux writer is invoked, keeping the media error type unchanged. Latest `reverse.rs` blob `12fbf6e3f61df41ed11d99343d7d24c221ffc255`. Tests/build/runtime not run.


## 49. ACCOUNT-TOKEN-SYMLINK-READ-001 — account credential load path

Fork source review found `Store::File::load()` reading the configured token path with `read_to_string()` without rejecting a final-component symlink. The save path already used the exclusive private-write helper, but the load path could treat another readable local file as a credential and send it on a later authenticated request. Upstream v0.2.14 provenance was not established in this pass because the same `account.rs` path was not present upstream and no equivalent module was located.

Fork remediation: `3e3f9f57111ec4f1650f088e73ef03ae62bd89c1` rejects linked/non-regular token entries and Windows reparse points; adds Unix regression test for a symlinked token file. Latest `account.rs` blob `50803fdd403cd5a7ad58d18a15a8435f409dbec1`. Source/test definitions only; parent config symlinks and concurrent replacement remain limitations; tests/build/runtime not run.


## 50. PREFERENCES-STAGING-SYMLINK-001 — preferences save/load paths

Upstream `jub0t/Concat@v0.2.14` `src/crates/concat/src/prefs.rs` blob `0f534b2ac13d28a53838d5e855b86c262325c808` and fork pre-patch blob `2656e05ac2ac885431d8a2b41f1de7d31c7fb816` contain the same issue. `save_reading()` wrote a predictable PID-based `.part` file through `write_private()`, whose `create(true).truncate(true)` followed symlinks/hard links; the config directory was not validated. `load_reading()` followed a symlinked settings file.

Fork commits: `3ee03464b456052e7c96fd9c2f1249d854741411` adds directory/file checks and exclusive staging creation; `b5d608fdc71d97139435e3feeadc8f926d5fa1d8` adds Unix regression tests for staging, config-root, and settings-file symlinks. Latest `prefs.rs` blob `c252e79ee54dee3c51cb95800c681675a50298d4`. Source/test definitions only; not executed. Parent config path and concurrent replacement remain limitations.


## 51. FONT-CACHE-SYMLINK-001 — preset font installation

Upstream `jub0t/Concat@v0.2.14` `src/crates/concat/src/presets.rs` blob `7eb668cfb7eb07de5bfc482e5e211cae97b4e150` and fork pre-patch blob `cfaef2a82f2a7e340c1e390ca2e859be473b6a22` contain the same issue. `install_font_file()` used `is_file()` on the destination and then `std::fs::copy`; a dangling symlink made the check false and redirected the copy to its target. The fonts directory and font/preset entries were also read without rejecting symlinks.

Fork commits: `a80f4fc189377056e2343a779814f4c14c8c8c2f` validates directory/file entries and uses exclusive destination creation; `a903a71f223d4a036ee0d3edebdb7cea35f56e2d` adds Unix tests for linked font directory and dangling destination. Latest `presets.rs` blob `816463023b9cc59ea93100b9e047f41eaa4ccbe8`. Source/test definitions only; not executed. Parent config path and concurrent replacement remain limitations.
