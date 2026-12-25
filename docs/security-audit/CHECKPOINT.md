# Concat Security Audit — Checkpoint

- Date: 2026-12-24 (WIB)
- Repository: `sabathuza/Concat-Audit-Fork`
- Audited upstream release: `v0.2.14` (9 Dec 2026)
- Status: Ongoing; checkpoint only, not a security certification.

## Purpose and audit rules

Preserve confirmed evidence and completed checks so they are not repeated unnecessarily. Revisit a check only when source changes, new evidence arrives, or the previous inspection was incomplete. Distinguish confirmed facts, risk observations, and unverified hypotheses. Do not claim a patch is applied or tested unless evidence confirms it.

## APK identity and external scan

- APK: `Concat-0.2.14-android-arm64.apk`, 45.20 MB.
- Package/version: `app.concat.editor` / `0.2.14`.
- Target API 35; minimum API 26; ARM64.
- SHA-256: `fa596242f28896d8a82604fc62c2f284626b218841b635cfb12f7b98f9479271`.
- Hash was reported as matching the official GitHub release checksum.
- VirusTotal screenshot supplied by user: 0/60 detections at screenshot time. This is not proof of safety.
- APK signature verifies cryptographically, but certificate is self-signed:
  - Subject: `CN=Concat, O=Concat`
  - SHA-256 fingerprint: `923308579C0B6F4D6D9BE39C504F5F05F248FEEAE41D5CAECE23F058A29D6E2E`
  - Signature integrity does not independently establish publisher identity.

## Confirmed source-review observations

### Android manifest and storage
- File: `android-native/app/src/main/AndroidManifest.xml`.
- Permissions observed: INTERNET, RECORD_AUDIO, FOREGROUND_SERVICE, FOREGROUND_SERVICE_MEDIA_PROCESSING, FOREGROUND_SERVICE_DATA_SYNC, POST_NOTIFICATIONS, and WRITE_EXTERNAL_STORAGE limited to API 28 and below.
- TTS service discovery query is present.
- No SMS, contacts, location, or camera permission was found in the reviewed manifest.
- Main launcher activity is exported (expected); ExportService and FileProvider are not exported.
- FileProvider paths are configured in `android-native/app/src/main/res/xml/file_paths.xml`.

### Media import/export
- Reviewed paths include `EditorViewModel.kt`, `EditorScreen.kt`, `Templates.kt`, `ExportManager.kt`, `ExportService.kt`, `MediaCache.kt`, `NativeEngineBridge.kt`, and `ConcatApi.kt`.
- Observed import flow uses Android picker/document URIs, ContentResolver streams, and app-private copies for engine processing.
- Subtitle import uses a temporary file removed after processing.
- ExportManager writes output to app cache, copies to Movies/Concat via MediaStore, and shares via Android Share Sheet with read-URI permission.
- No upload was observed in the inspected import/export paths. This is not a complete whole-app dataflow proof.
- Full URI persistence/lifecycle review remains incomplete.

### Logging and GPU fallback
- Relevant files: `src/crates/concat-mobile/src/gpu_guard.rs`, `src/crates/concat-mobile/src/jni.rs`, `src/crates/concat-host/src/logs.rs`, `docs/LOGGING.md`.
- VirusTotal behavior screenshots showed app-private files named `gpu-guard` and a dated log.
- Source review identifies `gpu-guard` as expected GPU fallback state, recording rendering tier/build/system identity; tiers map to Vulkan, OpenGL ES, and CPU/software rendering.
- App exposes user-triggered Share Log and Copy Details actions. Copy Details includes app/engine versions, model, Android version, and ABI.
- Documentation describes local logging/no telemetry, but documentation alone does not prove all code paths never transmit data.
- Actual VirusTotal artifact contents were not downloaded/inspected.

### Network and account — version-scope correction
- Verified against the recursive Git tree for tag `v0.2.14`: `src/crates/concat-host/src/account.rs` is not present in that tag's tree. The earlier notes about optional Concat Hub device-code login, `CONCAT_HUB`, Bearer token storage, and HTTP Hub override are therefore **not validated for v0.2.14** and must not be treated as findings about this release.
- Likewise, `src/crates/concat-host/src/packs.rs` is not present in the `v0.2.14` tag tree. Earlier notes about a signed effect-pack index/package sync are **not validated for this release**.
- Confirmed v0.2.14 network code is covered separately by `net.rs`, `route.rs`, `models.rs`, `updates.rs`, and `sounds.rs`. Do not carry findings from the current default branch backward to the release tag without verifying the exact tag tree.
- No confirmed automatic project/media upload found in reviewed paths; caller-by-caller dataflow remains incomplete.
- VirusTotal IP/SNI observations have not been mapped conclusively to app source endpoints.

### Local MCP/agent server
- Reviewed: `concat-server/src/lib.rs`, `discovery.rs`, `client.rs`, `concat-mcp/src/protocol.rs`, `tools.rs`.
- TCP/Unix socket newline JSON-RPC; token required, random 128-bit token generated when absent.
- Token validation includes minimum length/non-repetition, constant-time comparison, throttling, message-size/auth-timeout/concurrency limits, and configurable filesystem roots.
- No TLS in local server. Non-loopback binding without encryption is a risk because token/traffic may be exposed.
- `discovery.rs` writes `automation.json` with address/token/PID/API version and Unix mode 0600; cleanup uses PID check.
- MCP tools can read/modify project/timeline, import media, apply effects/titles, save, export, preview, and cover.
- Empty `Config::roots` defaults to home directory; narrow roots and trusted agents are recommended.
- Full startup/config call-site tracing remains incomplete.

### Dependencies and CI
- `src/Cargo.lock`: 784 packages; 757 registry source entries with checksums; zero Git source dependencies; zero missing registry checksums.
- Cargo checksums establish lockfile integrity, not vulnerability-free dependencies.
- Android direct dependencies are pinned; full transitive Gradle lock/checksum verification not established.
- Android build configuration observed: AGP 8.7.3, Kotlin 2.1.0, Gradle 8.12, NDK 28.2.13676358, minSdk 26, targetSdk 35, Java 17.
- `.github/workflows/mobile.yml`: ARM64 APK release and x86_64 emulator smoke-test workflow; exact successful validation for the audited release has not been established.
- `.github/workflows/ci.yml`: formatting, locale/model checks, Clippy, test compilation, nextest workspace/corpus, doctests, and platform/media jobs.
- `.github/dependabot.yml`: weekly GitHub Actions and Cargo updates.
- No explicit `cargo audit`, `cargo deny`, or OSV scanner found in the inspected CI workflow; other workflows/scripts have not all been exhaustively ruled out.
- `scripts/ci/deps.lock` pins prebuilt dependencies with SHA-256 and URLs; FFmpeg version/provenance needs further verification.

## Patch status

A proposed patch was prepared locally to make `CONCAT_HUB` HTTPS-only and add tests for HTTPS acceptance, HTTP/FTP rejection, and fallback behavior. It has NOT been applied, compiled, or tested. Do not treat it as a completed fix.

## Open checks / next queue

1. Trace all network call sites and determine whether any project/media/user content is transmitted.
2. Correlate VirusTotal DNS/SNI/HTTP conversations and dropped artifacts with source behavior; inspect actual artifact contents if available.
3. Complete Android URI permission/persistence and media lifecycle review.
4. Complete MCP server bind-address/startup/config tracing and verify safe defaults.
5. Audit package loader path traversal/symlink handling and signature trust chain.
6. Review remaining workflows and prebuilt binary provenance; run a vulnerability scanner against the pinned dependency set.
7. Validate the HTTPS-only patch against exact source context, apply on a dedicated branch, run tests, and open a PR only after successful verification.

## Evidence limitations

This checkpoint is based on source paths and screenshots described during the audit, not a complete independent rebuild, runtime instrumentation session, or exhaustive whole-repository review. VirusTotal 0/60 is a point-in-time scan result only. Findings must be updated as additional evidence is collected.


## Follow-up review (2026-12-24)

A separate static review of upstream `main` was recorded in `docs/security-audit/01-FOLLOWUP-SOURCE-REVIEW.md`. It is intentionally distinguished from the v0.2.14 release audit because exact tagged source paths could not be retrieved through the current Contents fetch route.

Newly documented:
- `CONCAT_HUB` accepts HTTP as well as HTTPS; bearer tokens are sent on authenticated Hub requests. This is a confirmed configuration-dependent transport risk. HTTPS-only mitigation remains proposed, not applied.
- Pack ingestion has substantial signed-index, size, ID/path allow-list, digest, manifest identity, staging, and rename controls. Loader/shader sandbox and signed-index root/key-rotation audit remain open.
- MCP TCP is opt-in through `Config.json`, token-authenticated, and unencrypted. Non-loopback use needs an encrypted tunnel; actual application call sites/defaults remain to be traced.
- Discovery file is written atomically with Unix mode 0600 and PID-aware cleanup.
- CI actions are pinned to commit SHAs; prebuilt dependencies have SHA-256 pins; Dependabot covers Cargo and Actions weekly. Explicit least-privilege workflow permissions and an in-workflow dependency vulnerability scanner were not identified in the inspected CI file.

Do not treat these main-branch observations as confirmed properties of the v0.2.14 APK until the tagged source is independently retrieved and compared.

Latest audit documentation commit: `0639554772d62f49a5e90607da217f9317c450b7`.


## Critical source-scope correction (2026-12-24)

The exact `v0.2.14` tag tree was subsequently resolved. It does not contain `account.rs` or `packs.rs`; those files belong to current upstream `main`, not the audited APK's tagged source tree. Earlier account/Hub and pack-ingestion findings are therefore current-main-only until re-audited at the tag. The tag commit `ef21b1520bb72fd49f6db26191f80784f0ab491f` is reported by GitHub as unsigned (`verified: false`). Exact-tag network files include `concat-host/src/net.rs` and `route.rs`; exact-tag MCP files include `concat-server/src/lib.rs` and `discovery.rs`. See the correction and blob identifiers in `01-FOLLOWUP-SOURCE-REVIEW.md`.

This correction supersedes any implication that current-main `account.rs`/`packs.rs` behavior was verified in APK v0.2.14. Release-specific audit status for those areas is now **NOT VERIFIED** pending source-path/call-site review at the exact tag.


## Supplemental review — 2026-12-24 (WIB)

### Network proxy behavior (confirmed source behavior; policy/privacy consideration)
- Source: upstream `src/crates/concat-host/src/net.rs` and `src/crates/concat-host/src/route.rs`, tag `v0.2.14`.
- `route.rs` selects a proxy from environment variables first, then platform system settings on supported desktop platforms; loopback is explicitly excluded.
- `net.rs::get` first tries the selected proxy. If the proxied request fails with a transport error (not an HTTP status), it retries the same request directly without the proxy.
- If proxy URL parsing fails in `route.rs`, the code logs a warning and returns no proxy route, which means the request proceeds directly.
- This is not proof of malicious behavior and appears intentionally designed for stale/unusable proxy settings so downloads still work. However, it means proxy configuration is not fail-closed: a user relying on the proxy for privacy, filtering, or corporate egress policy may have traffic bypass it after a proxy failure or invalid proxy setting.
- Classification: **DESIGN / PRIVACY-POLICY RISK**, not a confirmed data leak. Suggested hardening: offer an explicit strict-proxy mode (never direct-fallback) or make fallback opt-in, with clear UI/log disclosure. Tests should cover proxy failure and invalid proxy URL under both strict and compatibility modes.

### MCP server controls — further source confirmation
- Sources: `src/crates/concat-server/src/lib.rs`, `json.rs`, `token.rs`, `discovery.rs`, `client.rs`, tag `v0.2.14`.
- Server mints 16 random bytes (128 bits) when no token is configured; caller-supplied token must be at least 20 characters and estimated entropy >=64 bits.
- Token comparison loops over expected bytes and accumulates differences; code includes tests for first/last-byte mismatch and length mismatch.
- JSON transport limits: 4 MiB normal line, 4 KiB auth line, 5-second auth timeout, 64 authenticated connections, 32 pending auth connections, 10-second write timeout, and bounded outbox.
- TCP has no TLS. The source explicitly documents that non-loopback binds require an external encryption layer. This is a material exposure risk if an operator binds to a LAN/public interface without TLS; token and project data traverse that channel without transport encryption. The code deliberately allows such binds rather than enforcing TLS.
- Default write roots are the user's home when no roots are supplied; explicit `/` allows writes anywhere. The API applies write confinement to the configured roots. This is powerful by design: only expose the server to trusted local agents and set narrow roots.
- Discovery file contains the bearer token; on Unix it is written mode 0600 and atomically renamed from a staging file. Windows relies on per-user config-folder permissions per source comments.
- The JSON client removes its read timeout after authentication; individual calls can wait as long as the invoked method. Server-side resource limits still apply, but this is worth retaining in the DoS review.

### CI and release workflow controls — positive evidence
- Sources: `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `scripts/ci/deps.lock`, `scripts/ci/fetch.sh`, tag `v0.2.14`.
- CI workflow comments and inspected action references show actions pinned to full commit SHAs, with Dependabot configured to propose updates.
- CI runs on push to main, pull requests, manual dispatch, and workflow_call; inspected triggers did not include `pull_request_target`.
- Release workflow separates build/test jobs from the publishing job; the publishing job declares `contents: write` and produces a draft release for human publication.
- Prebuilt CI dependencies are pinned by URL plus SHA-256. `fetch.sh` downloads with curl and rejects/deletes a file whose digest does not match. Maven Central has a Google mirror fallback, but the same pinned digest is checked.
- These are useful supply-chain controls. They prove byte consistency against repository-pinned digests, not that upstream binaries are benign or independently reproducible.
- The FFmpeg artifacts in `deps.lock` are from BtbN autobuild release URLs, including a dated build and a version string beyond the FFmpeg 8.1.3 tag. Hash pinning protects against silent replacement after the digest was committed; independent build provenance/signature attestation was not established in this review.

### Scope corrections
- The source tree for tag `v0.2.14` does not expose all paths exactly as some prior notes described; for example, the current tag's concat-server source is under `src/crates/concat-server/src/`. Use the exact paths recorded in this checkpoint when resuming.
- Some paths mentioned in earlier notes (such as `account.rs` and `packs.rs`) could not be fetched at the tag ref through the contents endpoint in this pass. Their prior findings remain provisional until their exact tag tree/blob is verified. Do not infer that a 404 means a file is absent or vulnerable.
- No source patch was applied in this pass. No compilation or tests were run; review was static against the upstream tag.


### Release-tree provenance note
- The recursive Git tree for upstream tag `v0.2.14` was queried directly. It contains the listed concat-host source modules but no `account.rs` or `packs.rs`. This is stronger evidence than a contents-endpoint 404 and supersedes any prior implication that those two modules were audited as part of v0.2.14.


### Workflow permissions review
- Recursive tree search for `audit`, `osv`, `codeql`, `trivy`, `grype`, `cargo-deny`, SBOM, and provenance/attestation files found only `.github/dependabot.yml` and `SECURITY.md` among matching paths. This is a filename-level search, not proof that no equivalent scanner exists in scripts or external services.
- `.github/workflows/ci.yml` has push, pull_request, workflow_dispatch, and workflow_call triggers and does not declare an explicit top-level `permissions:` block in the reviewed opening section. Repository/org Actions defaults determine the actual token scope; this pass did not inspect those settings. Recommended hardening is an explicit least-privilege `permissions: contents: read` (and only add other scopes to the specific jobs that need them).
- `.github/workflows/release.yml` gates release creation on tag syntax/version match, CI on the exact tag, build jobs, and mobile jobs. Its publishing job explicitly scopes `contents: write`, creates a draft release, and requires human publication. Actions are pinned to full commit SHAs in the inspected workflow.
- The release workflow comments state that bundles are launched/smoke-tested before upload; actual successful run logs for the exact v0.2.14 release were not checked in this pass. Treat that as workflow design, not proof of that run's success.

## Additional review — 2026-12-24 (WIB)

### Signed effect-library index and package validation
- Files reviewed:
  - src/crates/concat-host/src/packs/index.rs (blob 30312d687ffb1a9ad765ae99c509c54ba9e7dad3)
  - src/crates/concat-host/src/packs.rs (blob 7b2c41c562e41e73919edb6bb73e4a1fd5e8b9ef)
- Confirmed controls:
  - Compiled-in Ed25519 root public key validates the working-key document; the working key validates the pack index. Context strings separate key and index signatures.
  - Pack document is accepted only when its SHA-256 and byte length match the signed index.
  - Per-file SHA-256 is checked; package count, file count, file size, package size, and total pack size are bounded.
  - Package IDs and file names are constrained; traversal-like IDs/paths, separators, .., unsupported extensions, and Windows device names are rejected.
  - Manifest parses and its effect ID must match the package ID.
  - Staged write then rename avoids exposing a partially written package.
  - Tests cover invalid signatures, modified payload, unsupported package needs, path traversal, hash mismatch, and rollback/withdrawal cases.
- Remaining limitations / review notes:
  - This validates package integrity and format, not whether shader logic is safe or benign. Shader trial is not a substitute for a sandbox review.
  - issued in the signed index is parsed but not checked in the inspected verifier/consumer path; expiry and serial are used. Assess whether this is a protocol-design requirement before treating it as a defect.
  - Serial rollback checks reject lower serials, but equal serials are accepted. This is not currently classified as exploitable because both envelopes still require valid publisher signatures; assess publisher-side serial uniqueness policy.
  - Pack URLs are taken from the signed index and constrained to HTTPS except when the configured Hub is HTTP. HTTPS-only Hub enforcement is useful defense in depth.
- Assessment: no confirmed path traversal or unsigned-pack acceptance found in these reviewed files.

### Local JSON-RPC server and MCP transport
- Files reviewed:
  - src/crates/concat-server/src/lib.rs (blob 859757949341a38e76a515a9095bdec4626a9f77)
  - src/crates/concat-server/src/discovery.rs (blob aba0c6abf1d9a954f7befd2d6e1dfdfd931d30d4)
  - src/crates/concat-server/src/json.rs
  - src/crates/concat-server/src/token.rs
  - src/crates/concat-server/src/throttle.rs
  - src/crates/concat-mcp/src/protocol.rs
- Confirmed controls in source:
  - Server mints a 128-bit random token if none is configured; chosen tokens are checked for minimum strength.
  - Every TCP connection must authenticate before API calls, including loopback.
  - Auth comparison is constant-time; invalid attempts are throttled.
  - Connection/pending counts, auth time, line sizes, output queues, and write timeouts are bounded.
  - API writes are confined to configured roots; empty roots resolve to the user's home directory.
  - Non-loopback binds are explicitly considered exposed; source documentation warns there is no transport encryption.
  - Discovery file includes the token, uses mode 0600 on Unix, and is removed on server stop.
  - MCP request processing is sequential; input line limit is 16 MiB; early cancellation records are capped.
- Security configuration risk (confirmed, conditional): the server allows binding to non-loopback addresses and uses plaintext TCP. If deliberately bound beyond loopback without a TLS-protecting proxy/tunnel, credentials and project/API traffic are not encrypted in transit. This is a deployment/configuration risk, not evidence of a remote vulnerability in the default loopback configuration.
- Additional question: inspect all launch/configuration call sites and defaults to determine whether any normal UI/CLI flow exposes the server by default. Not established yet.
- Discovery file permissions are explicitly enforced on Unix. Windows relies on config-folder per-user permissions; verify directory ACL assumptions separately.

### CI / supply-chain observations
- .github/workflows/ci.yml pins third-party Actions to full commit SHAs and runs formatting, locale/model consistency checks, Clippy, workspace tests, corpus tests, and doctests.
- .github/workflows/mobile.yml pins Actions to commit SHAs, builds ARM64 and x86_64, and smoke-tests the x86_64 build on API 30 and 35 emulators. The workflow comments explicitly state the shipping ARM64 APK is not directly smoke-tested on those x86_64 emulators.
- scripts/ci/deps.lock pins downloaded prebuilt archives with SHA-256. This verifies downloaded bytes against the repository lockfile, not the upstream publisher's signature or independent provenance.
- .github/dependabot.yml covers GitHub Actions and Cargo; prebuilt dependencies in scripts/ci/deps.lock and Rust toolchain need manual updates.
- No explicit vulnerability scanner was observed in the reviewed ci.yml; this is limited to that workflow, not a claim about every workflow or external GitHub security feature.

## Updated next queue
1. Inspect actual launch/config call sites for TCP server bind defaults and MCP mode.
2. Review the complete shader/effect execution path for sandboxing and resource limits.
3. Inspect network client redirect/proxy behavior and account credential-store implementation.
4. Verify GitHub Actions workflow permissions (top-level and job-level), release trigger/tag protections, and secret exposure boundaries.
5. Determine whether release v0.2.14 CI run and ARM64 signing correspond to the APK fingerprint supplied by the user.
6. Validate and test HTTPS-only Hub patch; do not apply until exact source/test context is checked.


## Additional review — network, credentials, shader loading, release workflow

### Network client and redirects
- File reviewed: src/crates/concat-host/src/net.rs (blob 6fbbfe4ae6e8cc65167fedc60e60ef20617e959d).
- Confirmed: TLS 1.2/1.3; Trust::System combines shipped Mozilla roots and system roots; Trust::Shipped uses shipped roots only. Update/sound manifests use the stricter shipped-root mode according to the module contract.
- Requests can use an environment/system proxy. If a proxy connection fails for a non-HTTP-status reason, the client retries directly. This is documented behavior; it can bypass an organization's intended proxy-only egress/privacy policy. Treat as a deployment/privacy consideration, not an exploit.
- The wrapper does not set an explicit redirect policy in the reviewed AgentBuilder. Redirect and HTTPS-downgrade behavior therefore remains an open verification item against the exact ureq versions in Cargo.lock. No redirect vulnerability is asserted.
- TLS trust mode does not replace payload hash/signature validation.

### Account credential storage
- File reviewed: src/crates/concat-host/src/account.rs (blob f474b3a1b4fb2260bf72fdabfc55aa6423c621de).
- macOS uses Keychain generic password storage; Windows uses Windows Credential Manager generic credentials.
- Linux and Android use a config-file token store; Unix permissions are set to 0600 on write. Android's app-private directory limits other apps, but this is not Android Keystore-backed encryption.
- A local file token store is a residual risk if the device is rooted/compromised, app-private data is extracted, or the user profile is exposed. No evidence of token transmission to any host other than the configured Hub was established in this code review.

### Shader/effect execution
- File reviewed: src/crates/concat-effects/src/shader.rs and src/crates/concat-effects/src/catalogue.rs.
- Effects use WGSL compiled/validated through Naga and a host-defined binding contract. The host supplies fixed texture/uniform bindings; package code cannot declare arbitrary host bindings through the package interface described in the shader source.
- Package shader code is still executed by the GPU driver. The reviewed source describes compile/validation and a shader trial, but a full audit of GPU execution limits, loop/resource constraints, device-loss handling, and shader compiler configuration is not complete.
- Treat third-party effects as executable shader input; only install packs from a trusted publisher. No confirmed arbitrary native-code execution in the reviewed effect format.

### Release workflow and permissions
- Files reviewed: .github/workflows/release.yml, .github/workflows/build-app.yml, .github/workflows/mobile.yml, .github/workflows/ci.yml.
- Release workflow validates tag syntax and matches the tag's version to src/Cargo.toml before building. It runs CI against the tag and waits for desktop and phone build jobs before publishing a draft release.
- Android signing secrets are passed only to the reusable phone workflow from release.yml with sign=true; mobile.yml places signing in a separate step after the build. The workflow comments say PR builds do not receive the release key.
- Release publishing job explicitly requests contents: write. CI/mobile/build jobs do not show explicit least-privilege permissions at workflow/job top level in the reviewed files. Effective GITHUB_TOKEN permissions may therefore depend on repository/organization defaults. Recommend explicitly setting minimal permissions (typically contents: read, plus only the artifact permissions needed) on build/test jobs and keeping contents: write isolated to publish.
- All reviewed third-party Actions use full commit SHA pins. This reduces tag-retargeting risk but does not eliminate risk in the pinned action code itself.
- The Android shipping artifact is ARM64; the workflow's Android emulator smoke test uses the x86_64 build. The workflow comments explicitly explain that the shipping ARM64 APK is not directly run in that emulator test. This is a coverage limitation, not a failed test.

## Current assessment after this session
- No confirmed critical/high-severity vulnerability was established in the newly reviewed pack validation, local API authentication, network TLS, credential storage, shader-loading, or workflow code.
- Confirmed conditional configuration risk remains: plaintext TCP if the local API server is deliberately bound off-loopback without a TLS tunnel/proxy.
- Confirmed defense-in-depth candidate remains: reject HTTP in CONCAT_HUB and HTTPS pack fetches.
- Security posture is not certified: runtime testing, complete dataflow tracing, full GPU/shader sandbox review, and exact release provenance/CI-run correlation remain outstanding.

## Next queue (reordered)
1. Trace all actual launch/configuration call sites to establish the default MCP/server bind address and whether remote exposure can occur through normal settings.
2. Verify ureq redirect policy for HTTPS-to-HTTP downgrade and Authorization handling using the exact locked version(s).
3. Inspect shader compiler validation/resource limits and the complete GPU execution path.
4. Trace every network call site and map VirusTotal HTTP conversations/SNI to code.
5. Inspect Android import URI persistence, FileProvider and exported component behavior end to end.
6. Check repository branch/tag protection and Actions settings; confirm effective default GITHUB_TOKEN permissions.
7. Validate and test the HTTPS-only Hub patch before opening a PR.


## Additional review — MCP defaults and credential/network details

### MCP launch mode and default exposure
- Files reviewed:
  - src/crates/concat/src/main.rs (blob 0d9f3e2c4f57e6f4b5a)
  - src/crates/concat/src/launch.rs
  - src/crates/concat-mcp/src/lib.rs
  - src/crates/concat-mcp/src/backend.rs
- Confirmed: `concat --mcp` serves the MCP protocol over the process's standard input/output. It does not itself open a TCP listener.
- Default mode is `auto`: it first attempts to connect to the window's API server using the local discovery listing, then falls back to a headless API in the same process.
- `window` mode uses the discovered/configured address; `headless` uses an in-process API and limits writes to `CONCAT_MCP_ROOTS` or the user's home directory.
- This narrows the earlier MCP network exposure concern: the stdio MCP adapter itself is not a remote network listener by default. The separate window Automation JSON-RPC server can listen on TCP when explicitly configured; exact UI defaults and all server startup call sites still need tracing.
- The MCP stdio protocol is therefore only reachable by the process/client to which the user configures it, subject to the OS process and filesystem permissions. Do not describe it as an internet-facing service.

### Credential handling refinement
- Confirmed in account.rs: Windows uses Windows Credential Manager generic credentials; macOS uses Keychain; Linux/Android use a config file with Unix mode 0600.
- This confirms the earlier platform-specific storage note. Android is app-private file storage, not Android Keystore encryption.
- `Hub::new` reads `CONCAT_HUB` and accepts either `http://` or `https://`; absent/invalid values fall back to the official HTTPS Hub.
- Authenticated Hub requests attach a Bearer token. Since HTTP is accepted as a configured base, a user/build environment that points `CONCAT_HUB` to an untrusted HTTP endpoint can expose the token and account metadata. This is a confirmed conditional risk in the configuration interface, not a claim that the default Hub is HTTP.
- `Hub::at(base)` is also a public constructor that takes a raw base string without enforcing HTTPS; review its call sites before considering hardening scope.

### Network redirect policy
- The network wrapper uses ureq 2.x (`src/crates/concat-host/Cargo.toml`) and creates a default AgentBuilder without explicitly setting redirect behavior.
- The exact redirect handling for the locked ureq 2.12.1 version, including cross-origin Authorization handling and HTTPS-to-HTTP downgrade, has not been proven from source in this pass. Keep this as an open verification item; do not claim a redirect leak or downgrade vulnerability without a targeted test/source confirmation.

### CI workflow permission refinement
- The reviewed CI and mobile workflows do not declare an explicit least-privilege `permissions:` block at the workflow or job level. GitHub's effective token permissions therefore depend on repository/organization Actions settings and event type; this is a hardening recommendation, not a confirmed excessive-permission exploit.
- Release publishing explicitly scopes `contents: write` to the publish job. Release builds inherit secrets only where reusable workflows are called; Android signing is in a separate post-build step, not in the build environment.
- The release workflow validates tag syntax and checks that the version matches src/Cargo.toml; manual dispatch also checks out the named tag. Release is created as draft, requiring human publication.
- Third-party Actions inspected in the workflows are pinned to full commit SHAs.

## Updated findings register
- CFG-NET-001 — Conditional: CONCAT_HUB permits HTTP; Bearer token may be sent to an untrusted plaintext endpoint. Recommended fix: require HTTPS for environment override and validate Hub::at callers.
- NET-REDIR-001 — Open: ureq 2.12.1 redirect and Authorization behavior not yet verified.
- MCP-EXPOSE-001 — Narrowed: MCP stdio adapter does not create a TCP listener; separate window Automation server's TCP bind defaults/call sites still open.
- CI-PERM-001 — Hardening: CI/mobile token permissions are implicit; set explicit least privilege. No exploit confirmed.

## Next queue
1. Trace window Automation server startup/configuration to confirm default bind address and whether non-loopback is reachable through normal UI settings.
2. Confirm ureq 2.12.1 redirect semantics for HTTPS downgrade and cross-origin Authorization; ideally add focused local HTTP test.
3. Inspect every call site of Hub::at and decide whether HTTPS-only should be enforced there too.
4. Continue full network call-site inventory and correlate with VirusTotal traffic.
5. Review shader validation/resource limits and Android URI lifecycle.
6. Implement HTTPS-only change only after writing tests and checking all compatibility expectations; run relevant cargo tests before commit.


## Additional review — 2026-12-24 13:35 WIB

### Automation JSON-RPC listener defaults
- File reviewed: `src/crates/concat-server/src/lib.rs` (blob `859757949341a38e76a515a9095bdec4626a9f77`).
- `Config` derives `Default`; both `json` TCP address and Unix `socket` are `Option` fields and default to `None`. The server only calls `TcpListener::bind` when a caller explicitly supplies `config.json`.
- Therefore, constructing the server with default configuration does not open a TCP listener. This materially narrows the earlier conditional network exposure concern.
- If a caller explicitly supplies a non-loopback address, the server allows it and provides `is_exposed(address)` for a front end to warn. Source documentation states there is no encryption; such a deployment must be protected by a TLS tunnel/proxy and trusted network controls.
- The server's built-in token authentication still applies. A token does not encrypt traffic.
- Remaining: trace all UI/desktop call sites that populate `Config.json` and check whether user-facing confirmation is required before binding off-loopback.

### Shader package resource bounds
- File reviewed: `src/crates/concat-effects/src/manifest.rs` (blob `337c6ea53aed461435784f2b85aa3d4daa4b9670`) and `src/crates/concat-effects/src/shader.rs`.
- Confirmed manifest limits include at most 8 intermediate passes, pass picture shrink capped at 64x per dimension, and at most 8 curve points.
- These are useful bounds on package-declared intermediate images and parameters, but do not establish a complete GPU execution budget. Shader instruction count, dynamic loop cost, driver behavior, memory pressure, and device-loss recovery still need runtime/compiler-path review.
- No confirmed native-code execution or shader escape was found in this pass. Treat effect WGSL as code executed by the GPU stack and install only packs from trusted publishers.

### Network routing and proxy fallback
- File reviewed: `src/crates/concat-host/src/net.rs` (blob `6fbbfe4ae6e8cc65167fedc60e60ef20617e959d`).
- Confirmed: if a configured proxy fails for a non-HTTP-status error, Concat retries the request directly. A received HTTP status is not retried directly.
- Privacy/security implication: proxy-only egress policies are not enforced by this fallback. A user or organization requiring all traffic to pass through a proxy should disable direct fallback or enforce egress restrictions at the OS/network layer.
- This behavior is documented in source and is not a vulnerability by itself. It can matter for enterprise policy, privacy expectations, and inspection controls.

### Hub constructor scope
- `Hub::new()` accepts `CONCAT_HUB` values beginning with HTTP or HTTPS; default is the official HTTPS Hub.
- `Hub::at(base)` stores the supplied base string without scheme validation. In the reviewed file, test helpers use this constructor for a local HTTP test server. No production call-site inventory was completed, so do not classify this public constructor alone as an exploitable vulnerability.
- Hardened production design should validate allowed schemes at the point a Hub is constructed for real use, while preserving explicit local HTTP only in test-only helpers if required.

## Updated finding register
- CFG-NET-001 — Confirmed conditional risk: production Hub configuration can use HTTP; authenticated requests attach Bearer tokens. Default Hub remains HTTPS.
- MCP-EXPOSE-001 — Refined: default `concat_server::Config` opens no TCP listener; a listener exists only when a caller supplies `json: Some(address)`. Explicit non-loopback binding is plaintext and must be protected.
- NET-PROXY-001 — Confirmed behavior / policy consideration: proxy failure can cause direct retry, potentially bypassing proxy-only egress policy.
- SHADER-RESOURCE-001 — Open review item: manifest limits passes (8), shrink (64x), and curve points (8), but full GPU resource/instruction budget is not yet proven.
- NET-REDIR-001 — Open: redirect behavior and Authorization handling in locked ureq 2.12.1 remain unverified.

## Next queue
1. Trace all production `concat_server::Config` construction sites and UI controls for non-loopback bind.
2. Inventory production `Hub::at` call sites and implement HTTPS validation only after tests cover intended local/test use.
3. Confirm ureq 2.12.1 redirect behavior from locked crate source or targeted test.
4. Review shader validation for loop/recursion/instruction restrictions and GPU device-loss handling.
5. Inspect Android URI persistence and FileProvider exposure end to end.
6. Map VirusTotal DNS/SNI/HTTP evidence to concrete source request paths.
7. Add least-privilege `permissions:` to CI/mobile workflows in a separate patch after confirming required artifact/cache permissions.


## Additional review — 2026-12-24 (WIB), Android sharing and transport

### Android manifest and FileProvider scope re-check
- Files reviewed:
  - android-native/app/src/main/AndroidManifest.xml
  - android-native/app/src/main/res/xml/file_paths.xml
- Confirmed:
  - FileProvider is `exported=false` and `grantUriPermissions=true`, which is the expected sharing pattern.
  - Shared paths are narrowly scoped to cache `exports/` and app files `app.concat.editor/logs/`; no broad root or external-storage path is declared.
  - ExportService is not exported.
  - MainActivity is exported only as the launcher entry point in the reviewed manifest.
  - No camera, contacts, location, SMS, or broad media-storage permission was found in this manifest. RECORD_AUDIO and INTERNET are present; legacy WRITE_EXTERNAL_STORAGE is capped at API 28.
  - Manifest does not explicitly set `usesCleartextTraffic=true`; for target API 35 Android's default cleartext policy is disabled unless overridden by a network security configuration. No app network security config was identified in the reviewed manifest path.
- Limitations:
  - This is a manifest/provider-path review, not a runtime test of URI grants, exported component behavior, or all merged manifests generated by Gradle.
  - Need inspect whether any additional manifest overlays/flavors or libraries contribute exported components/permissions in the final merged APK.

### Network wrapper / redirect status
- Re-reviewed `src/crates/concat-host/src/net.rs`: requests are built with `ureq::AgentBuilder` and timeouts/TLS config, but this wrapper does not explicitly configure redirects.
- Redirect behavior remains unverified against the exact locked ureq 2.12.1 implementation. Do not assert Authorization leakage or HTTPS downgrade until tested.
- The wrapper's proxy retry behavior is confirmed: after a non-status transport failure through a configured proxy, it retries directly. This can violate proxy-only egress policy; it is documented behavior and not itself an exploit.
- Trust modes are explicit: shipped roots only for manifests that vouch for downloads; shipped plus system roots for payloads whose digests are independently pinned/verified. This is a deliberate defense against a local TLS-intercepting root changing both a manifest and its payload.

### CI permission and release workflow re-check
- Files reviewed: .github/workflows/ci.yml, .github/workflows/mobile.yml, .github/workflows/release.yml.
- CI and mobile workflows have no explicit top-level/job-level `permissions:` block in the inspected source. Their effective token rights depend on GitHub repository/organization settings and event type. Hardening recommendation: explicitly set `permissions: {}` or the minimal required scopes per job, then grant narrowly scoped artifact permissions only where required.
- Release publish job explicitly grants `contents: write`; that is appropriately isolated to the publish job in the reviewed workflow.
- Release uses reusable workflows and `secrets: inherit` for desktop and phone builds. Android signing secrets are only used when `sign: true` and are passed to the phone workflow; the workflow comments and step layout place signing after the build, reducing exposure to build scripts. Still verify effective secret contexts and protect tag creation/publishing with repository rules and environment approvals.
- Action references in the reviewed workflows are pinned to full commit SHAs.
- No evidence from static YAML review alone proves branch protection, tag protection, environment protection, or effective token permissions; those are repository settings/runtime properties and remain unverified.

## Refined findings register
- ANDROID-FILEPROVIDER-001 — Positive control: FileProvider is non-exported and grants read access only to exports cache and app log files. Runtime URI grant tests remain pending.
- ANDROID-CLEARTEXT-001 — Positive configuration observation: manifest does not opt into cleartext traffic; merged manifest/runtime policy still needs verification.
- CI-PERM-001 — Hardening recommendation: CI/mobile jobs omit explicit least-privilege token permissions; effective rights depend on GitHub settings.
- REL-SECRETS-001 — Partial positive control: Android signing occurs in a separate post-build step and release-only input; verify repository/environment protections and actual secret scope.
- NET-REDIR-001 — Open: ureq 2.12.1 redirect and Authorization behavior still not confirmed.

## Next queue
1. Obtain merged Android manifest from the actual v0.2.14 APK/build output and inspect all exported components, permissions, cleartext policy and provider paths.
2. Review Android URI grant creation/revocation and intent flags in the actual share implementation.
3. Verify ureq 2.12.1 redirect behavior from crate source or a focused local test, including HTTPS-to-HTTP and cross-origin Authorization.
4. Trace all `Hub::at` production call sites and decide HTTPS enforcement compatibility.
5. Inspect shader entry-point validation, Naga validation flags, GPU limits and device-loss recovery in the renderer.
6. Add explicit minimal GitHub Actions permissions in a separate proposed patch only after enumerating required scopes for checkout, cache, artifacts and reusable workflows.
7. Verify repository rules for main, tags, release environments and workflow permissions via GitHub settings/API.


## Additional review — 2026-12-24 (WIB), Android and server hardening

### Android manifest and FileProvider re-check
- Re-read exact files:
  - android-native/app/src/main/AndroidManifest.xml
  - android-native/app/src/main/res/xml/file_paths.xml
- Confirmed manifest declares INTERNET, RECORD_AUDIO, foreground service permissions for mediaProcessing/dataSync, POST_NOTIFICATIONS, and WRITE_EXTERNAL_STORAGE capped at API 28.
- MainActivity is exported as the launcher activity. ExportService and FileProvider are explicitly not exported.
- FileProvider grants URI permissions only for configured paths:
  - cache: exports/
  - app files: app.concat.editor/logs/
- This is a narrow allowlist; it does not expose the entire cache or files directory through FileProvider.
- No SMS, contacts, location, or camera permission is declared in this manifest.
- Remaining: inspect runtime permission request timing for RECORD_AUDIO, verify all generated FileProvider URIs are read-only and temporary grants only, and review Android 13+ media picker URI persistable permission handling. This pass does not establish that every URI grant is released promptly.

### Automation server security note
- Re-read Config and server module documentation. The server requires a token on every connection, including loopback, because other local processes can reach loopback.
- Token is generated from OS randomness when not supplied; constant-time comparison and per-address throttling are documented in the implementation.
- Default Config has no TCP address, so no listener is created unless explicitly configured.
- The API write roots default to the user's home directory if none are configured; a caller with a valid token can therefore perform the API's supported write operations under that root. This is intended capability, but it reinforces why the token/discovery file must remain private and why connecting only trusted agents matters.

### Release workflow clarification
- Re-read release.yml and mobile.yml. Release trigger is version tags beginning v* or manual dispatch with a tag; the tag is checked against src/Cargo.toml.
- CI is run against the selected tag before builds. Release waits for desktop and phone build workflows, then publishes a draft with contents:write isolated to the publish job.
- Android signing secrets are passed to the reusable mobile workflow only on release; signing occurs in a separate step after the build, and PR runs do not receive the release key.
- Mobile workflow itself explains that the shipping ARM64 APK is not directly executed in the x86_64 emulator smoke test; x86_64 is built and run instead. This is an explicit test coverage limitation, not a hidden failed test.
- CI/mobile still do not declare explicit least-privilege permissions in the reviewed workflow headers/jobs; effective token access depends on GitHub repository/organization settings.

## New/updated findings
- ANDROID-FP-001 — Positive control: FileProvider is non-exported and allowlisted to exports cache and app log directory only.
- ANDROID-PERM-001 — Positive control: no SMS, contacts, location, or camera permissions declared; microphone permission is declared for voiceover.
- MCP-ROOTS-001 — Design note: valid local API token grants API operations within configured roots; default root is user home. Keep discovery file/token private and connect only trusted local agents.
- CI-ANDROID-001 — Coverage limitation: release ARM64 APK is not the artifact directly run in emulator smoke; x86_64 build from same source is tested on API 30/35.

## Next queue
1. Trace Android runtime permission prompts and URI persistable-grant/release lifecycle.
2. Trace FileProvider URI creation and confirm read-only flags, narrow URI grants, and cleanup.
3. Complete Automation server startup/config caller inventory, especially non-loopback bind UI and discovery path permissions on Windows.
4. Confirm ureq 2.12.1 redirect semantics and cross-origin Authorization behavior from locked crate source or isolated test.
5. Continue shader GPU resource-limit and device-loss review.
6. Map VirusTotal network destinations to source call sites; avoid inferring app behavior from shared Google/Cloudflare IP ownership alone.
7. Prepare focused patches only after compatibility tests are written; no source changes in this checkpoint.


## Additional review — 2026-12-24 (WIB), WGSL loop-termination validation

### Confirmed validation gap: syntactic break is not a termination proof
- Source: `src/crates/concat-effects/src/shader.rs`, current fork/main blob `5fd17f045277b8ce303a4a09ac9f7c9cbe782b33`, especially `budget()`, `bounded()`, `breaks()`, and test `a_hostile_shader_is_refused_at_load`.
- Positive controls confirmed:
  - WGSL is parsed and validated with Naga `ValidationFlags::all()` and `Capabilities::empty()`.
  - Bindings are checked against host-provided groups/slots and expected resource types.
  - `budget()` traverses module functions and entry points and rejects a loop if it cannot find a syntactic `break` in the loop body (or a `break_if` in its continuing block).
  - Existing tests reject a loop with no break and an unbounded nested loop, and accept a simple counter loop that breaks after a small constant.
- Gap:
  - `breaks()` returns true if **any** branch at any nested if/switch/block contains a `Break`. It does not prove that all control-flow paths reach that break, nor does it calculate a maximum iteration count.
  - Therefore a loop such as `loop { if (uv.x < 0.0) { break; } }` appears to pass the syntactic test even though the break condition is runtime-dependent and can remain false indefinitely for some invocations. Similarly, a counter-based loop whose counter never changes toward its break condition may pass.
  - The current tests prove rejection of a loop with no break statement, not rejection of a loop that has a break statement but may never execute it.
- Security impact: a malicious or malformed community effect may be able to submit a non-terminating or excessively long GPU loop. Depending on backend/driver and watchdog behavior, this could stall rendering, trigger GPU timeout/device reset, or affect other GPU workloads. Static review alone does not prove a system-wide hang on every device.
- Classification: **CONFIRMED STATIC-VALIDATION GAP / CONDITIONAL GPU AVAILABILITY RISK**. Severity should be confirmed with a regression test and runtime test across supported GPU backends; do not label it a confirmed exploitable device hang yet.
- Recommended remediation:
  1. Prefer a conservative statically bounded loop policy (e.g. require statically provable constant upper bounds and cap total nested iterations), or reject WGSL `loop` constructs unless the bound can be proven.
  2. Do not treat the presence of a syntactic `break` as proof of termination.
  3. Add adversarial compile tests for a break hidden behind a runtime condition, a non-progressing counter, nested loops with large bounds, and loops whose break condition depends on shader inputs.
  4. Add GPU runtime tests with a watchdog/timeout and verify device-loss recovery; do not rely solely on Naga validation.
- No source patch was applied. No tests or GPU runtime experiments were run in this pass.

### Other shader controls confirmed in this pass
- `stitch()` parses the stitched host/package WGSL and runs Naga validation with all validation flags and no optional capabilities before calling `budget()`.
- Host resource binding allow-list and type checks are implemented.
- The code's own comments acknowledge that community shaders execute on the user's GPU and that an endless loop can hang the device; this makes the termination proof a security-relevant control, not merely a performance optimization.
- The manifest's pass/shrink/curve limits remain separate constraints and do not solve the loop-termination gap.

## Findings register update
- **SHADER-LOOP-001 — Confirmed static-validation gap; conditional GPU availability risk.** The shader validator only checks for the presence of a syntactic break, not that every path terminates or that iteration count is bounded. Runtime impact remains device/backend-dependent and untested.
- **SHADER-RESOURCE-001 — Still open.** Full texture/memory/dispatch budgets and GPU device-loss recovery have not been verified.
- **NET-REDIR-001 — Still open.** Locked ureq is 2.12.1 in `src/Cargo.lock`; wrapper's `AgentBuilder` does not explicitly configure redirect policy. Exact downgrade/cross-origin credential behavior remains unverified.

## Next queue (re-prioritized)
1. Reproduce SHADER-LOOP-001 with a compile regression test that uses a conditional break which can remain false; determine whether Naga/renderer backends reject it independently.
2. Design and test a static iteration budget or conservative loop policy; do not patch until compatibility impact is understood.
3. Run targeted GPU timeout/device-loss tests on Vulkan, OpenGL ES, and CPU/software paths where supported.
4. Continue Android URI grant call-site review; current attempt to infer Kotlin file paths from package naming returned 404 for several guessed paths, so locate exact paths before drawing conclusions.
5. Trace Automation server startup call sites and non-loopback UI confirmation.
6. Verify ureq 2.12.1 redirect semantics from the exact crate source or a focused isolated test.
7. Keep release-tag v0.2.14 and current-main/fork findings explicitly separated; this shader finding is against the current fork/main blob above unless the exact release tag blob is independently compared.



## Additional review — 2026-12-24 (WIB), Android permission lifecycle and Automation bind defaults

### Android microphone permission — positive control
- Files reviewed:
  - `android-native/app/src/main/AndroidManifest.xml`
  - `android-native/app/src/main/java/app/concat/editor/ui/editor/Voiceover.kt`
- `RECORD_AUDIO` is declared with a manifest comment explaining it is for voiceover and requested at runtime.
- The voiceover UI checks `ContextCompat.checkSelfPermission` when the user begins recording. If already granted, recording starts; otherwise it launches `ActivityResultContracts.RequestPermission()`. The callback starts recording only when `granted == true`.
- This is a positive least-privilege pattern: microphone permission is not requested on app launch in the reviewed flow; it is requested at the point the user invokes voice recording.
- Limitation: static source review only; runtime denial, permanent denial, settings-revocation and Android-version behavior were not exercised on a device.

### Android media URI lifecycle — refined positive observation; no defect confirmed
- Files reviewed:
  - `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorScreen.kt`
  - `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt`
- Images/video use Android Photo Picker contracts (`PickVisualMedia`, `PickMultipleVisualMedia`); audio uses `OpenDocument` / `OpenMultipleDocuments`.
- The callbacks pass selected URIs into import/replace/cover operations. The view-model copies each selected URI through `ContentResolver.openInputStream()` into the app's `app.mediaDir` before passing a local file path to the engine.
- No `takePersistableUriPermission` or `releasePersistableUriPermission` call was found in the inspected Android app source files. Because the observed flow copies selected content into app-private storage rather than retaining the provider URI as project state, persistent URI permission does not appear necessary for the reviewed import flow.
- Important limitation: the copy occurs asynchronously on an IO dispatcher after the picker callback; a device/runtime test should confirm grants remain usable through that copy, especially when the activity is backgrounded or process pressure occurs. This is a test item, not a confirmed vulnerability.
- No content upload was observed in these Android picker/copy functions; this does not establish whole-app network non-transmission.

### FileProvider sharing — creation path confirmed
- `ExportManager.shareIntent()` uses the MediaStore URI when publication succeeded; otherwise it obtains a URI from `FileProvider.getUriForFile()` for the app-private cached export.
- The outgoing `ACTION_SEND` intent sets MIME type `video/mp4`, includes `EXTRA_STREAM`, and adds `FLAG_GRANT_READ_URI_PERMISSION`; the share sheet is wrapped with `Intent.createChooser()`.
- The FileProvider is non-exported and allowlisted to cache `exports/` plus app-private log files. The reviewed export path therefore uses a read-only temporary URI grant rather than exposing a filesystem path.
- Cleanup/lifetime of cached export files is not explicit in the inspected `ExportManager`; cache eviction is Android-managed. This is a storage-retention consideration, not evidence of external access.

### Automation TCP server — application call-site and default bind traced
- Files reviewed:
  - `src/crates/concat/src/panes/settings.rs`
  - `src/crates/concat/src/panes/server_edit.rs`
  - `src/crates/concat-server/src/lib.rs`
  - `src/crates/concat-mcp/src/backend.rs`
- The desktop Settings > Scripts and apps page owns the server enable switch and address/port/token draft. Changes are validated and only applied on Apply; changing the listen address while running may require a restart, and the UI asks about stopping active jobs before that restart.
- Empty host resolves to loopback; the default listen address is `127.0.0.1:7420`. This is a positive default: it does not expose the server to the LAN.
- The UI allows a user to enter another valid socket address, including `0.0.0.0` or a LAN address. The page receives a `server_local` flag derived from `is_loopback`, and the server library exposes `is_exposed`; source comments say off-loopback binds need an external encryption layer because TCP JSON-RPC has no TLS.
- All connections still require a bearer token, but the token does not encrypt the connection. Off-loopback plaintext remains a conditional exposure risk if deliberately configured without a trusted encrypted tunnel or network isolation.
- MCP `auto` first tries the window's discovery listing and falls back to an in-process headless API; `headless` confines writes to `CONCAT_MCP_ROOTS` or home. The headless backend does not itself open a TCP listener.
- Windows discovery-file ACL behavior remains unverified beyond source comments that rely on the per-user config folder's permissions.

## Findings register update
- `ANDROID-MIC-001` — Positive control: runtime microphone permission is requested only when the user starts voiceover; recording starts only after grant.
- `ANDROID-URI-001` — Refined positive observation / runtime test pending: selected media is copied to app-private storage rather than relying on long-lived provider URIs; no persistable-grant calls found in reviewed app source. Confirm async copy behavior on-device.
- `ANDROID-SHARE-001` — Positive control: fallback export share uses FileProvider URI with read-only grant; provider is non-exported and path-allowlisted.
- `MCP-BIND-001` — Positive default with conditional exposure: default address is loopback `127.0.0.1:7420`; UI allows off-loopback binding, which is plaintext and must be protected externally.

## Next queue (updated)
1. Runtime-test Android picker URI copy after selection for image/video/audio, including activity backgrounding and process pressure; test microphone grant/deny/revoke.
2. Check Android final merged manifest and actual APK component/permission inventory; no device-side package inspection was performed in this pass.
3. Review cached export cleanup and logs retention; determine whether explicit age/size cleanup is warranted.
4. Inspect Windows discovery-file ACL behavior and UI text/state for off-loopback server binds; consider requiring explicit confirmation before enabling plaintext LAN exposure.
5. Verify ureq 2.12.1 redirects using exact crate source or an isolated test; do not infer Authorization behavior from wrapper alone.
6. Continue mapping network request call sites to VT DNS/SNI observations and identify any transmission of user-generated content.
7. Reproduce the shader conditional-break termination gap with tests; no code patch or test run was performed in this pass.

- No application source was changed in this review. No build, unit test, Android runtime test, or GPU runtime test was run.


## Additional review — 2026-12-24 (WIB), Android export retention and server startup

### Android export/share lifecycle — confirmed behavior; retention consideration
- Source: `android-native/app/src/main/java/app/concat/editor/export/ExportManager.kt` (current fork/main).
- Export output is created under the app-private cache directory `cache/exports/`, with a sanitized title and timestamp-based filename.
- After rendering, `publish()` copies the file into the public MediaStore Movies/Concat collection. On Android 10+ it uses `RELATIVE_PATH` and `IS_PENDING`, then clears the pending flag after writing; on failure it deletes the MediaStore row. On pre-Android-10 devices it writes the legacy Movies/Concat file path, consistent with the manifest's WRITE_EXTERNAL_STORAGE permission capped at API 28.
- The share sheet prefers the published MediaStore URI; if publication failed, it uses FileProvider for the app-private cache file. The outgoing ACTION_SEND intent has MIME type video/mp4 and FLAG_GRANT_READ_URI_PERMISSION. This is a read-only share grant.
- No explicit deletion of the app-private export file was found in the reviewed ExportManager flow after publish, share, cancel/dismiss, or completion. The app-private copy can therefore remain in cache until Android/app cache cleanup. This is a **DATA-RETENTION / PRIVACY CONSIDERATION**, not evidence that another app can read the file. A future hardening option is a documented retention policy and bounded cleanup of old exports, ensuring no active share/export is deleted.
- The published Movies/Concat copy is intentionally user-visible and remains outside app-private storage; user deletion is the expected lifecycle for that copy.

### Automation server startup — caller confirmed
- Source: `src/crates/concat/src/panes/settings.rs` (current fork/main), in `restart_server()` and `apply_server_draft()`.
- The desktop settings layer starts the JSON server only when the saved Automation server preference is enabled. It parses the saved listen value as a SocketAddr, passes it as `Config.json`, passes the configured token (or lets the server mint one when blank), and registers the discovery file under the app config directory.
- Changing address while the server is running causes a restart; changing only the token swaps the token without restarting active jobs. Restarting with active jobs asks for confirmation before stopping those jobs.
- The server library's documented default Config has no listener, but the desktop UI explicitly supplies a TCP address when enabled. The default loopback address and off-loopback warning-state plumbing were reviewed in the prior checkpoint. This pass confirms the production caller and does not find a hidden auto-start path outside the preference switch in the reviewed settings code.
- The settings model passes a `server_local` boolean derived from whether the host is loopback into the UI. The exact rendered warning copy/confirmation behavior was not independently verified in this pass; do not overstate it as a mandatory confirmation gate. Off-loopback binds remain an operator-configured plaintext exposure risk unless protected by an encrypted tunnel/network isolation.

### GitHub Actions permissions and reusable workflow secrets — refined
- Sources: `.github/workflows/ci.yml`, `.github/workflows/mobile.yml`, `.github/workflows/build-app.yml`, `.github/workflows/release.yml` (current fork/main).
- CI, mobile, and desktop build workflow headers/jobs do not declare explicit least-privilege `permissions:` blocks. Their effective `GITHUB_TOKEN` rights therefore depend on repository/organization Actions defaults and caller context. The release workflow's publish job alone explicitly grants `contents: write`; this is appropriately isolated within that workflow.
- CI and mobile use `pull_request` rather than `pull_request_target` in the inspected triggers. The inspected workflows pin third-party actions to full commit SHAs.
- Release invokes the desktop and mobile reusable workflows with `secrets: inherit`. Their workflow declarations enumerate the secret names they accept, but this is not by itself proof that all inherited secrets are exposed to every step; exact secret-expression usage and environment protections still need repository/runtime review. Android signing is gated by the release-only `sign: true` input and is described as a separate post-build step; no PR signing secret path was observed in the reviewed mobile workflow.
- Classification: **HARDENING RECOMMENDATION**, not a confirmed token-abuse vulnerability. Recommended: set explicit minimal permissions at workflow/job level (for example, read-only contents for checkout/build jobs and write only for publish), then run the full reusable workflows to verify artifact/cache/upload requirements. Inspect actual repository Actions defaults, branch/tag rules, environments, and secret configuration before claiming effective privileges.

## Findings register update
- `ANDROID-EXPORT-RETENTION-001` — App-private export copies under cache/exports are not explicitly deleted by the reviewed ExportManager lifecycle; bounded age/size cleanup is a privacy/retention hardening option. No cross-app access demonstrated.
- `CI-PERM-001` — Reconfirmed hardening recommendation: CI/mobile/build workflows omit explicit least-privilege token permissions; effective token scope depends on GitHub repository/organization defaults and reusable-workflow caller context.
- `MCP-BIND-001` — Caller-level refinement: desktop starts the TCP server only when the preference is enabled and passes the configured socket address; UI receives loopback state, but rendered warning/mandatory confirmation was not verified here. Non-loopback plaintext risk remains conditional.

## Next queue (updated)
1. Review actual Android device/runtime behavior: picker URI copy under background/process pressure; export/share URI grant recipient behavior; cache retention and cleanup.
2. Locate the UI source that consumes `server_local` and verify whether off-loopback warning is informational or a blocking confirmation.
3. Verify Windows discovery-file ACLs and test two simultaneous desktop instances for discovery-file overwrite/removal races.
4. Verify ureq 2.12.1 redirect semantics from exact crate source or an isolated test, including HTTPS-to-HTTP and cross-origin Authorization behavior.
5. Reproduce the WGSL conditional-break gap with a regression test and determine runtime GPU impact; no code patch or tests were run.
6. Add explicit minimal GitHub Actions permissions only after inventorying checkout, artifact, cache, reusable-workflow, and publish requirements; verify repository/org defaults and protections.
7. Continue endpoint-to-source mapping for network traffic and inspect actual VirusTotal dropped text artifacts if the user can provide them.

- No application source or workflow source was changed in this review. No build, unit test, Android device test, or GPU runtime test was run.


## Additional review — 2026-12-24 (WIB), WGSL loop termination audit

### Confirmed static-validation defect: loop termination is not proven
- Source: `src/crates/concat-effects/src/shader.rs`, current fork/main, functions `budget()` (lines 1080 onward), `bounded()` (1111 onward), and `breaks()` (1146 onward).
- The stated security contract says every community shader loop must have a way out, because a non-terminating shader can hang the GPU/device.
- The implementation does not prove that contract:
  1. `bounded()` accepts any loop whenever `break_if.is_some()`, regardless of whether the condition can ever become true. A `break if false` / condition that remains false is accepted.
  2. Otherwise it accepts the loop when `breaks(body)` returns true. That helper uses existential logic (`any`) through `if` and `switch`: one branch containing a break is enough, even if another reachable branch never breaks.
  3. `breaks()` treats a `Break` nested inside a `Switch` as a loop exit. A break that exits only the switch does not prove the enclosing loop exits.
- Therefore a WGSL shader can pass this custom termination check while retaining a path that loops indefinitely. Naga's syntactic/semantic validation does not, by itself, prove runtime termination of arbitrary shader loops.
- Security impact: a malicious or defective community effect can potentially monopolize/hang GPU execution and destabilize the app or graphics driver. Actual device/driver impact varies; no runtime hang or system-wide crash was reproduced. This is a **confirmed validation logic defect**, with runtime denial-of-service impact plausible but not yet demonstrated.
- Proposed regression cases (not yet added/run): (a) loop with `break if false`; (b) `if condition { break; }` with a reachable non-breaking else path; (c) loop containing a switch whose case has `break` but whose enclosing loop has no exit; (d) positive controls with an unconditional break on every path or a genuinely bounded induction loop accepted under an explicit safe policy.
- Recommended remediation: do not attempt to infer general termination from the presence of any break. Prefer a deliberately restrictive shader policy that rejects all loops unless a conservative structural proof can be made, or impose a robust execution budget/timeout at the GPU boundary where supported. A syntactic checker should model loop exits separately from switch exits and require all reachable control-flow paths to terminate; merely changing `||` to `&&` is not sufficient because switch-break and conditional break_if cases remain.
- Classification: **HIGH-priority hardening/security defect (potential GPU denial of service)**. This is not evidence of native code execution, sandbox escape, or data exfiltration.

### Other source-level checks in this pass
- `src/crates/concat-host/src/account.rs`: production-facing `Hub::new()` reads `CONCAT_HUB` and accepts both HTTP and HTTPS; authenticated `me()` and sign-out calls attach a Bearer token. `Hub::at()` is also used by local HTTP test fixtures in the same file. A full cross-repository call-site inventory was not established, so do not treat the test-only appearances as proof that production uses arbitrary HTTP; the environment override remains the confirmed conditional transport risk already recorded as `CFG-NET-001`.
- `src/crates/concat-host/src/net.rs`: the wrapper delegates redirects to ureq's default AgentBuilder behavior and does not explicitly configure redirect policy. The lockfile pins ureq 2.12.1 for this crate, but the exact redirect and Authorization-forwarding semantics were not established from the vendored crate source or a targeted test. `NET-REDIR-001` remains open.
- `src/crates/concat/src/panes/settings.rs`: the settings model computes `server_local` from loopback status and passes it into SettingsData. The Slint view source consuming that field was not located in this pass; warning/confirmation semantics remain unverified.
- Android runtime permission/URI-grant call sites were not located by repository code search in this pass. The prior Android manifest and export manager observations remain as previously recorded; no new claim about RECORD_AUDIO prompt timing or persisted picker grants is made.

## Findings register update
- `SHADER-BOUNDS-001` — **Confirmed**: custom WGSL loop checker accepts loops with only conditional `break_if`, existential branch break, and switch-local break. A reachable non-terminating path can pass validation. Potential GPU denial of service; runtime reproduction and regression tests pending.
- Existing `SHADER-RESOURCE-001` remains open for broader GPU resource/instruction/device-loss budgets; it is distinct from this confirmed termination-check defect.

## Next queue (updated)
1. Prioritize a minimal regression-test suite for `SHADER-BOUNDS-001`; inspect Naga IR semantics for switch/loop break targets and design a conservative proof or reject-loop policy.
2. Run shader unit tests and a targeted GPU timeout/isolation test in a controlled environment before preparing a patch. Do not claim the issue fixed until tests and runtime behavior are verified.
3. Inspect exact ureq 2.12.1 source / write a local HTTP redirect harness to verify HTTPS downgrade, cross-origin redirect, Authorization handling, and POST behavior.
4. Locate the Slint UI source consuming `server_local`; confirm the UX and whether a non-loopback bind requires explicit acknowledgement.
5. Inventory production `Hub::new()` / `Hub::at()` call sites, plus Android runtime permission and picker URI grant lifecycle.
6. Continue Windows discovery ACL and concurrent-instance checks; no Windows runner/device test was run.

- No source code, tests, or workflow files were changed in this review. No build, unit test, Android device test, or GPU runtime test was run.


## Additional review — 2026-12-24 (WIB), shader loop guard and Android URI import

### Shader loop-termination guard — confirmed static-analysis gap
- Sources: `src/crates/concat-effects/src/shader.rs` (current fork/main; blob `5fd17f045277b8ce303a4a09ac9f7c9cbe782b33`), `src/crates/concat-effects/src/manifest.rs` (blob `337c6ea53aed461435784f2b85aa3d4daa4b9670`), `src/Cargo.lock`.
- The shader compiler calls `budget(&module, entry, passes.len())` after Naga WGSL parsing and validation. Thus the loop guard is active on the compile/load path, not dead code.
- `bounded()` accepts a Naga Loop if either `break_if` exists or `breaks(body)` returns true. `breaks()` returns true if it finds any syntactic Break anywhere under a Block, If, or Switch, without proving that the branch can execute or that every path reaches the break.
- Therefore the current check establishes only that a possible syntactic exit exists, not that the loop is guaranteed to terminate. A loop with a break under a condition that can remain false indefinitely, or a `break if` condition that may never become true, can pass this check. This defeats the stated guarantee that community shaders cannot contain a non-terminating loop. This is a **confirmed validation weakness by source inspection**; no GPU hang or device-wide impact has been reproduced.
- Naga and wgpu are both locked at 30.0.1. The compiler uses all validation flags and empty optional capabilities, but those checks validate WGSL semantics/capabilities, not a finite execution-time budget.
- Existing tests reject obvious infinite loops and accept a loop whose counter reaches a break, but do not test a conditional break that is unreachable or a `break if` that never becomes true.
- Proposed hardening (not implemented): do not treat arbitrary conditional exits as proof of bounded execution. Either restrict accepted loops to statically provable finite iteration patterns, reject general `loop` constructs, or introduce a separately enforceable execution budget if the GPU API/runtime supports one. Add regression cases for a break hidden behind a condition that can stay false and for a false `break if`. Do not claim a GPU timeout/fuel mechanism exists until verified.
- Finding: `SHADER-LOOP-001` — **confirmed shader validation weakness / potential GPU hang or severe rendering stall**. Severity remains provisional pending a controlled test on a disposable device and impact characterization. Treat third-party effect packages as untrusted until fixed.

### Android media import — URI permission handling is simpler than a persisted grant
- Sources: `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt` (blob `99bb9ac27a58081e935d4da09f2f7b9948f4a6f2`), `android-native/app/src/main/java/app/concat/editor/ConcatApplication.kt` (blob `9d6c2fdc47ec40041d6054243407a29fdf63bad9`).
- The picker URI is read with `ContentResolver.openInputStream()` and copied to `filesDir/media/` using a per-pick timestamp-prefixed filename. The engine then works with the app-owned file path, not the provider URI.
- The inspected import path does not call `takePersistableUriPermission` or `releasePersistableUriPermission`. Since it copies the selected content while the URI is available, persistent URI access is not needed for this path. This narrows the prior open question: persisted-grant lifecycle is not part of the reviewed `copyIn()` flow.
- SubRip import deletes its temporary copied file in a `finally` block. General media copies in `filesDir/media/` are intentionally retained for project use; a complete lifecycle/cleanup audit of those files is still open.
- `copyIn()` streams until EOF without an explicit byte ceiling in this method. A very large or unbounded document-provider stream could consume substantial private storage. This is a **resource-boundary review item**, not a confirmed exploitable vulnerability: upstream picker behavior, provider trust, engine-side limits, and intended support for large video files must be considered before imposing a cap.
- No runtime test of malicious/custom document providers, process death during copy, or storage exhaustion was run.

### Additional source-control facts
- `src/Cargo.lock` pins `ureq 2.12.1` (SHA-256 package checksum `02d1a66277ed75f640d608235660df48c8e3c19f3b4edb6a263315626cc3c01d`) and also contains a separate `ureq 3.4.1` dependency. The Concat host's `net.rs` uses the 2.x AgentBuilder API. This identifies the exact locked version for the still-open redirect review; behavior was not inferred from the lockfile.
- The app's `mediaDir` is `filesDir/media`, i.e. internal app-private storage. Export cache and imported media therefore have different lifecycles: export copies under cache are cache-retained, while imported media under files are persistent app data until the app/project cleanup removes them.

## Findings register update
- `SHADER-LOOP-001` — confirmed: syntactic-break test is insufficient to prove loop termination; potential denial of service through an unbounded shader loop. No runtime reproduction yet.
- `ANDROID-URI-002` — refined: current media import copies URI data into app-private files and does not persist URI grants; no persistable-grant cleanup issue identified in this path.
- `ANDROID-IMPORT-SIZE-001` — open resource-boundary item: `copyIn()` has no explicit per-file byte limit in the inspected method; determine whether safe caps/stream cancellation are appropriate without breaking legitimate large media imports.

## Next queue (updated)
1. Design and add regression tests for the shader loop-guard weakness; determine the safest compatibility-preserving policy before changing production code. Run targeted tests/build in an environment with the repo checkout before any patch is committed.
2. Inspect shader package installation/import size limits and whether untrusted shader compilation itself is bounded by input-size/time limits.
3. Audit Android media import lifecycle: where `filesDir/media` items are deleted, whether project references protect active assets, and whether partial copies are cleaned on failure/cancellation.
4. Consider streaming byte limits and cancellation for document-provider imports; first measure existing supported media sizes and inspect engine limits.
5. Verify exact ureq 2.12.1 redirect semantics from crate source or isolated tests; include HTTPS downgrade and cross-origin Authorization behavior.
6. Continue verifying server UI non-loopback warning/confirmation and Windows discovery-file ACL/race behavior.
7. No application code, workflow, or test files were changed in this review. No build, unit test, Android device test, or GPU runtime test was run.


## Additional review — 2026-12-24 (WIB), ureq redirects, Automation UI, Android media retention

### ureq 2.12.1 redirect semantics — resolved from exact locked source
- Sources: `src/Cargo.lock` pins `ureq 2.12.1` for the Concat host path; exact upstream source reviewed at tag `algesten/ureq 2.12.1`, files `src/agent.rs` and `src/unit.rs`.
- `AgentBuilder::new()` defaults to a maximum of 5 redirects, `RedirectAuthHeaders::Never`, and `https_only: false`. Concat's `net::agent()` sets connect/read timeouts and TLS config but does not override these three redirect settings.
- The redirect implementation explicitly strips `Authorization` (and `Cookie`) from redirected requests under the default `Never` policy. This prevents the Hub Bearer token supplied by `account.rs` from being forwarded to a redirect target, including a different host.
- ureq does **not** enforce HTTPS-only by default. Therefore an HTTPS request may follow a redirect to HTTP unless the caller configures `https_only(true)`. In this app's current wrapper, that downgrade is possible, but the default redirect policy removes Authorization before following it. Do not describe this as a confirmed Bearer-token leak.
- Method handling in ureq 2.12.1: 301/302/303 changes non-GET/HEAD requests to GET; 307/308 preserves the method only for GET/HEAD/OPTIONS/TRACE, and the source explicitly notes that 307/308 are not followed for methods with a body (including POST). This reduces risk of silently replaying an authenticated POST body through redirects.
- Classification: `NET-REDIR-001` **resolved** for credential-forwarding behavior; residual transport-hardening recommendation remains to use `https_only(true)` for Hub traffic and/or reject non-HTTPS Hub base URLs. Existing `CFG-NET-001` remains the stronger conditional risk: if a user deliberately configures `CONCAT_HUB=http://...`, the initial authenticated request itself can carry Bearer credentials over plaintext.
- No redirect harness or runtime request test was run; conclusion is based on the exact dependency source corresponding to the lockfile.

### Automation Server external-address warning — informational, not a gate
- Source: `src/crates/concat/ui/dialogs/settings.slint`, Automation page (current fork/main).
- When `server-local` is false, the UI renders a danger-styled warning with the localized `settings.exposedAddressWarning` text and a `This computer only` button that changes the host back to `127.0.0.1`.
- The Apply button remains separately available and its enabled state is driven by valid/pending input; there is no separate acknowledgement checkbox, modal confirmation, or requirement to press the loopback button before applying a non-loopback address in the inspected UI path.
- Classification: this is a visible warning with a safe shortcut, not a hidden bind and not a mandatory confirmation gate. Users can still intentionally apply a non-loopback address. The server's token is required, but TCP is plaintext; network exposure remains a conditional configuration risk.
- Finding: `MCP-UI-001` — **UX/security hardening**: consider a one-time explicit acknowledgement or safer default/stronger copy before applying a non-loopback bind. No source change made.

### Android media import retention — project deletion does not clean imported source copies
- Sources: `EditorViewModel.kt`, `ConcatApplication.kt`, `ConcatApi.kt`, `src/crates/concat-api/src/lib.rs`, `src/crates/concat/src/studio/project_files.rs`, `ProjectsScreen.kt` (current fork/main).
- Normal Android media import uses `copyIn(uri)` to copy provider content into `filesDir/media/`; the API then calls `media::probe(file)` and stores the resulting file path in the project's media document. The imported file is not copied into the project folder by the inspected API import path.
- The projects screen's delete operation closes the project and deletes only `File(project.path).deleteRecursively()`. It does not delete the source copy under the app-wide `filesDir/media/` directory.
- No safe reference-counted or age-based cleanup of these imported media copies was located in the inspected Android import/project-delete flow. This means copies can remain after the project that first imported them is deleted. This can consume internal app storage and retain personal media longer than the user expects.
- This behavior may support reuse of one media path by multiple projects, so deleting a file just because one project is removed would be unsafe. A correct cleanup design must account for all open/recent projects, templates, in-progress imports, and active operations, or provide a user-visible storage manager with explicit confirmation.
- SubRip import is a separate flow and deletes its temporary copy in a `finally` block after captions are imported. Do not conflate that temporary-file lifecycle with normal media imports.
- Classification: `ANDROID-MEDIA-RETENTION-001` — **confirmed retention behavior / privacy and storage hygiene concern**, not cross-app data exposure. App-private `filesDir` storage limits access by other ordinary apps; uninstall/app-data clear removes app-private files.
- Functional consideration: because the project document stores paths under app-private `filesDir/media`, copying only the project folder to another device does not necessarily bring its source media along. This should be evaluated as a portability/backup design issue, not automatically a security vulnerability.

## Findings register update
- `NET-REDIR-001` — resolved at source level: ureq 2.12.1 defaults to stripping Authorization/Cookie on redirects; HTTPS downgrade is not blocked by default but does not forward Bearer under the default auth policy. Runtime redirect harness remains unrun.
- `MCP-UI-001` — confirmed UI behavior: non-loopback bind shows a warning and a loopback shortcut, but no mandatory acknowledgement gate was found.
- `ANDROID-MEDIA-RETENTION-001` — confirmed: normal imported source files are kept in app-wide private media storage and project deletion removes only the project directory; safe reference-aware cleanup is not present in the reviewed flow.

## Next queue (updated)
1. Prioritize the confirmed shader loop termination flaw: add regression tests for conditional `break_if`, branch-local breaks, and switch-local breaks; choose conservative loop policy before patching.
2. Design an Android media storage manager/reference-aware cleanup policy; do not delete media on single-project deletion without proving no other project references it.
3. Evaluate portability: export/backup a project with its imported media or relink missing app-private media on restore.
4. Consider enforcing HTTPS-only for Hub requests and rejecting non-HTTPS `CONCAT_HUB` in production configuration; preserve HTTP only for explicit test fixtures.
5. Consider explicit acknowledgement before applying non-loopback Automation Server binds, or retain the current warning but document the plaintext exposure clearly.
6. Continue Windows discovery-file ACL and multi-instance race review; no Windows runtime test was run.
7. No application source, workflow, or test files were changed in this review. No build, unit test, Android device test, or GPU runtime test was run.


## Focused follow-up — 2026-12-24 (WIB), shader loop-guard verification

### Exact current-fork source and test review
- Repository/ref: `sabathuza/Concat-Audit-Fork`, branch `main`.
- Source: `src/crates/concat-effects/src/shader.rs`, blob SHA `5fd17f045277b8ce303a4a09ac9f7c9cbe782b33`.
- The `budget()` function invokes `bounded()` for every module function and every entry point after WGSL parse/validation. This confirms the loop guard is on the shader compilation/load path.
- `bounded()` accepts a `Loop` whenever either `break_if.is_some()` or `breaks(body)` is true. It then recursively checks nested blocks, if branches, switch cases, and loop bodies/continuing blocks.
- `breaks()` returns true on the first syntactic `Break`, and recursively searches blocks, either side of an if, and every switch case. It does not prove that the condition is reachable, that all branches terminate, or that a switch break exits the enclosing loop.
- Existing test `a_hostile_shader_is_refused_at_load` verifies an obvious endless loop and a nested endless loop are rejected, and verifies a loop with a counter/conditional break plus a bounded `for` loop is accepted. It does not exercise conditional-only exits, `break if false`, or switch-local break confusion.
- This confirms the previously recorded `SHADER-LOOP-001` weakness is not merely a comment/documentation mismatch: the permissive checker is actively called before shader compilation completes.

### Regression cases required before remediation
1. `loop { if (false) { break; } }` must be rejected (a syntactic break exists but is unreachable).
2. `loop { break if false; }` must be rejected (a syntactic `break_if` exists but is never true).
3. `loop { switch i { case 0: { break; } default: {} } }` must be rejected where the switch's break exits only the switch and no loop exit exists.
4. `loop { if (condition) { break; } }` must not be accepted as guaranteed terminating merely because one branch breaks.
5. Retain positive tests for finite induction loops and loops whose every reachable path exits under a deliberately documented conservative policy.

### Remediation constraints
- Do not make a superficial `||` to `&&` change: it would not solve reachability, branch completeness, or switch-break target semantics.
- Do not claim a generic GPU instruction-fuel/timeout exists; none was established in this review.
- A conservative reject-general-loops policy is safer but may reject legitimate effects (including bounded blur/tap loops); compatibility impact must be measured against bundled/community shaders before adoption.
- Prefer a structural termination proof with correct Naga control-flow semantics and explicit iteration bounds, or reject unsupported loop forms. Treat the runtime GPU execution boundary as a separate defense-in-depth area.
- No patch was prepared/applied in this focused pass. No build, shader unit test, or GPU runtime test was run.

### Updated status
- `SHADER-LOOP-001`: **confirmed static validation weakness**, source and test gap reverified on current fork/main; GPU denial-of-service impact remains plausible but not runtime-reproduced.
- `SHADER-BOUNDS-001`: retain as related historical label only if the master register already uses it; avoid counting the same loop-termination defect twice.
- Reviewed source file unchanged; no code/test/workflow changes made.

### Next work queue
1. Inspect Naga 30.0.1 IR break/continue semantics and design a correct loop-exit analysis that distinguishes loop breaks from switch breaks.
2. Enumerate bundled WGSL effects using loops to estimate compatibility impact before choosing reject-all versus bounded-loop policy.
3. Add the five regression classes above, then run focused `concat-effects` tests and full relevant workspace checks on a real checkout.
4. Continue Android import size/cancellation and media retention lifecycle review; do not add automatic deletion without reference-aware design.
5. Continue Windows discovery-file ACL and multi-instance race review; no Windows runtime test has been run.


## Android import follow-up — 2026-12-24 (WIB), stream bounds and failure cleanup

### Exact source review
- `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt`, blob `99bb9ac27a58081e935d4da09f2f7b9948f4a6f2`.
- `copyIn(uri)` queries the display name, creates a timestamp-prefixed file under `app.mediaDir` (`filesDir/media`), opens a provider stream, then calls `stream.copyTo(output, 1 shl 20)`.
- The 1 MiB argument is only the copy buffer size, **not** a maximum file size. The loop copies until EOF and this method has no explicit byte ceiling, progress/cancellation check, or free-space preflight.
- If stream reading or writing throws after the target has been created, this method has no catch/finally cleanup for the partially written target. The SubRip caller deletes its file in a `finally`, but normal media import, overlay, replace, and cover-picture callers do not wrap `copyIn()` in equivalent cleanup. Thus a failed/cancelled copy can leave an orphaned partial file in app-private media storage.
- The multi-select import and overlay methods process URIs sequentially. No aggregate import-size budget is applied in the inspected methods.
- `ConcatApplication.mediaDir` explicitly resolves to `File(filesDir, "media")`; this is app-private persistent storage, distinct from project folders under external app files.
- The API import path probes the copied file and stores its path as project media. Project deletion in `ProjectsViewModel.delete()` removes only the project directory. No cleanup/reference scan for `filesDir/media` was located in the inspected paths.

### Classification and limits
- `ANDROID-IMPORT-SIZE-001` remains an **open resource-boundary concern**, not a confirmed exploitable vulnerability. Very large imports may exhaust private storage; exploitability depends on picker/provider access, device free space, and intended large-video support.
- New observation `ANDROID-IMPORT-PARTIAL-001`: **confirmed cleanup gap by source inspection** — failed/interrupted stream copies can leave partial app-private files. Impact is storage waste/retention, not cross-app disclosure. Runtime failure injection was not performed.
- Do not impose an arbitrary small size limit: Concat intentionally supports large video files. A safe fix should use configurable/format-aware limits if justified, enforce aggregate budgets where appropriate, and always delete a partially written target on copy failure/cancellation.
- For normal imports, register the copied file only after a successful close and successful engine probe/import; if the subsequent import fails, remove the new copy only after confirming it is not already referenced by another project or operation.
- No source patch, build, Android device test, storage-exhaustion test, or provider-failure injection was performed.

### Next queue
1. Add a `copyIn` failure-cleanup test using a provider stream that throws mid-read; assert the partial target is removed.
2. Add cancellation handling and cleanup around the copy, while preserving coroutine cancellation semantics.
3. Decide whether size limits should be user-configurable or based on available storage and media support; buffer size must not be mistaken for a size cap.
4. Design a reference-aware media library/storage manager before garbage collection or project-delete cleanup.
5. Continue Naga loop-break target analysis and bundled shader compatibility inventory.


## Expanded security review — 2026-12-24 (WIB)

### New confirmed observations

1. **MCP TCP transport (`MCP-TCP-CLEAR-001`) — confirmed configuration-dependent risk.** `concat-mcp/src/backend.rs` reads `CONCAT_API_ADDRESS` + `CONCAT_API_TOKEN` and connects to the window server over TCP. `concat-server` uses plain `TcpListener`/`TcpStream`; no TLS is present. The server generates a random 128-bit token if none is configured and authenticates connections, but authentication does not encrypt the traffic. `docs/MCP.md` documents reaching a server elsewhere without an adjacent warning to use an encrypted tunnel. Keep remote TCP behind SSH/VPN; loopback is the safe local default. No packet capture/runtime test was performed.

2. **MCP read roots (`MCP-READ-ROOTS-001`) — confirmed scope limitation.** `Api::restrict_writes_to()` and `writable()` constrain write paths only. Source comments explicitly say reads are not confined. `ProjectOpen` and `MediaProbe` do not invoke the write-root check. A valid MCP/API caller can therefore request reads/probes outside the configured write roots. This is a trust-boundary limitation, not automatically an exploitable remote vulnerability; impact depends on who can reach/authenticate to the server. Consider explicit read roots or document that clients have the user's local read privileges.

3. **MCP root TOCTOU (`MCP-ROOTS-TOCTOU-001`) — hypothesis only.** The path check resolves the deepest existing ancestor before the later write. A concurrent local actor might replace a path component between check and use. No race test was performed; do not call it confirmed.

4. **Pack trust chain — positive controls reverified on current fork/main.** Ed25519 root-to-working-key and working-key-to-index signatures, domain-separation context strings, serial anti-rollback, expiry, bounded index/pack/package/file sizes, restricted IDs/filenames, SHA-256 checks, manifest ID matching, and staged writes were inspected. The custom `CONCAT_HUB` override still accepts HTTP; bearer tokens are sent in Authorization headers and pack sync allows HTTP when that base is HTTP. This is the already-recorded configuration-dependent cleartext issue, not a separate finding. These files are not in the v0.2.14 tag tree.

5. **Android FileProvider — positive control.** `FileProvider` is non-exported with URI grants. `file_paths.xml` exposes only `cache/exports/` and `files/app.concat.editor/logs/`, not broad filesystem roots. The app manifest does not declare SMS, contacts, location, or camera permissions. Base manifest has no explicit cleartext/network-security attribute; merged manifest/runtime behavior remains unverified.

6. **CI hardening.** Inspected CI and mobile workflow files do not declare a top-level least-privilege `permissions:` block. Effective token rights depend on repository/organization settings. Release publish separately requests `contents: write`. Mobile signing secrets are injected only in the signing step gated by `inputs.sign && matrix.ship`; this is a positive separation control. No workflow success result for the latest audit-doc commit was confirmed.

### Source evidence reviewed this pass
- `src/crates/concat-mcp/src/backend.rs` blob `d228538fba2167e6a88904ff5a0df823e23c3c89`
- `src/crates/concat-server/src/lib.rs` blob `859757949341a38e76a515a9095bdec4626a9f77`
- `src/crates/concat-server/src/json.rs` blob `a85f78ad0e091bfd39ebec9702e6e5341ee74e6b`
- `src/crates/concat-api/src/lib.rs` blob `8e648912e5471144a11459d2cdcdc1a54512bfb7`
- `src/crates/concat-host/src/packs/index.rs` blob `30312d687ffb1a9ad765ae99c509c54ba9e7dad3`
- `src/crates/concat-host/src/packs.rs` blob `7b2c41c562e41e73919edb6bb73e4a1fd5e8b9ef`
- `src/crates/concat-host/src/account.rs` blob `f474b3a1b4fb2260bf72fdabfc55aa6423c621de`
- `android-native/app/src/main/AndroidManifest.xml` blob `d8908deca426b0fdea4bf29464be474bb3070a50`
- `android-native/app/src/main/res/xml/file_paths.xml` blob `96df817113727e18bf9ba2e25a754e15880d11df`
- `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt` blob `99bb9ac27a58081e935d4da09f2f7b9948f4a6f2`
- `android-native/app/src/main/java/app/concat/editor/ui/projects/ProjectsScreen.kt` blob `10c966382017dbe822c9bb97892b9b86faa5d6a3`

Detailed analysis: `docs/security-audit/01-FOLLOWUP-SOURCE-REVIEW.md` (updated in this session).

### Status and scope discipline
- `SHADER-LOOP-001`: confirmed static validation weakness on current fork/main; GPU hang/DoS impact not runtime reproduced.
- `ANDROID-IMPORT-PARTIAL-001`: confirmed source-level partial-file cleanup gap; runtime failure injection not performed.
- `ANDROID-IMPORT-SIZE-001`: open resource-boundary concern; 1 MiB is a buffer size, not a cap.
- `MCP-TCP-CLEAR-001`: confirmed configuration-dependent cleartext transport exposure.
- `MCP-READ-ROOTS-001`: confirmed read-root limitation; exploitability depends on caller trust/reachability.
- `MCP-ROOTS-TOCTOU-001`: unconfirmed hypothesis only.
- Account/pack findings and the newly reviewed Android files are current fork/main evidence, not v0.2.14 tag evidence unless separately matched against that tag's tree.

### Next work queue (priority order)
1. Design and test shader-loop validation that distinguishes loop exits from switch breaks and proves all reachable paths terminate; inventory shipped WGSL loops first.
2. Add Android `copyIn` failure/cancellation cleanup tests and design reference-aware media retention; do not add blind deletion.
3. Trace every MCP/API path-taking read and write operation; decide whether to add read-root confinement and document the trust model.
4. Document/enforce loopback-only TCP by default and require SSH/VPN for remote API use; consider refusing non-loopback binds without an explicit secure-transport acknowledgement.
5. Revisit `CONCAT_HUB` HTTP override: make HTTPS the default and require an explicit unsafe opt-in for local test servers, with tests ensuring bearer tokens are never sent over untrusted HTTP.
6. Inspect actual merged Android manifest and runtime cleartext policy; perform FileProvider grant/URI tests on API 30 and 35.
7. Add explicit least-privilege GitHub Actions permissions after enumerating all workflow token operations; add a dependency vulnerability scanner with documented exceptions.
8. Continue exact v0.2.14 tag-specific source tracing separately from current fork/main review.
9. Run focused Rust/Kotlin tests and CI; no patch, build, runtime test, or PR was produced in this pass.


### Critical addendum — MCP write-root bypass (`MCP-WRITE-ROOTS-001`)

**Status: confirmed by source inspection; runtime reproduction not performed.** A full enumeration of `self.writable(...)` calls in `src/crates/concat-api/src/lib.rs` shows the guard is applied to project-create location, template-instantiation location, export output, and image/cover output paths. It is not applied to `ProjectOpen`, `ProjectSave`, or `ProjectClose(save=true)`.

- `ProjectOpen` dispatches to `open()` without a root check. `open()` calls `projects::open()` and `adopt()`; `adopt()` claims a project lock, which may write a lock file inside the external project directory.
- `ProjectSave` dispatches to `save()` without a root check. `save()` calls `session_mut(path)?.save(...)`.
- `ProjectClose(save=true)` calls the same unguarded save path.
- Therefore a valid API/MCP caller can open an existing project outside configured write roots, edit it, and save it. This bypasses the documented/configured write-root boundary. It is stronger than the previously recorded read-root limitation.

**Recommended remediation:** decide whether `roots` is a security boundary. If yes, check canonical project paths on open and re-check immediately before every disk mutation, including save and close-with-save. If external project reads are intentionally supported, introduce separate read and write roots and require the project to be inside a write root before saving or creating a lock. Add regression tests for outside-root open/save/close-save, symlinked paths, and valid in-root workflows. Do not rely only on a check at open time; re-check at the write boundary.

Detailed source analysis and exact line context are appended to `docs/security-audit/01-FOLLOWUP-SOURCE-REVIEW.md`. No code fix or runtime proof-of-concept was produced.

### Regression-test follow-up (2026-12-24)

Two focused regression-test additions were committed to current fork/main:

- src/crates/concat-api/src/project_close_tests.rs: tests that ProjectOpen outside configured write roots is refused without retaining a project claim, and that ProjectSave plus ProjectClose(save=true) re-check roots even when the project was opened before roots were tightened.
- src/crates/concat-effects/src/shader.rs: tests that a statically unreachable conditional break, break if false, and a switch-local break do not count as an exit from the enclosing loop.

Commits:
- API tests: d9b89e394060a505426817a17af34ee98b3256aa
- Shader tests: dcaf71f6d8dfcd9c5e54c5864d9b2a1c31c5131f

**Execution status:** tests have been added but were not run in this environment. The API tests are expected to expose the existing root-bypass behavior; the shader tests are expected to expose the syntactic-break validator weakness. They are regression tests, not fixes. No production code was changed. Do not mark either issue resolved until tests are executed against a patch and the full relevant test suite passes.

Next:
1. Run cargo test -p concat-api --lib and cargo test -p concat-effects shader::tests::unreachable_and_switch_local_breaks_do_not_bound_a_loop in a configured Rust build environment; record exact outcomes.
2. Fix MCP path policy at open and disk-write boundaries, then add in-root, symlink, and lock-file regression coverage.
3. Replace shader's syntactic break scan with conservative, correct loop-exit validation; account for Naga break scope in switch statements and actual reachability.

### Android media-copy hardening (2026-12-24)

A narrow production fix and JVM regression tests were added to current fork/main:

- EditorViewModel.copyIn() now delegates to MediaImport.kt.
- copyToMediaDirectory() creates a unique file in the app media directory and removes that newly created target if copying or stream/file closing throws. It does not delete any pre-existing media file.
- Unique temp-file creation also prevents two picks with the same display name in the same millisecond from truncating each other.
- MediaImportTest.kt covers partial-stream failure cleanup and duplicate display-name uniqueness. JUnit 4.13.2 was added as a test dependency.

Commits:
- EditorViewModel integration: 72e0f8fb48f31f6861d405e22baf50379b855770
- Helper: 5a249d87129e481b0a54d50b8d41c7a662ca6754
- JVM test dependency: 6691ae353d5802a2289e7345b57d5e0989595d94
- Tests: 255a55df6cf4eb2e14d841854b883cee3e787573

**Verification:** GitHub file/commit diffs were inspected. No Android Gradle/JVM test execution was available; the commit has no reported workflow runs or status checks. Treat this as a committed source fix with unverified tests, not as a proven runtime fix. The separate lifecycle case where copying succeeds but a later project import/replace fails may still leave an unreferenced complete file; do not add broad media deletion without reference-aware ownership/GC.

### MCP write-root enforcement patch (2026-12-24)

A production-source remediation is now committed on current fork/main:

- Api::open() checks writable(path) before looking up/opening the project. This prevents a restricted API from creating a writable session or project lock outside configured roots.
- Api::save() checks writable(path) immediately before Session::save(). ProjectClose(save=true) uses this same guarded save path.
- The restrict_writes_to() documentation now accurately states that ProjectOpen is write-capable because it claims a project lock and creates an editable session; read-only media probes remain unrestricted.
- Regression tests now cover outside-root open, save, close(save=true), a valid in-root create/edit/save/close flow, and (Unix) a symlink inside an allowed root pointing to an outside project.

Commits:
- Production guard: 59a91954c47412f2610514e7ec6e4228136a8a34
- In-root and symlink tests: cc3cb799a6387b2682e8a1d4a376b98a7a60de98
- Test path correction: e916227c84b451d0c7a7f33f3451445efae21774

**Verification:** source diff inspected; Rust tests were not run. The patch is committed but not verified by build/runtime. Run cargo test -p concat-api --lib. The symlink test is cfg(unix). Keep MCP-WRITE-ROOTS-001 open until tests pass and a transport-level check confirms the configured roots are actually applied to the MCP/API instance. Review symlink/race behavior and all alternate save paths before closure.

### MCP empty-home-root fail-open edge and remediation (2026-12-24)

A second root-enforcement edge was found while tracing the server wiring:

- Api::writable() treats an empty roots vector as unrestricted.
- concat_server::home_root() previously returned an empty vector when HOME and USERPROFILE were both absent/empty.
- Server::start() and concat_mcp::Headless::with_api() used that empty result as the effective roots and called restrict_writes_to(empty), which is a no-op. In that environment, a network/API server could therefore run without a write-root boundary despite the documented home-root default.

Committed remediation:
- home_root() now falls back to the process current directory when no home is configured.
- Server::start() refuses to start if no effective root can be named.
- Headless::with_api() falls back to "." if the home/current-directory resolution still yields no root, which fails closed when canonicalization is unavailable.
- A unit test covers home-preferred and current-directory fallback selection.

Commits: 9867a60986134c6c841be953ff8c96845a0f6e03, e0afb397b37b77ad2a0179eec75d1e0ad4bc9652, c0dddfdd5f92ecf4b9cc2dcfc21174280e119903.

Tests were not run. Track as MCP-EMPTY-ROOTS-001 — confirmed configuration-dependent fail-open in source; source remediation committed, pending tests. Note the default fallback is now current directory, not a global or filesystem root.

### Exact upstream release v0.2.14 source verification

The earlier tag-name attempt against the audit fork was not the release source. The published source tag was located in upstream repository jub0t/Concat and the following files were fetched from ref v0.2.14:

- src/crates/concat-api/src/lib.rs — blob 254a43051cc189b31ae80245d660b3e0042bbdff. ProjectOpen calls projects::open()/adopt() without writable(); ProjectSave calls Session::save() without writable(); ProjectClose(save=true) reuses that save path. The MCP write-root bypass therefore exists in the exact upstream v0.2.14 source.
- src/crates/concat-effects/src/shader.rs — blob 5fd17f045277b8ce303a4a09ac9f7c9cbe782b33. This is byte-identical to the fork/main shader blob inspected earlier. The syntactic break/break_if validation weakness is present in v0.2.14.
- android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt — blob 5e04f1d7bd198a2bd7f699e17e07236d00179c12. copyIn() has the same non-cleaning stream-copy behavior; the 1 MiB argument is still a buffer size, not a ceiling.
- src/crates/concat-mcp/src/backend.rs — blob d228538fba2167e6a88904ff5a0df823e23c3c89, byte-identical to the fork/main backend inspected.
- src/crates/concat-server/src/lib.rs — blob b9095ad49b064675974bf2a05db4db8395dfe2ea. home_root() returns an empty vector when HOME and USERPROFILE are absent; Server::start() passes the resulting empty roots into Api::restrict_writes_to(), where empty means unrestricted.
- src/crates/concat-server/src/json.rs — blob df0878855fa97d5e905b4ab6c19e4ff3d116d9b5.

Therefore MCP-WRITE-ROOTS-001, MCP-EMPTY-ROOTS-001, SHADER-LOOP-001, ANDROID-IMPORT-PARTIAL-001, ANDROID-IMPORT-SIZE-001, and the reviewed MCP TCP transport risk are attributable to upstream v0.2.14 source, subject to the same source-vs-runtime limitations. The fork fixes do not modify the upstream v0.2.14 release. HUB-HTTP-001 and pack trust-chain observations remain current fork/main only because account.rs and packs.rs are absent from the v0.2.14 tag tree.

The exact upstream source was inspected; the distributed Android APK binary itself has not been independently decompiled or compared byte-for-byte to this tag.

### Session close checkpoint — 2026-12-24

**Durable work completed in this pass**
- Verified the exact upstream v0.2.14 tag in jub0t/Concat, not the audit fork. Confirmed the MCP write-root bypass, empty-home-root fail-open, shader loop validation weakness, and Android partial media-copy cleanup issue in the release source.
- Committed a fork-side MCP open/save write-root guard and tests for outside-root, in-root, close-save, and Unix symlink cases.
- Committed a fork-side fail-closed default-root correction for missing HOME/USERPROFILE and tests for home/current-directory selection.
- Committed a fork-side Android partial-copy cleanup helper, unique target creation, and JVM tests.
- Added shader regression tests for unreachable conditional break, constant-false break_if, and switch-local break. No shader production fix was made.
- Updated the findings register and source review with exact v0.2.14 blob SHAs and strict source-vs-binary limitations.

**Test/build state:** no Cargo test, Kotlin/Gradle test, APK build, Android device test, GPU runtime test, or exploit reproduction was run. GitHub showed no workflow runs/status checks for the Android test commit when checked. Do not claim the fixes are verified. The upstream v0.2.14 release itself is unchanged by commits to this fork.

**Highest-priority next actions**
1. Run Rust tests: cargo test -p concat-api --lib; cargo test -p concat-server; cargo test -p concat-mcp; and the focused concat-effects shader test. Fix any compile/test issues first.
2. Run Android unit tests: ./gradlew :app:testDebugUnitTest (from android-native); resolve any test failures.
3. Review and correctly repair SHADER-LOOP-001; the new tests are intentionally failing regression coverage until a sound control-flow fix is implemented.
4. Verify all other API disk-write paths and transport startup roots; test MCP over the actual JSON-RPC and stdio backends.
5. Assess the complete-copy/later-import failure orphan case without deleting referenced media; design reference-aware cleanup.
6. Continue the exact v0.2.14 review of remaining Android components, permissions, network security and dependency/build chain. APK binary decompilation/integrity comparison remains outstanding.

Latest verified source/doc commits in this pass include 87e0ca30041005d971d0183c9f99006fdfc9c8a5 and the subsequent checkpoint update.
### Extended continuation — 2026-12-24 (shader, CI, MCP test quality)

Additional changes committed after the prior checkpoint:
- Shader loop analysis now ignores `break` in switch cases, ignores a break in a statically false if branch, and does not count literal/named-constant false break-if. It inspects Naga's function expression arena. This is a partial hardening only; dynamic conditional exits remain unproven and SHADER-LOOP-001 stays open.
- Four workflows now default GITHUB_TOKEN to `contents: read`: ci.yml, mobile.yml, release.yml, build-app.yml. Release publish job still explicitly requests contents: write.
- MCP tests strengthened: valid in-root path explicitly closes then reopens before editing/saving; outside-root open asserts no lock file is left.
Commits: e55cecd30eb4a522d853ebccab3593c291cdd624, eb77def4f3627ed6bbd5e082db1afd1f7b38eaad, 227e4f2cc139dc7cc103a789c0680d2dfcbdd723, 586fed8aff03cbb88dbbdf1a2b47e2310ee1cf18, ee3e1f5a42a1caa57a76d20fed084aada1a2c767, b615d794f6749904f96f9debee62590d3d70f89b, 186298c02ac3863270f7082ef28f1e071b5f3d14, c22ece43f880cc80ab105be0345e1130c7c44604, 2904236880fb273e14a5d3d9171cca537bd5eb87.

No Rust or Android tests have been executed yet. Check actual GitHub workflow runs and logs before marking any fix verified.

### Full GitHub Actions workflow inventory and run status

The repository workflow directory contains seven workflows: build-app.yml, ci.yml, mobile.yml, models.yml, nix.yml, release.yml, and terms.yml. Least-privilege defaults are now:
- `contents: read` at workflow level for CI, mobile, release, build-app, models, and Nix.
- models mirror job retains its explicit `contents: write`; release publish retains its explicit `contents: write`.
- terms workflow remains top-level `permissions: {}` and grants narrow job-level permissions only where required.

GitHub workflow metadata reports all seven workflows as active. However, the Actions runs endpoint returned `total_count: 0` at the time checked. Therefore none of the committed changes has a recorded CI run in this repository yet. Do not claim Rust, Kotlin, build, or emulator tests passed.

### Android import test strengthening

The injected stream-failure test now seeds an existing `keep.bin` file and asserts that failure removes only the newly created partial import while preserving the pre-existing media. Commit: 077a4111fbc85fd6684a4df7353cd9476215d984. Test remains unexecuted.

### MCP TCP UI warning trace completed

Current fork/main source confirms the server is disabled by default and uses loopback `127.0.0.1:7420`. The Automation settings page computes whether the selected host is loopback and displays a danger-styled exposed-address warning plus a one-click action to revert to `127.0.0.1` for any non-loopback host. This resolves the prior pending UI-warning trace for current fork/main. The transport remains cleartext; the warning is a user-facing guard, not encryption. Exact release-tag UI behavior has not been separately checked.

### Session close checkpoint — continuation pass 2026-12-24

Additional durable work since the prior checkpoint:
- Shader validator partial hardening: switch-local breaks, statically false if branches, and literal/named-constant false break-if no longer satisfy the outer loop's exit check. Dynamic conditional exits remain unresolved.
- Strengthened Android media failure test to prove a pre-existing media file survives while only the newly-created partial file is removed.
- Completed inventory of all seven GitHub Actions workflows. Six now have workflow-level `contents: read`; release publish and model mirror retain job-level `contents: write`; terms workflow remains `permissions: {}` with narrowly scoped job permissions.
- Traced MCP exposure UI and verified the exact v0.2.14 source: API disabled by default, loopback default `127.0.0.1:7420`, non-loopback warning, and one-click loopback reset. TCP is still plaintext; this is a positive control, not encryption.

Latest relevant commits:
- Android regression test: 077a4111fbc85fd6684a4df7353cd9476215d984
- All-workflow read-only defaults: 9dd4e9ab95d1b3e8222d7fb0f6f8cd7ad93667cd, a8a630c95148aabed91794cdafab71921ca94a77
- MCP warning source documentation: fee2b6cfef25e2f76ba2807fb05392a5faaaf561, 68fc79048ad2bc34bb84073392f7def2e2f37b99

**Execution status:** GitHub reports all seven workflows active but `/actions/runs` currently returns `total_count: 0`. No Rust, Kotlin, Gradle, emulator, APK, or GPU test result is available. All committed code fixes remain unverified until CI/build/test execution. The upstream v0.2.14 release is unchanged.

### Additional MCP root-normalization edge (2026-12-24)

While reviewing the new enforcement code, a further edge was identified: `restrict_writes_to()` previously stored a `PathBuf("")` unchanged when canonicalization failed. An empty path is not a meaningful confined root and can act as a prefix for unrelated paths in component-based path checks. Relative non-existent roots also remained relative while request paths are canonicalized/absolute, causing confusing false refusals.

Fork/main remediation:
- Empty root entries are normalized to the process current directory, never kept as an empty prefix.
- Relative roots are resolved against current working directory.
- Non-existent final path components are normalized through the existing-ancestor resolver, preserving intended future roots.
- Added unit tests for empty-root normalization and relative non-existent-root resolution.

Commits: dd7f268ca8434026db761a3cef01732011c1d95b (implementation), cee75422590f3cbf0b772ce4ea4aabe8a35b5d2c (tests).

No Rust build/test execution has been performed. The fork-side source fix is committed, pending tests. The same empty-PathBuf root behavior was then confirmed in exact upstream v0.2.14 src/crates/concat-api/src/lib.rs (blob 254a43051cc189b31ae80245d660b3e0042bbdff); the published upstream release remains unpatched.

### CI workflow permissions re-audit (2026-12-24)

Corrected CI-PERMISSIONS-001: the previous statement that CI/mobile workflows lacked top-level least-privilege permissions was inaccurate. All seven current fork/main workflows were inspected. Six set top-level `contents: read`; `terms.yml` sets top-level `permissions: {}`. Jobs that publish or update the terms confirmation branch grant write permissions only at job scope. The terms workflow's privileged `pull_request_target` job does not check out or execute PR code; its external contributor-assistant action is pinned by full SHA. Android signing secrets are injected only into the dedicated, guarded signing step.

Disposition: CI-PERMISSIONS-001 is closed as **not substantiated** on current fork/main, with a residual supply-chain review of the pinned CLA action. The GitHub Actions API reports zero runs for branch main at the time of this check; no tests/builds have been verified.

### New finding: CLA check does not paginate pull-request commits

Reviewed the pinned external action used by the upstream v0.2.14 `.github/workflows/terms.yml`:

- Action: `contributor-assistant/github-action`
- Pinned commit: `ca4a40a7d1004f18d9960b404b97e5f30a505a08`
- Executed artifact: `dist/index.js`, blob `00fffc311fbc3026bda4126528fa92f39264adf6`
- Its GraphQL query requests `commits(first: 100, after: $cursor)`, requests `pageInfo.endCursor/hasNextPage`, but executes only one request with an empty cursor and never follows the cursor.
- The signed-off job separately uses `gh api --paginate` for DCO trailers, but that does not repair the CLA contributor list.

Finding **CI-CLA-PAGINATION-001**: a contributor whose commits occur only after the first 100 in a PR can be omitted from the CLA check. This is a contributor-policy enforcement gap, not an application runtime vulnerability. It applies to the exact v0.2.14 source tag and current fork/main because the terms workflow file is identical.

Recommended remediation: replace or wrap the action with a paginated commit enumeration, fail closed if `hasNextPage` remains true and all pages have not been processed, and test a PR with more than 100 commits and an unsigned contributor on a later page. No workflow patch was made in this pass.

### CI token-permission comparison: upstream v0.2.14 vs fork/main

A prior register entry was refined after fetching the exact upstream workflow files:

- Upstream v0.2.14 .github/workflows/ci.yml, mobile.yml, and build-app.yml contain no top-level permissions default. The upstream release.yml also has no top-level read-only default, though its publish job explicitly declares permissions: contents: write.
- Current fork/main ci.yml, mobile.yml, build-app.yml, and release.yml now declare top-level permissions: contents: read; the release publish job separately elevates to contents: write.

This narrows CI-PERMISSIONS-001 to an upstream v0.2.14 hardening gap that has been addressed in current fork/main. Effective token permissions still depend on GitHub settings and job-level declarations; source inspection alone does not prove a token was exploitable. Exact upstream blobs: ci.yml 4641afba034e88fb08ae830e68a191af9d1455cc; mobile.yml 675d25a2a0d4afce854fdec913800bf2b4790859; release.yml 9f637b9a99d5a1e3f0ff0fbb0d97eda29b591446; build-app.yml d642ed096d1355a5c22a2be1ceb0e537ecc98a3e. Current fork blobs: ci.yml b40aa75f92fcaf0108a19bf3dc47624b19610ea3; mobile.yml c9e50136ae7999eea3e2b6f749b67d223395da91; release.yml f399098fa2d73efc3749b2d8ad1815e9e9007f4e; build-app.yml 31cd35c31ef8c16b65111229f74f028de2cfd4b1.

Draft PR #2 was opened to request CI and later closed without merging; the connector did not report a workflow run or status check for its head commit. PR #1 likewise has no reported workflow run/status checks. Do not claim the workflows have executed.

### Workflow source-scope reconciliation and CLA enforcement finding (2026-12-24)

Exact upstream v0.2.14 workflow files were fetched from the tag and compared with fork/main:

- Upstream v0.2.14 `ci.yml` (blob `4641afba034e88fb08ae830e68a191af9d1455cc`), `mobile.yml` (`675d25a2a0d4afce854fdec913800bf2b4790859`), `build-app.yml` (`d642ed096d1355a5c22a2be1ceb0e537ecc98a3e`), and `release.yml` (`9f637b9a99d5a1e3f0ff0fbb0d97eda29b591446`) do not declare workflow-level read-only permissions. The models and nix workflows have job-level permissions; release grants contents: write to its publishing job. The terms workflow has top-level `permissions: {}` and job-specific scopes.
- Current fork/main now adds top-level `contents: read` to ci, mobile, build-app, models, nix, and release workflows; terms remains `permissions: {}`. Write scopes remain job-local. Therefore CI-PERMISSIONS-001 is an upstream v0.2.14 hardening gap, with fork/main workflow-level remediation; not an exploitable vulnerability demonstrated.
- The exact v0.2.14 terms workflow is blob `1f472af2bf9633b9a9891f5d31b0a50d2247cfcc`, identical to the fork/main workflow. It invokes contributor-assistant/github-action at pinned commit `ca4a40a7d1004f18d9960b404b97e5f30a505a08`. The executed `dist/index.js` blob `00fffc311fbc3026bda4126528fa92f39264adf6` fetches only `commits(first: 100)`, despite requesting `hasNextPage/endCursor`, and never paginates. The separate signed-off job paginates commits but checks only DCO trailers. This leaves CLA confirmations unchecked for contributors appearing only after page one. Recorded as CI-CLA-PAGINATION-001.

Fork/main now includes a preflight totalCount guard for the CLA action's 100-commit pagination limit. No workflow run verified it. Actions API returned zero runs for branch main at check time, so no CI or test result has been verified.

### Session checkpoint — extended review (2026-12-24 WIB)

Work completed in this pass:
1. Re-read the fork's MCP API guards and enumerated all seven `self.writable(...)` call sites: create, open, save, template instantiate, export output, preview-frame output, and cover output. Project open/save guards are present in fork/main. The project create name is normalized by `concat-host::projects::folder_name()`, which replaces path separators/control characters and trims leading/trailing dots/spaces; no simple name-based traversal bypass was identified.
2. Re-inspected the API root resolver. It canonicalizes the deepest existing ancestor and appends non-existing path components. The concurrent symlink/path-swap TOCTOU hypothesis remains open; no race test was run.
3. Re-inspected Android `ConcatApplication.mediaDir`: it creates the app-private media directory with `mkdirs()`, so the new temp-file helper has an existing parent directory under normal app operation. `copyToMediaDirectory` is called by the subtitle import path, whose caller deletes the temporary file in a finally block after captions import.
4. Audited all seven current fork workflow definitions and corrected CI-PERMISSIONS-001 scope: upstream v0.2.14 has no workflow-level read-only defaults in ci/mobile/build-app/release; current fork/main adds `contents: read` defaults to six workflows, with `terms.yml` remaining `permissions: {}`.
5. Audited the exact pinned CLA action commit and its compiled `dist/index.js`; confirmed CI-CLA-PAGINATION-001 (only first 100 PR commits are considered for CLA). This applies to the exact v0.2.14 tag and current fork/main because the terms workflow is identical.
6. Corrected the findings register's old statement that no production source code had changed; fork-side fixes are committed but untested.

**Verification state:** GitHub Actions API returned `total_count: 0` for `main` during this pass. No Rust/Gradle test, build, runtime reproduction, or GPU test has been run. All findings remain source-based unless explicitly noted. Upstream v0.2.14 is unchanged by fork commits.

**Next highest-value work:** resolve CLA pagination by replacing/wrapping the action with a fully paginated contributor enumeration and an integration test; run fork CI for Rust and Android changes; then continue MCP TOCTOU race design and shader control-flow remediation. Do not close findings before tests and source/runtime confirmation.
### Additional verification and documentation changes

- Reconciled CI-PERMISSIONS-001 against exact upstream v0.2.14 workflows and current fork/main. Upstream CI/mobile/build-app lacked top-level read-only permissions; current fork/main now has top-level contents: read and release publication scopes contents: write at the job that needs it.
- Added an Android JVM regression test for an InputStream close() failure after copy completion; the helper must delete only the new target. The earlier partial-copy test also confirms pre-existing media survives.
- Added an explicit plaintext/TLS warning to fork docs/MCP.md: TCP JSON-RPC does not encrypt the token or payload, and remote use should be through SSH/VPN rather than a directly exposed listener. Commit 2857c0b335028031a4e4453ca4c5b83c3a9abc8a.
- Opened draft PR #2 to request CI. The latest connector checks still report no workflow runs and no status checks for its head SHA. The PR is not merged; no tests have been verified.
### Android media-copy cancellation hardening (current fork/main)

The media-import helper now checks the calling coroutine's cancellation state between stream reads and once more before returning. If cancellation is observed after a partial file was created, the helper removes only that new target and rethrows the cancellation. A JVM test injects cancellation after the first partial chunk. Commits: bfcf3114dedddd706896b662c0231acce2264a25 (helper), a0f66350bef8bc7d64d67f810fd0216ed8f5a247 (ViewModel cancellation callback), c8bbf33b5f153ba900ca4bc240478659df55094 (test). Tests still not run. A cancellation that occurs after a completed copy has been returned to a caller but before a later import/replace operation commits remains part of the separate complete-file lifecycle review.
### Validation constraints and PR state (2026-12-24)

- Draft PR #2 is now closed (not merged); its branch has diverged from current main. PR URL: https://github.com/sabathuza/Concat-Audit-Fork/pull/2. PR #1 remains open as a draft, but neither PR has reported workflow runs/status checks.
- GitHub connector checks for PR head commit a4099022b0d53e71148d4e8c752c4cba1e8d93d0 returned no workflow runs and no combined status checks. PR #1 also has no reported workflow runs/status checks. This does not prove workflows are disabled; it only means no run evidence was available from the queried endpoints at this time.
- A local clone attempt was blocked because the execution environment could not resolve github.com. No local Cargo, Gradle, Kotlin, Android emulator or GPU test execution was possible in this pass.
- SHADER-LOOP-001 remains open: the fork now rejects constant-false and switch-local exits, but runtime-dependent conditional break and break_if expressions are still accepted without a static termination proof. Naga IR semantics confirm that a Break exits the innermost Loop or Switch, and break_if is evaluated after the continuing block; see the Naga IR reference cited in the audit discussion.
### Android manifest component exposure recheck

The full upstream v0.2.14 manifest was re-reviewed. MainActivity is the only exported component and has only MAIN/LAUNCHER; ExportService and FileProvider are non-exported. The manifest has no custom deep-link filter and no SMS, contacts, location, camera, or broad media-read permission. This remains a source-only positive control; merged manifest/runtime grants/APK binary were not inspected. Detailed note is in 01-FOLLOWUP-SOURCE-REVIEW.md.
### Shader constant-exit evaluation hardening (current fork/main)

The shader validator's boolean constant check was expanded beyond literal-only values. It now recursively follows named constants and evaluates logical negation, scalar equality/inequality, ordered scalar comparisons, and logical AND/OR when both operands are compile-time literals. New regression cases cover a `break` guarded by `1 == 2` and a named constant initialized by `1 == 2`. Commits: 34323892edfae790feca0589c1ce1be45a5abc65 (evaluator), c0d0c1f57d938656df08b0e179d6c9a8b0b1c374 (tests).

This narrows one static-constant bypass but does not resolve SHADER-LOOP-001. Runtime-dependent break conditions and dynamic break_if remain accepted without proof that they eventually become true. No shader tests/build/GPU execution was run; verify Naga 30 API compatibility and the shipped shader corpus in CI before relying on this change.
### CLA action pagination guard (current fork/main)

A CI governance issue was also hardened. The pinned contributor-assistant action reads only the first 100 commit edges although it requests pageInfo. The fork's terms.yml now queries the pull request's total commit count before invoking that action and fails closed if the count cannot be obtained or exceeds 100. This is a conservative guard, not full pagination; larger PRs must be reduced or manually reviewed. Commits: 4e9d52cecac4b2178d6bcc1c473cbca3f11376b2 and 3747607aff5415e7512357e1429a354f61d4f40b. No workflow execution verified the guard.
A follow-up shader regression case was added for `break if 1 == 2` in the loop continuing block, so the new constant evaluator is exercised through both ordinary `if` and `break_if` exit checks. Commit: 1db1604e87c6a9d9d86720bba8fb2c33ebf4e374. Still unrun.
### Android Auto Backup data-scope finding (upstream v0.2.14)

The exact v0.2.14 base manifest omits allowBackup, fullBackupContent and dataExtractionRules; absent a merged-manifest override, Android defaults allowBackup to true. The merged manifest was not inspected. ConcatApplication.kt stores projects in getExternalFilesDir(null)/Concat (fallback filesDir/Concat) and picked media in filesDir/media. Android Auto Backup includes internal files and app-specific external files by default when the user has device backup enabled, subject to its documented 25 MB per-app quota. This may back up some project/media data to the user's Google account and transfer it to a new device. Recorded as ANDROID-BACKUP-001: privacy/retention policy decision, not evidence of unauthorized access or a runtime exfiltration vulnerability. Decide whether projects should back up and whether media/logs should be excluded. No runtime backup/restore test was run. Source blobs: manifest 8c6279c76ebd0d30c26fd400b10f7e0fcaeba757; ConcatApplication.kt 9d6c2fdc47ec40041d6054243407a29fdf63bad9. Android documentation: Auto Backup defaults and included directories.

### Android media adoption cleanup — expanded (current fork/main)

The complete-copy orphan gap is now addressed at the call sites, not by a blind media-directory sweep:

- Replace, cover-picture, import, overlay-import and subtitle-import now copy on IO, retain the created-file reference across the cancellable dispatcher handoff, and adopt on the caller's dispatcher. If cancellation discards the completed copy while returning from IO, the outer helper still has the file reference and removes it; action failure/cancellation is cleaned by the adoption wrapper.
- A newly copied file is deleted if the adoption operation fails or the coroutine is already cancelled before adoption.
- Successful imports are retained because the project now references the media; successful subtitle imports are deleted after parsing because captions are materialized into the project.
- Cleanup failures are attached as suppressed IOExceptions rather than silently ignored.
- JVM tests cover adoption failure, cancellation during adoption, and retention on success, in addition to partial stream/close failure and duplicate names. Dispatcher-handoff cleanup is source-reviewed but not directly exercised by a dedicated ViewModel test.

Commits: 8ead619c9e52d91d46248d01fa87584168bc521b (cleanup helper), 5dae74ffacbe363d22675a711096da5ad9949289 (call sites), 245eb9fb3203f15c1bfdb7eeebc6c74f2062b825 (tests). Follow-up cleanup error reporting is in the latest MediaImport helper commit.

The tests have not been run. This is a source-level fix only. It intentionally does not delete complete files after a successful project import, even if later timeline placement fails, because the project media bin already references them.
### Final regression additions in this pass

- MCP empty-root regression test now also calls the actual writable() boundary with a path outside the current directory and asserts refusal, rather than only asserting the normalized root vector. Commit: d26993bc4af5cf8bfb68436b6e717cd9fa613cf9.
- Shader constant-exit tests now cover `break if 1 == 2` as well as ordinary `if (1 == 2)` and a named constant comparison. Commit: 1db1604e87c6a9d9d86720bba8fb2c33ebf4e374.
- These tests are committed but not run. Latest verified docs commit: e5a9b3591c3540176a76a11619472dd85705475e. Latest source/docs fetches were verified against main; the GitHub Actions API still reported no runs/status for the latest main commit.

### Android Auto Backup review — exact release and fork

Revalidated the base manifest and storage paths for upstream tag v0.2.14 and current fork/main:

- The base manifest omits `android:allowBackup`, `android:fullBackupContent`, and `android:dataExtractionRules`; no backup-rule XML file exists at the standard `res/xml` paths inspected. The merged manifest was not built, so a library/flavor override remains possible.
- `ConcatApplication.projectsDir` uses `getExternalFilesDir(null)/Concat` (fallback `filesDir/Concat`); `mediaDir` uses `filesDir/media`.
- Android's official Auto Backup documentation states that `allowBackup` defaults to true and, by default, includes internal files and app-specific external files when device backup is enabled. The 25 MB per-app quota limits the amount, not the fact that these paths are in the default include set.
- Classification remains ANDROID-BACKUP-001: confirmed default-backup scope from source, but policy/retention decision rather than unauthorized access or app-controlled exfiltration. No runtime backup or restore was performed.

Official references:
- https://developer.android.com/identity/data/autobackup
- https://developer.android.com/identity/data/autobackup#EnableDisableBackup

No manifest change was made because whether user projects should be backed up is a product/privacy policy choice. A safer design would explicitly define cloud-backup and device-transfer rules separately, preserving user project backups only if intended while excluding transient imported media, logs, caches and credentials.

### Hub HTTPS-only construction hardening (current fork/main)

The current-main Hub bearer-token transport risk has a source-level mitigation committed:

- `Hub::new()` now accepts only HTTPS `CONCAT_HUB` overrides; HTTP, FTP and malformed/absent overrides fall back to the built-in HTTPS Hub.
- `Hub::at()`, which the unit-test TCP stand-in uses for loopback HTTP, is now compiled only under `cfg(test)`. Production callers cannot use that constructor to instantiate a plaintext Hub.
- Added unit coverage for HTTPS normalization and HTTP/FTP/malformed fallback.

Commits: 0f9bd49a4f740969b11563da660a955986c32d4d (implementation), f29e962b2b254b1c6093b971cc4cb6c9034e3423 (malformed URL test correction), 44e7780a8eeb4e9f1c98ed98a5b593c693b3fa4d (test-only constructor).

No Rust test/build execution has been performed. This finding concerns current fork/main only; exact v0.2.14 tag does not contain account.rs or packs.rs, so do not attribute it to that release.

### Windows updater package-name path containment (upstream v0.2.14 + fork/main)

A new cross-platform path review found that `updates.rs::package_from_manifest()` rejected empty names, dot-prefixed names, slash and backslash, but not colon. On Windows, a drive-relative path such as `D:package.exe` has a drive prefix despite containing no separator; joining it to the updates folder can escape that folder and write the partial/final package relative to the current directory on that drive. The manifest is fetched over trusted HTTPS, so this is not an unauthenticated network exploit; it is a path-containment weakness if release metadata is malicious or compromised, and a hardening gap against malformed release manifests.

Current fork/main now rejects colon in package file names and has a regression test using `D:evil.exe`. Commit: 00a0b94ed77477999aaadde46593f6eb916d8e79. No Rust test/build execution has been performed. The exact upstream v0.2.14 source still contains the old validation and remains affected until upstream applies the fix.

### Project lock-file symlink write outside project root (upstream v0.2.14 + fork/main)

A deeper review of the lock acquired by `Api::open()` found a second write-root bypass: `ProjectLock::acquire()` opened `concat.lock` with read/write/create, then truncated and wrote through the opened handle. If a project folder contained `concat.lock` as a symlink to a file outside the project, Unix `same_file()` followed the symlink and accepted the target as the named lock file. Opening the project could therefore truncate and overwrite the external target with lock metadata even though the project directory itself was inside an allowed write root. The exact upstream v0.2.14 lock.rs blob is the same as the fork's pre-fix source.

Fork/main fix: lock opening now uses `O_NOFOLLOW` on Unix and `FILE_FLAG_OPEN_REPARSE_POINT` plus reparse-point rejection on Windows. Added a Unix regression test that plants a lock symlink to an outside victim and asserts refusal plus unchanged victim bytes. Commit: 6b3984c990cc1b1c25fc25238648fd39bf8a63b6. No Rust tests/build have been run; Windows runtime behavior is source-reviewed only. This is a local malicious-project/file-system scenario, not a remote unauthenticated exploit.

### Opened-project snapshot symlink overwrite (upstream v0.2.14 + fork/main)

A second symlink write sink was found in the same project-open path. `Session::open()` copied the current document directly with `std::fs::copy(document, project.opened.concat)`. If a project supplied `project.opened.concat` as a symlink to an outside file, std::fs::copy followed the destination symlink and overwrote its target while opening a project inside the allowed root.

Fork/main now uses `projects::copy_whole()`: it streams the source into a unique sibling temporary created with `create_new`, flushes it, then renames the temporary over the destination directory entry. This replaces a symlink rather than following its target. A Unix Session::open regression test plants an outside-victim symlink and verifies the victim remains unchanged. Commits: 56075ab390df84e712108ed76a638e312ce5aa17 (safe copy helper), 504f2eefbdce0c9e57e09bc418077c24c3e22390 (call site), 2b73005ad4cae6af09def84ceee74f10713156ed / a771529560a10d625f1901cd6b92faa6879e154e (test). No Rust tests/build have been run.

### MCP ProjectOpen canonical-path adoption

The API now checks the caller-supplied path (so parent components remain refused), resolves it to its canonical filesystem path, checks that canonical path against configured write roots again, and uses only the canonical path for the session key, project metadata read, lock, and session. This prevents a stable in-root symlink alias from remaining as the path used by later write operations and ensures multiple aliases map to one session key. Added a Unix regression test opening an allowed project through an in-root symlink alias and asserting the canonical key/lock is used. Commits: 0baa7619aa33783241b5f25ec9299e3b32a0f43a (implementation), 40ecb1923dd12189f43a546ffdcd9627cb6ef531 (test). This reduces the static symlink-alias exposure but does not prove the concurrent path-component TOCTOU hypothesis resolved; a hostile local actor racing directory replacement remains untested.

### Template instantiation symlink write outside project root (upstream v0.2.14 + fork/main)

A further write sink was found in template creation. `ProjectInstantiate` checked only the selected location, then `projects::create()` accepted a pre-existing non-project destination folder. `templates::copy_assets()` used `create_dir_all(root/assets)` and `std::fs::copy()`; if that pre-existing folder contained `assets` as a symlink to an outside directory, copying a bundled asset followed the destination symlink and overwrote the matching outside file.

Fork/main remediation:
- `projects::create()` now refuses any pre-existing destination entry, not only an existing Concat project, and uses `create_dir()` for the project root after ensuring the parent exists.
- `templates::copy_assets()` creates the assets directory with `create_dir()` and creates each destination file with `create_new`, never opening an existing symlink destination.
- API project create and template instantiate canonicalize and re-check the selected location before writing/adopting.

Regression tests cover a pre-existing project folder with an assets symlink, a symlinked template-assets destination, and create through an in-root symlink alias. Commits: 042fd532701eff100bb50c15ccffff939e517063 (project root), 6cbea74f6c6dee57ee8102dc6945d4e6075e788e (asset copy), 38171178966fba7ed80a9a176525355f4f4b2ee5 and d183a99877ef71af0f4fb0575114f3402e3141c6 (tests), 9a8cd969982c135a265484807e82667feddaa145 (API canonical locations), 5755aca244a752cbe3d4060d9e3a3acc72b2489d (API test). No Rust tests/build have been run. Exact upstream v0.2.14 source remains affected.

### Template instantiation and project creation path canonicalization

The API now canonicalizes and re-checks the selected parent location before both ProjectCreate and ProjectInstantiate, then passes only the canonical parent to the host. This aligns their path handling with ProjectOpen and avoids keeping an in-root symlink alias in the returned session/lock path. The Unix API test verifies a project created through a symlink alias is actually stored and held under the canonical path. Commits: 9a8cd969982c135a265484807e82667feddaa145 and 5755aca244a752cbe3d4060d9e3a3acc72b2489d. No Rust tests/build have been run.

### Current fork: carried-effect directory symlink write/delete boundary

A further project-save sink exists in current fork/main's carried-effects feature (this file is absent from upstream v0.2.14, so do not attribute it to that release). `Session::write_save()` calls `carried::carry()`; it previously trusted `project/effects` and used `create_dir_all()`, `std::fs::copy()`, and package pruning beneath that path. If `effects` is a symlink to an outside directory, saving a project that references a loaded library/user effect can copy package files outside the project and can prune external package folders.

Fork fix: `carry()` now refuses a non-directory, symlink, or Windows reparse-point at the project effects root before either copying or pruning. `copy_package()` creates the effects/staging directories without following existing entries, copies only regular source files, and uses `create_new` for each destination. Added a Unix regression test with an outside package folder and an effects symlink; it asserts no package is copied or pruned and the symlink remains. Commits: d0e0a026403ef64d02eaebddc7130d3ff0a1e970 (implementation), 3348685ead64366a27887020164ee33a8138b05c (match correction). No Rust test/build run.

### Final validation constraints for this work batch

- Exact upstream v0.2.14 blobs were checked for the template asset destination issue, project lock, opened snapshot copy, and updater filename validation. `carried.rs` and `account.rs` are absent from that tag and findings in those files are current-fork-only.
- The template asset copier now also skips symlinked source files; the template poster is skipped unless its directory entry is a regular file. This avoids importing arbitrary outside file contents through a template asset/poster symlink.
- The local execution container has no `rustc`, `cargo`, `rustfmt`, or Gradle executable. A GitHub clone attempt failed because the environment could not resolve github.com.
- GitHub reports no workflow runs and no combined status checks for the latest main commit `6eb53f76d571893ad3afb9da94b3c5bba4f7b7e8`. PR #3 remains draft and reports mergeable=false; no CI result is available. Do not merge it as a validation signal.
- All source fixes in this batch are committed to main and their files were re-fetched to verify the resulting blobs. They remain **unverified by build/runtime tests**.
### Model download partial symlink hardening (2026-12-24)

A new source review found that models::download() in upstream v0.2.14 read the `.part` file size through std::fs::metadata(), then reopened the path with append or File::create. Both write modes follow a final-component symlink. A planted `model.part` symlink could therefore cause a later model or updater download to overwrite its target outside the intended folder. This requires local write access to the app's private data directory; it is not a remote unauthenticated issue.

Current fork/main remediation: `models::attempt()` now opens the partial once through `open_partial()`, uses O_NOFOLLOW on Unix and OPEN_REPARSE_POINT plus reparse-point rejection on Windows, rejects non-regular files, derives the resume size from the open handle, and retains the handle for the transfer. Added a Unix regression test that verifies a symlink target is unchanged. Commits: 17837e993281a505024ad0bcdda42add544563d3 (implementation), 625197ff8d87a847dcf31d0c9c20fab7e1cb47bd (test). No Cargo build/test was run; Windows behavior is source-reviewed only. This closes the static pre-existing symlink case, but concurrent path replacement between download completion, digest verification and final rename remains a local TOCTOU item for separate review.

### Project lock hard-link protection (current fork/main)

The lock-file guard was extended beyond symlinks/reparse points: a project can also contain a hard link named `concat.lock` to another file on the same volume. Since hard links are regular files, `O_NOFOLLOW` alone does not prevent truncation of the shared inode. The lock opener now rejects link counts greater than one on Unix and Windows before `set_len(0)` or any write. Windows obtains the count through stable `GetFileInformationByHandle` rather than the nightly-only `MetadataExt::number_of_links` API. A Unix regression test creates a hard link to an outside victim and verifies lock acquisition fails and victim bytes remain unchanged. Commits: 5e099386de2e5ee46b457ed84533c2450866872b (initial check), a6e8da0c25c7f5e391cafa9ae789661111661207 (stable Win32 implementation). No tests/build run.
### Model/updater partial symlink mitigation and validation status (2026-12-24, WIB)

Current fork/main now contains a source-level mitigation for MODEL-PARTIAL-SYMLINK-001. The helper opens the partial once, refuses final-component symlinks/reparse points and non-regular files, and the transfer writes through the retained handle. A Unix regression test verifies the victim file remains unchanged when the partial path is a symlink. The exact upstream v0.2.14 source was fetched and confirmed to use metadata(partial) plus append/File::create(partial), which follows symlinks. Evidence is detailed in FINDINGS-REGISTER.md and 01-FOLLOWUP-SOURCE-REVIEW.md. Commits: 17837e993281a505024ad0bcdda42add544563d3 and 625197ff8d87a847dcf31d0c9c20fab7e1cb47bd.

A clean draft PR #4 is open for CI validation: https://github.com/sabathuza/Concat-Audit-Fork/pull/4. Its branch contains only docs/security-audit/CI-VALIDATION-HANDOFF.md; all application hardening is on the base branch main. GitHub connector queries for push run on main head c09baf1374fa5ee4d2c63a4fa5d374d21b502515 and pull_request run on PR #4 head 41213c562282a8d08f810422fd277e37cf35af0b returned no workflow runs and no combined status checks. The workflow files do declare pull_request triggers; absence of results is not proof that Actions are disabled.

The audit runtime still cannot clone from github.com because DNS resolution fails. Therefore Cargo fmt/check/test, Clippy, Android Gradle unit tests, emulator smoke tests, and GPU runtime tests have not been run. Do not report any patch as tested or resolved until actual CI/local execution evidence exists. Remaining technical work: inspect download verify/rename pathname TOCTOU; replace SHADER-LOOP-001's syntactic/dynamic exit heuristic with a defensible bounded-loop policy; continue exact-tag v0.2.14 review independently of fork/main.
### Model download hard-link follow-up (2026-12-24)

A follow-up threat-model check found that O_NOFOLLOW does not stop a hard link: the `.part` path can be a regular file with link count greater than one, and writes through it mutate the shared inode. The model downloader now rejects `nlink > 1` on Unix and uses stable Win32 GetFileInformationByHandle to reject nNumberOfLinks > 1 on Windows, before any download bytes are written. A Unix regression test creates a hard link to an outside victim and confirms the downloader's open helper refuses it and victim bytes remain unchanged. Commits: 6eb53f76d571893ad3afb9da94b3c5bba4f7b7e8 (implementation), 88b300e455c0b43d0ffdf48d716cedda5e2068c1 and 950aedc02755aed8142096e8238d8713512922df (test). Tests remain unrun; Windows path is source-reviewed only. This is the same local private-data-directory threat boundary as the symlink variant, not a remote issue.
### Active CI handoff PR (2026-12-24)

PR #6 is the current clean draft handoff for CI: https://github.com/sabathuza/Concat-Audit-Fork/pull/6. It adds only docs/security-audit/CI-VALIDATION-HANDOFF.md and targets the main branch containing the source changes. PR #5 was closed as superseded when main advanced; no application code was reverted. PR #6 was confirmed open and mergeable at the last check. GitHub returned no workflow runs for its pull_request head and no push runs/statuses for the main head. The repository's ci.yml declares pull_request, but no actual CI evidence is available yet.


### User-model adoption symlink hardening (2026-12-24, WIB)

A new targeted review found that `models::adopt()` still used a predictable `.chosen` sibling with `File::create()`, which follows a pre-existing symlink and can overwrite its target when a user adopts a model from disk. Current fork/main now reserves a unique same-directory temporary with `OpenOptions::create_new(true)` and writes through the returned handle. A Unix regression test plants a symlink at the old predictable path and checks that the outside victim is unchanged and the adopted model bytes are correct. Implementation and test are in commit `f5acf8a0627034460f941ff7bcd4b6065f07eb7d`. Tests/build not run; Windows behavior source-reviewed only. Finding ID: `MODEL-ADOPT-SYMLINK-001`. This is a local private-data-directory issue, not a remote unauthenticated vulnerability.

### Additional model publication race retained open

The streamed partial is opened safely, but completion still hashes the pathname in `verify()` and later publishes/renames that pathname. A concurrent local actor with write access to the private data directory could potentially replace the entry between write, verification and rename. This remains a **hypothesis requiring a race reproduction or handle-relative publication design**, not a confirmed finding. Do not mark it resolved by the no-follow open helper.

### Work performed in this continuation

- Re-fetched current fork/main source for `models.rs`, `updates.rs`, `projects.rs`, `lock.rs`, `carried.rs`, and `concat-effects/src/shader.rs`.
- Confirmed the model adoption temporary was a distinct symlink-sensitive sink and committed a source fix plus Unix regression test.
- Reconfirmed shader loop analysis intentionally accepts dynamic conditions as possible exits; it is not a termination proof. Dynamic conditional breaks remain open.
- Reconfirmed current CI workflow declares `push: branches: [main]`, `pull_request`, and `workflow_dispatch`, but prior GitHub Actions queries returned no runs. No test outcome inferred.
- No Rust, Android Gradle, emulator, GPU, or exploit tests were executed in this environment.
- Next queue: inspect all model adoption/download temp sinks, audit `download_package()` caller trust and path validation, design a safe file-identity publication boundary, and continue exact upstream v0.2.14 source review independently from fork/main.


### AppImage updater staging symlink hardening (2026-12-24 15:44 WIB)

A targeted review of the exact upstream v0.2.14 `updates.rs` found that `replace_appimage()` wrote with `std::fs::copy` to a predictable `APPIMAGE + ".new"` path. A pre-planted symlink at that path could redirect the update write outside the AppImage directory. Upstream blob: `d1cb69c72df29c32c7d7a68eea3b641880bf1633`. Current fork source was patched in commits `a118091de264b4609b79fd6539ec36ed6a27c63c` and `4f465ca5f4ef92a480b94682abd6d45a39949cbb`: unique sibling reservation with `create_new(true)`, handle-based copy, sync, executable mode, and rename publication. A Unix regression test covers the old `.new` symlink and an outside victim. Current `updates.rs` blob: `4e3ffbb06d3ae54f3bbf1a087282746cf007de55`. Finding ID: `UPDATE-APPIMAGE-SYMLINK-001`. Test/build/runtime status: **not run**; source patch only. Threat boundary is local write access to the AppImage directory plus a user-triggered update, not remote unauthenticated.

### Work performed in this continuation

- Re-fetched the fork's `updates.rs` and exact upstream v0.2.14 version; confirmed the vulnerable predictable staging path exists in both.
- Patched AppImage staging and added a Unix regression test; committed and verified the source blob.
- Updated the findings register and detailed source review with scope, evidence SHAs, patch commits, and unverified test status.
- Earlier open items remain: model/updater verify-then-rename TOCTOU hypothesis, shader dynamic-loop termination heuristic, and runtime/CI execution gaps.
- Next queue: review remaining update install paths (macOS bundle staging and package download folder), inspect caller validation for public `Package` construction, continue exact upstream v0.2.14 file-write sink review, and run CI/tests when a functioning Rust/Android toolchain is available.


### AppImage staging follow-up (2026-12-24 15:44 WIB)

Final source adjustment committed as `4457776bbe2b18a6a795412178d532e2ab572a8c`: the exclusive temporary is created with Unix mode `0700` while incomplete, and the test/code formatting was normalized. Final fork `updates.rs` blob: `aff37ea1ecf9cc377b5f6f4e58e78702ad6ff0aa`. GitHub reports zero push workflow runs for source commit `4f465ca5f4ef92a480b94682abd6d45a39949cbb`; the latest source-only permission adjustment is likewise not runtime evidence. All related tests remain unexecuted.


### Updater directory symlink cleanup guard (2026-12-24 15:47 WIB)

A new source-level issue was confirmed in upstream v0.2.14 `download_package()`: `create_dir_all(folder)` follows a symlinked `updates` directory, after which the updater enumerates that target and removes stale entries. A planted directory symlink could therefore redirect cleanup to another local directory. Upstream blob: `d1cb69c72df29c32c7d7a68eea3b641880bf1633`.

Fork patch: `ensure_update_folder()` rejects a symlink/non-directory final component and Windows reparse points before cleanup. Unix regression test plants an updates-folder symlink and verifies the outside sentinel is unchanged. Source commits: `033bb7bd3fa0ea2b24e9d5127c91b4215e390262`, `bba844e2499e77b2f7605555777c1eabf4a2b5b9`. Current source blob: `9dd44a3831968f0413fdb881bec88965a08e1d0c`. Tests/build/runtime not run. Remaining limitation: validation and subsequent path-based operations are not atomic against a concurrent local directory swap.

### Work performed in this continuation

- Re-fetched exact upstream v0.2.14 and current fork updater source; confirmed the cleanup pattern in upstream and fork before patch.
- Added final-component symlink/reparse-point rejection before stale-file enumeration and added a Unix regression test.
- Updated the findings register and follow-up source review with scope, impact, exact blobs, patch commits, and race limitation.
- macOS `swap_bundle()` was inspected. The current static review did not establish that its `ditto` destination handling follows a planted destination symlink; do not promote it to a confirmed finding without a platform reproduction or stronger primary evidence.
- Remaining queue: inspect package download/hash publication TOCTOU, trace updater UI call sites and data-folder lifecycle, review macOS mountpoint handling, and continue the wider v0.2.14 write-sink inventory. Runtime tests remain blocked by the missing Rust/Gradle toolchain and absent Actions runs.


### Model/update verify-then-publish TOCTOU review (2026-12-24 15:47 WIB)

A follow-up trace confirms the exact sequence: model download writes through a retained checked handle, then `models::verify()` reopens the partial pathname; updater `download_package()` verifies that pathname and then renames it; settings `install_version()` passes the returned path to `updates::install()`. A concurrent local writer may race the verify-to-rename or return-to-install boundary. This remains a **hypothesis**, not a confirmed finding: no race reproduction, no proof of exploitability, and the actor must write the private staging directory. Do not call the path race fixed by static symlink checks. Review source: `models.rs` blob `3e9ab682d5f26757572b8b5516d9684163abf3fe`, `updates.rs` blob `9dd44a3831968f0413fdb881bec88965a08e1d0c`, settings caller blob `117bbf0c90128dd84db867b11b23cedd54b88870`.

### macOS updater review

Inspected `replace_from_dmg()` and `swap_bundle()`. The mountpoint is a predictable path under the system temp directory (`concat-update-{pid}`); the code does not itself create or validate that mountpoint before passing it to `hdiutil attach -mountpoint`. Apple's/man-page documentation describes `-mountpoint` as selecting the volume mount location, but does not establish in the inspected evidence whether a pre-planted symlink is followed or safely rejected. Therefore this is retained as an open review question, not a confirmed finding. Also inspected `ditto` destination behavior; the available man-page text says it does not follow links while traversing destination hierarchies and overwrites destination symlinks, so no symlink overwrite finding is asserted without a macOS reproduction. Primary references consulted: hdiutil manual (<https://keith.github.io/xcode-man-pages/hdiutil.1.html>) and ditto manual (<https://keith.github.io/xcode-man-pages/ditto.1.html>).

### UI call-site trace

`src/crates/concat/src/panes/settings.rs` shows `install_version()` is the UI worker flow: fetch manifest package, download/verify it, then immediately call `updates::install()`. This confirms the updater is invoked from the user's version-install action; it does not expose a separate remote caller or establish a remote attacker path.


### Final updater source verification (2026-12-24 15:47 WIB)

After documentation updates, `updates.rs` received formatting-only commit `39610bf6c256f722a0fadc5994ce52f87a40f5c4`; final source blob is `cd77f5e4c8ea7ec3d79bc476f192e49703a0ae85`. Re-fetched source confirms the update-directory guard, Windows reparse-point check, and Unix regression test remain present. Re-fetched findings register and follow-up review confirm both updater findings and the verify/publish TOCTOU hypothesis are recorded. GitHub Actions returned zero push workflow runs for the directory-guard commit and final formatting commit. Tests remain unexecuted.

### Template save symlink finding and source patch (2026-12-24 16:05 WIB)

- **New confirmed finding:** `TEMPLATE-SAVE-SYMLINK-001`. Upstream v0.2.14 `templates.rs` blob `c981f9538a191b97034639aa67edc791b018ebf9` used `Path::exists()` on the manifest and then `create_dir_all(root/assets)`. A pre-existing symlink at the bundle root, or a dangling manifest symlink inside a pre-existing bundle folder, bypasses the collision check; subsequent writes/copies can be redirected outside the template library. Local config-directory write access and a user-triggered template save are required; no remote vector is asserted.
- **Fork patch:** `5a7b4187fbd5b8cb0299bad9460072585c0442d6` exposes the whole-file write helper; `f166d9dc82ea5c5da131b91660dbdff1cbb3b10a` reserves the bundle root using `create_dir()`, uses safe whole-file manifest/poster writes and safe asset copies, and adds two Unix regression tests. Verified blobs: `projects.rs` `c1208ad200c4cf9bcd5f7c4f04abcf21d1386c35`; `templates.rs` `5ffa12b551ee332496ae65c36ae0fff92b542a7e`.
- **Validation:** GitHub source re-fetch confirms the edits and tests are present. Rust tests, formatting, builds, Android tests, and runtime exploit reproductions have not run. Static patch review only. Root replacement by a concurrent local actor after exclusive creation is not claimed race-proof.
- **Earlier unresolved items:** model/update verify-then-publish TOCTOU remains hypothesis; macOS DMG mountpoint behavior remains unconfirmed. Continue broader filesystem sink audit.
- **Progress:** audit remains in progress; this checkpoint records one additional source-confirmed issue and two patch commits. Status `K:M-N-O-Q-Z`.
### Fork pack metadata symlink finding and patch (2026-12-24 16:05 WIB)

- **New confirmed fork-local finding:** `PACKS-METADATA-SYMLINK-001`. The fork's `packs.rs` used `File::create()` in `write_whole()` for `effects.json` (`Kept::write`) and `trials` (`Trials::save`). A pre-planted final-component symlink can redirect and truncate another app-writable file when sync/save runs. This is local and user/app-operation dependent, not remote unauthenticated, and is not attributed to the upstream v0.2.14 tag.
- **Patch:** `e131071bcf6f9ae939e03e2576c037322da1f9bc` replaces the sink with `projects::write_bytes_whole()` (exclusive temp + rename) and adds Unix regression test `pack_metadata_write_replaces_a_symlink_without_following_it`. Verified blob `packs.rs`: `1f8cc3c92527673ae8e36b5ef2246f5f9e198897`.
- **Validation:** source re-fetched and patch/test presence verified. Rust tests, format, build, and runtime reproduction remain unexecuted. This patch covers final-component symlink replacement, not parent-directory symlink confinement or concurrent directory replacement.
- **Prior batch:** template-save symlink finding `TEMPLATE-SAVE-SYMLINK-001` patched in `5a7b4187fbd5b8cb0299bad9460072585c0442d6` and `f166d9dc82ea5c5da131b91660dbdff1cbb3b10a`; model/update verify-then-publish remains a hypothesis; macOS mountpoint remains unconfirmed.
- **Status:** audit in progress `K:M-N-O-Q-Z`; continue filesystem sink and parent-directory review.
### Fork pack effects-directory symlink finding and patch (2026-12-24 16:05 WIB)

- **New confirmed fork-local finding:** `PACKS-DIR-SYMLINK-001`. Pack sync used `root/effects` without verifying it was a real directory. Package replacement and stale-package cleanup call `remove_dir_all(folder.join(id))`; if `effects` is a symlink, those child paths can resolve into an external directory and recursively delete an external package-named directory during sync. Local symlink-planting access and a relevant sync are required; no remote unauthenticated claim.
- **Patch:** `f89f7abff8241cbf7f47ba92c58248f0c4e40902` validates `effects` and `staging` via `ensure_pack_directory()` before package state/mutations, rejecting final-component symlinks, non-directories and Windows reparse points. Unix regression test `pack_sync_refuses_a_symlinked_effects_directory` checks an outside sentinel. Verified `packs.rs` blob `14a7101eaa5cbc0451f2c226d151c2057f6badfa`.
- **Validation:** source re-fetched and code/test presence verified. Rust tests/build/format/runtime reproduction remain unexecuted. Parent-directory symlinks and concurrent replacement after validation remain limitations.
- **Status:** audit remains in progress `K:M-N-O-Q-Z`; continue inventory of pack directory roots, project/template filesystem operations, and upstream/fork divergence.
### Post-patch verification (2026-12-24 16:07 WIB)

- Re-fetched current `packs.rs`: blob `14a7101eaa5cbc0451f2c226d151c2057f6badfa`; confirmed the `effects`/`staging` guard, safe whole-file writer delegation, and both Unix regression test definitions are present.
- Re-fetched findings register and review; confirmed all three new IDs (`TEMPLATE-SAVE-SYMLINK-001`, `PACKS-METADATA-SYMLINK-001`, `PACKS-DIR-SYMLINK-001`) are recorded. Review headings now carry the same IDs (documentation commit `c4a8053bc78289370a775b9db0676234e6353878`).
- GitHub Actions query for push runs on source commit `f89f7abff8241cbf7f47ba92c58248f0c4e40902` returned zero runs. This is not a test pass. No Rust toolchain/runtime validation has occurred.
- Audit continues; status `K:M-N-O-Q-Z`.
### Clear Cache symlink finding and patch (2026-12-24 16:12 WIB)

- **New confirmed finding:** `PROJECT-CACHE-SYMLINK-001`, present in upstream v0.2.14 and fork before patch. Upstream `projects.rs` blob `5c8776fee33893a9206959943b00dc7eca7fd343` checked `cache_dir.exists()` and then swept it. A symlinked `cache` root is followed by `read_dir`; `sweep_dir` recursively deletes unreferenced files and empty directories in the target, potentially outside the project. Requires local project-directory write access and a user/app-triggered Clear Cache operation; not remote unauthenticated.
- **Fork patch:** `7a2cd7a878bfa8e377f69ce3dff897bb54e09f91`. `clear_cache()` now checks `symlink_metadata`, refuses symlink/non-directory roots and Windows reparse points, and adds Unix regression test `clear_cache_refuses_a_cache_directory_symlink`. Verified fork blob `projects.rs`: `8c1a0d90a7dcbfee1b5658cde276211dc0dba30c`.
- **Validation:** exact upstream v0.2.14 file fetched and confirmed; fork source re-fetched after patch. Test/build/runtime reproduction not run. Guard is final-component only; concurrent replacement and parent-directory symlinks remain open.
- **Earlier findings in this session:** template save symlink, pack metadata symlink, pack effects-directory symlink; patches committed and tests source-added but unexecuted.
- **Status:** audit in progress `K:M-N-O-Q-Z`.
### Legacy data migration symlink finding and patch (2026-12-24 16:12 WIB)

- **New confirmed finding:** `DATA-MIGRATION-SYMLINK-001`, present in upstream v0.2.14 and fork before patch. Upstream `dirs.rs` blob `17ab10fba7e1924c51ab014f7edca0840a4c2eb0` used `old.is_dir()` and `!new.exists()` before renaming legacy data children. `is_dir()` follows symlinks/junctions, so a planted legacy child symlink can be moved into the new app data tree and later treated as writable app storage. Windows `AppDirs::locate()` invokes this migration. Local write access to old app-data and a Windows migration event are required; no remote vector.
- **Patch:** `e5cbbc6938fb9db0cc7cf09b879d23fa0de5352c` adds `is_real_directory()` using `symlink_metadata`, rejects symlinks/non-directories and Windows reparse points, and treats dangling destination links as occupied. Unix regression test `migration_does_not_adopt_a_symlinked_data_folder` checks the outside sentinel. Verified fork blob `dirs.rs`: `17a852d50cf480f1550827089da3d591a590a0ce`.
- **Validation:** exact upstream v0.2.14 `dirs.rs` fetched and confirmed. Fork patch and test presence verified by source fetch. Test/build/runtime reproduction not run. Concurrent replacement and parent-root trust remain limitations.
- **Other current-session findings:** `PROJECT-CACHE-SYMLINK-001` patched in `7a2cd7a878bfa8e377f69ce3dff897bb54e09f91`; template and pack symlink findings are also recorded and patched at source level.
- **Status:** audit in progress `K:M-N-O-Q-Z`.
### Post-patch verification — Clear Cache and legacy migration (2026-12-24 16:12 WIB)

- Re-fetched fork `projects.rs` blob `8c1a0d90a7dcbfee1b5658cde276211dc0dba30c`; confirmed the cache-root `symlink_metadata`/Windows reparse guard and Unix regression test are present.
- Re-fetched fork `dirs.rs` blob `17a852d50cf480f1550827089da3d591a590a0ce`; confirmed `is_real_directory()` and the Unix migration regression test are present.
- Re-fetched findings register/review; both `PROJECT-CACHE-SYMLINK-001` and `DATA-MIGRATION-SYMLINK-001` are recorded. Exact upstream v0.2.14 source blobs were independently fetched and checked: projects.rs `5c8776fee33893a9206959943b00dc7eca7fd343`; dirs.rs `17ab10fba7e1924c51ab014f7edca0840a4c2eb0`.
- GitHub Actions push-run queries returned zero runs for source commits `7a2cd7a878bfa8e377f69ce3dff897bb54e09f91` and `e5cbbc6938fb9db0cc7cf09b879d23fa0de5352c`. No test/build/runtime result is available.
- Audit remains in progress `K:M-N-O-Q-Z`; continue review of all filesystem roots and callsites.
### Media cache and sign-in token symlink audit batch (2026-12-24 17:25 WIB)

- **New confirmed fork-local finding:** `MEDIA-CACHE-SYMLINK-001`. Before patch, `media.rs::artwork_file()` did not validate `project/cache`; `peaks()` and `write_artwork()` followed the cache parent and wrote cache content through it. A planted `project/cache` symlink could redirect artwork/waveform writes outside the project during a user/app operation. Patch `68acba1d71ddb407dd2590a964224e38d6380a08` adds final cache-root `symlink_metadata()` checks (including Windows reparse points), creates the directory non-recursively, and uses `projects::write_bytes_whole()` for cache writes. Test commit `8c3cf5cc61d781ad6c5f0d33cbaf19dbd46b4779` adds Unix sentinel regression test. Current `media.rs` blob `d78c1659395154fda11f5d516f87bfbb948f7637`.
- **New confirmed fork-local finding:** `ACCOUNT-TOKEN-SYMLINK-001`. Before patch, `account.rs::write_private()` used `OpenOptions::create(true).truncate(true)` on the token path, following a pre-existing symlink and writing the bearer token into its target. Patch helper commit `9c51975b7db48a04561aeaa917bdfae7e1f2812c` adds atomic private-file replacement with Unix `0600` permissions before secret bytes are written; account patch/test commit `a629915d52f47585d173b87a0767beb7a14bff40` adds Unix symlink regression test. Current blobs: `projects.rs` `363bd548377acb29367d1995acdc4599b2998dde`; `account.rs` `4523b15e9b2e5cc3712926d77c4298a61f1fb878`.
- **Scope:** both findings are classified fork-local in this batch. Exact upstream v0.2.14 parity for `media.rs` and `account.rs` has not been established; do not attribute them to upstream yet. Both require local filesystem write access to the respective project/config directory and a normal user/app operation, not remote unauthenticated access.
- **Validation:** GitHub source and regression-test definitions were re-fetched. GitHub Actions push-run queries returned zero runs for helper/account/test commits checked; no Rust tests, formatting, build, or runtime reproduction were executed. Do not interpret zero Actions runs as a pass.
- **Limitations / next:** guards validate final path components but are not descriptor-relative and do not eliminate concurrent replacement after checks or symlinked parent components. Continue exact v0.2.14 comparison and audit remaining filesystem write/delete sinks, voice-library roots, export destinations, and worker/package paths.
- **Status:** audit in progress `K:M-N-O-Q-Z`; checkpoint time 2026-12-24 17:25 WIB.

### MEDIA-CACHE-SYMLINK-001 follow-up — poster cache sink included (2026-12-24 17:27 WIB)

A further sink in the same cache root was found during the post-patch grep: `poster_frame()` previously wrote `cache/poster.jpg` after `create_dir_all()` using `std::fs::write`, independently of `artwork_file()`. Commit `d042ca9d9474fe4bc7d7486fdeae16cba4d1ffc3` now obtains the poster destination through `artwork_file(project, "poster.jpg")` and publishes bytes through `projects::write_bytes_whole()`. Current `media.rs` blob: `0cba8fe8f1f568278bb283c576d6518c4d305c19`. Re-fetched source confirms the poster path uses the guard and safe writer. Push workflow query returned zero runs; tests/build remain unexecuted. The prior Unix regression test covers the shared artwork-root validation helper, but there is no isolated poster-frame symlink test yet.

### MEDIA-CACHE-SYMLINK-001 regression coverage extension (2026-12-24 17:29 WIB)

Commit `80175029772452531ae6de4f2f4ed802659218df` extends `artwork_cache_refuses_a_symlinked_cache_directory` to assert `poster_frame()` also refuses the planted cache symlink before attempting poster extraction. Current `media.rs` blob: `dc13383d8fb26692e66e59eac9cd0509e75034e5`. Re-fetched source confirms the assertion and guarded poster destination; push workflow query returned zero runs. This remains source-level test coverage only; it has not been executed.

### Voice library symlink audit batch (2026-12-24 17:42 WIB)

- **New confirmed finding in upstream v0.2.14 and fork:** `VOICE-LIBRARY-SYMLINK-001`. Upstream exact tag blob `039d4b3099528acd99e44ec59c03498c6e8b0d6d` is identical to the fork's pre-patch `voices.rs` blob. A symlinked `<data>/voices` root redirected voice save writes outside the intended library; listing followed that root, and deleting a listed voice recursively removed the external child folder. Local write access to the app data directory and a voice operation are required; not remote unauthenticated.
- **Fork remediation:** `4fe058ffca6f12c313980692fa9a178ac47571a0` validates the voice root and child directories, including Windows reparse points, and reserves staging exclusively with `create_dir()`. Regression coverage was added/refined in `a18df79e21b0c08002b6f33331ffb6199150ac4a` and `87e5242fda848fce8248e79df29423cd316c1921`; a time-sensitive test was removed in `55ace087718fbfe7c2287c4b6f0e05b4912bf38b`. Current `voices.rs` blob: `84b19896a7fee323788d5e48b81d375d59f42592`.
- **Validation:** source and test definitions re-fetched; push workflow queries returned zero runs for patch/test commits checked. No Rust test, format, build or runtime reproduction executed.
- **Limitations / next:** final-component path validation only; parent data-directory symlink and concurrent replacement remain open. Continue with the user's audio library (`sounds.rs`), downloaded sound cache, and other library write/delete roots.
- **Status:** audit in progress `K:M-N-O-Q-Z`; checkpoint time 2026-12-24 17:42 WIB.

### User audio library symlink audit batch (2026-12-24 17:51 WIB)

- **New confirmed upstream + fork finding:** `SOUND-LIBRARY-SYMLINK-001`. Upstream v0.2.14 exact blob `5758fd7fb2e8c0ed25800a5c068efee1bfa6aba4` matches the fork's pre-patch file. The audio library root was followed if symlinked; imports could write outside it. `free_name()` used `.exists()` and missed dangling symlinks before `std::fs::copy()`. Index persistence wrote a predictable `library.json.partial` with `std::fs::write()`, following a planted symlink and overwriting its target. Local app-data write access and normal import/index operation required; not remote unauthenticated.
- **Fork patch:** `5147a7586707736bf01b2e64275dc0544b61c46d` validates audio root and regular file entries, uses the shared exclusive-temp helper for index writes and `create_new()` for imports. Tests `af39874bddfe110420506e1670819e19d2cb0235` and `6442930492256fbb80be79a234954686a58bc9bc` cover root symlink, dangling destination symlink and planted index-partial symlink; `8c31681f60042804d09ab0afc6909d83ba58c12f` adds the needed write trait import. Current `sounds.rs` blob `91dee31e6d70c04d8eccf683254fd06520ffd687`.
- **Validation:** source/test definitions re-fetched; push workflow queries returned zero runs for commits checked. No Rust tests, build, format or runtime reproduction executed.
- **Next:** audit downloaded Concat sound cache `<data>/sounds`, especially manifest cache, verified download cache hits, partial paths and root symlink handling. Then inspect remaining user-library roots and exports.
- **Status:** audit in progress `K:M-N-O-Q-Z`; checkpoint time 2026-12-24 17:51 WIB.

### Downloaded Concat sound cache symlink audit batch (2026-12-24 18:05 WIB)

- **New confirmed upstream + fork finding:** `SOUND-CACHE-SYMLINK-001`. Upstream v0.2.14 `sounds.rs` blob `5758fd7fb2e8c0ed25800a5c068efee1bfa6aba4` matches fork pre-patch source. `fetch_catalogue()` wrote manifest through a potentially symlinked cache root/manifest; `cached_catalogue()` read through it. `fetch_sound()` accepted `target.is_file()` cache hits without SHA-256 verification, following symlinked entries and returning arbitrary local file content as an official sound. Local app-data write access and catalogue/download operation required; not remote unauthenticated.
- **Fork remediation:** `8240ded9d3551c11393199957f2f94c39ec16997` validates the cache root and safely writes the manifest; `d2a8b82706bf8a058b877485d1f4a3f700f9cd1f` adds Unix root/manifest symlink tests; `42c53697675bd830ba57ae929f1c49c95ca213ea` verifies cached file digests and removes symlink cache entries without following them, with a regression test. Cleanup commit `23de05b350313f12518afc3bd187e990ac2c6b65`. Current `sounds.rs` blob `1f543aea5937e56477bc06dd94597eb2f6e64383`.
- **Validation:** source and test definitions re-fetched; push workflow queries returned zero runs for commits checked. No Rust tests, build, format or runtime reproduction executed.
- **Limitations / next:** cache validation is path-based; digest verification reopens the path, so a concurrent replacement race is not eliminated. Parent data-directory components remain outside this guard. Continue audit of remaining audio-library entrypoints, voices caller paths, export destinations and remaining filesystem sinks.
- **Status:** audit in progress `K:M-N-O-Q-Z`; checkpoint time 2026-12-24 18:05 WIB.

### VOICE-LIBRARY-SYMLINK-001 follow-up — reject linked voice metadata, samples and pictures (2026-12-24 18:17 WIB)

A second-order read path was found inside otherwise real voice folders: `list()` previously read `voice.json` through a symlink, accepted `sample.wav` via `is_file()` (which follows symlinks), and exposed picture paths without checking their file type. This could make the voice shelf read external metadata/audio/picture files. Commit `4301d38d806934b77ae4ab9e2b3f42e676e9d56a` now requires `voice.json` and `sample.wav` to be regular non-symlink files, checks that the metadata ID matches the child folder name, and omits linked/non-plain picture paths; commit `fd84cde0ef6be41ae2d94d9828e396a91d4293e5` normalizes the folder-ID comparison. Unix regression test `voice_listing_never_reads_symlinked_metadata_sample_or_picture` covers linked manifest/sample rejection and linked picture omission. Current `voices.rs` blob: `65a82a41e72db02e46716979d38cb61afa8ca77f`. Source/test presence verified; tests/build/format/runtime not run. This extends `VOICE-LIBRARY-SYMLINK-001`; it is not a separate finding ID.

### SOUND-LIBRARY-SYMLINK-001 follow-up — preserve safe cleanup semantics (2026-12-24 18:24 WIB)

A review of the new exclusive-copy path found a cleanup edge case: if `create_new()` failed because the selected destination already existed, unconditional error cleanup could remove an entry the current operation had not created. Commit `27593ea49dc114fa427db98f1ce19d74c53f8f79` now removes a partial destination only after this operation successfully reserved it. The same commit preserves the documented behavior that deleting a sound whose copy is already missing still forgets it from the index; regression coverage was added in `803c574e85337e4acfda286cc42f7313fb35f884`. Current `sounds.rs` blob: `986153c22f4a6a6c8346ac1b35457f75109834ea`. Source/test definitions re-fetched; test execution unavailable. This is a correctness follow-up to `SOUND-LIBRARY-SYMLINK-001`, not a new security finding.


## Checkpoint — 2026-12-24 — TITLE-CACHE-SYMLINK-001

- **Project:** Concat Android v0.2.14 security audit and `sabathuza/Concat-Audit-Fork` hardening.
- **Status:** `K:37-1-0-1-0` — source review and patch committed; verification pending.
- **Finding:** `TITLE-CACHE-SYMLINK-001`, confirmed in upstream v0.2.14 and fork pre-patch. A symlinked `data/titles` cache root could redirect stale PNG/JSON cleanup and title cache writes; `data/caption-previews` had related unsafe writes.
- **Evidence:** upstream `titles.rs` blob `57928ee63ca67a1f423d2b834573ad3b5d4e431f`; fork pre-patch blob `3d87998e6a93ca865d66624625a100c25de70ee1`.
- **Patch commits:** `225599216f85d46ee3809cef5692c7218ae0bb10`; regression test `d0c27c295007fba58d5fe6350d3977848d00f90d`; current source blob `474edc93beea3f41f2ad62967ec5816f4bdccfae`.
- **Completed:** source comparison; directory and file guards; writes routed through existing exclusive-temp replacement helper; Unix regression test added.
- **Not completed:** test/build/clippy/fmt execution, Windows runtime validation, exploit reproduction, parent-component and concurrent-race hardening.
- **Next queue:** continue filesystem sink review in remaining `concat-host` modules; inspect card-cache callers and the enhancer/recording partial-file paths; then run available tests when a Rust/Android build environment is available.


TITLE-CACHE test follow-up: corrected regression test commit `0193fd6b2aef9f593df856724111a729dbf88e41`; latest `titles.rs` blob `8a7bc8cbdf7569b6e71416b16032b028a866f2bb`. It now directly checks that the symlinked `data/titles` root is rejected and not swept. Still unexecuted.

## Checkpoint — 2026-12-24 — TEMPLATE-LIBRARY-SYMLINK-001

- **Status:** `K:38-1-0-1-0` — confirmed source finding and patch/test committed; verification pending.
- **Finding:** a symlink at `config/templates` could redirect normal template save/list/delete operations to an external directory. Present in upstream v0.2.14 and fork pre-patch.
- **Evidence:** upstream blob `c981f9538a191b97034639aa67edc791b018ebf9`; fork pre-patch blob `5ffa12b551ee332496ae65c36ae0fff92b542a7e`.
- **Patch:** commits `26dada310d222c71998d1c4ce318d353dc20e78e`, `8a57be5ce6bdeead599201eba1dcf6c7017f434c`; current source blob `bf8e6afb3b42e6b3878085cfe283c3bce8b9ed87`.
- **Completed:** final-component real-directory/reparse-point validation added to save/list/delete; Unix regression test added and fixture corrected.
- **Not completed:** test/build/clippy/fmt/runtime execution; parent-component and concurrent-race hardening.
- **Next:** continue reviewing cache roots and partial-output files in remaining host modules; obtain Rust/Android build environment for verification.


Source formatting follow-up: latest `titles.rs` blob `0d9c7431e2e9ee905ef2b6d35b1333f867e80b46` and `templates.rs` blob `d9e96c9d37fb8fbf11699f26b8c6926bdc07b967`. Formatting was adjusted manually; rustfmt and tests remain unexecuted.

## Checkpoint — 2026-12-24 — CARD-CACHE-SYMLINK-001

- **Project:** Concat Android v0.2.14 security audit and `sabathuza/Concat-Audit-Fork`.
- **Status:** `K:39-1-0-1-0` — new source finding confirmed against upstream and fork pre-patch; remediation and regression-test definitions committed; verification pending.
- **Finding:** `CARD-CACHE-SYMLINK-001`. Predictable `.jpg.part` and `still.jpg` writes followed symlinks; the card cache root was not validated before reads, writes, or pruning.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `f63edf6a426c97a454e12eb7629f6ebe6b9234b9`; fork pre-patch blob `5650a6927796a0eaafa10ec2afcef3e5fd45272b`.
- **Patch commits:** source `24f74852e06d77e2e5fc965cf9cf1cee385f879a`; regression tests `56099268d934d639d6a87692294e2ad2f911dbea`; latest source blob `89c234ac1d2e21571310857f42efc24ca3d009da`.
- **Completed:** card-cache root/file checks; exclusive-temp writes; fail-closed prune; Unix regression tests defined.
- **Not completed:** test/build/clippy/fmt execution, Windows runtime validation, exploit reproduction, parent-component and concurrent-race hardening.
- **Next queue:** continue review of remaining filesystem sinks (`export_apart`, `record`, `logs`, `srt`, `enhance`, and model/cache callers); inspect card-cache callers; then execute Rust/Android verification when a suitable toolchain is available.


## Checkpoint — 2026-12-24 — RECORDING-OUTPUT-SYMLINK-001

- **Status:** `K:40-1-0-1-0` — source finding confirmed against upstream and fork pre-patch; remediation and regression tests committed; verification pending.
- **Finding:** `RECORDING-OUTPUT-SYMLINK-001`; `File::create` on the new WAV destination followed symlinks, and `repair()` could update a linked target.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `c16768784a77d0eca2c3c4d20963019083707de3`; fork pre-patch blob `aa8e945ef5e2063fe0f9193e1ef04fc17f40bb4d`.
- **Patch commits:** `9a7e0dbb2a3407dfc3e04f122c83729be411c2df`, `f4f72398da3865ecdb4907e1f9e1ceff831326c8`, follow-up `c63c60d5e84eaccbd6d92f9deb6e1ae98b16534f`; latest source blob `49e4721a48d6cf7e0a4a8fedad98d852151ad4e5`.
- **Completed:** exclusive recording-file creation; symlink checks in repair; regression tests defined; no-op read-only repair behavior preserved.
- **Not completed:** tests/build/clippy/fmt/runtime; Windows runtime validation; path race elimination; review of UX for existing destination files.
- **Next queue:** inspect Enhance's predictable partial output paths and remaining job/cache marker sinks, then continue the rest of `concat-host` filesystem inventory.


## Checkpoint — 2026-12-24 — ENHANCE-OUTPUT-SYMLINK-001

- **Status:** `K:41-1-0-1-0` — source finding confirmed against upstream and fork pre-patch; remediation and tests committed; verification pending.
- **Finding:** `ENHANCE-OUTPUT-SYMLINK-001`; deterministic partial enhancement outputs and cache-hit checks followed symlinks under the project cache.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `a7ac19d70b68e70aa902239c4ab2521cbebf63f4`; fork pre-patch blob `c1ed294e8ff9ca2f120a8e5f0107117236876e79`.
- **Patch commits:** `54566a7d558f1fc0711d76266249d581318a260e`; tests `e3f3e4570a3a5e7aa20467dfae87829323fc49db`; latest source blob `a0b08f71de564e924c46c6f96b8a8ff102817f66`.
- **Completed:** cache root validation; non-symlink cache-hit check; exclusive partial reservations for PNG/video/audio/mux outputs; Unix regression tests defined.
- **Not completed:** tests/build/clippy/fmt/runtime; Windows runtime validation; elimination of writer-reopen TOCTOU; parent-component confinement.
- **Next queue:** audit `Tripwire` marker writes and remaining host filesystem sinks; inspect `concat-log` output creation and project-derived audio/video path writers.


## Checkpoint — 2026-12-24 — LOG-FOLDER-SYMLINK-001

- **Status:** `K:42-1-0-1-0` — source finding confirmed against upstream and fork pre-patch; remediation and regression tests committed; verification pending.
- **Finding:** `LOG-FOLDER-SYMLINK-001`; symlinked log roots and log entries could redirect reads, writes, and pruning; the active log was reopened by path for cap truncation.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `b11623c853bf1f719077951079a55f3240db7eac`; fork pre-patch was identical.
- **Patch commits:** `458fcd74070dd741bc937419389ab8aafbb5b250`; regression tests `8b344c2fb6c703e1472cdf34cc25ba102d5c3619`; latest source blob `837d91758274558e930254994a2869ca62a467e6`.
- **Completed:** final log-folder validation; linked file filtering; log-cap rewrite now uses the already-open file handle; Unix regression tests defined.
- **Not completed:** tests/build/clippy/fmt/runtime; Windows runtime validation; parent-component and concurrent-race hardening.
- **Next queue:** inspect Tripwire/mask-store directories, other project-derived outputs, and the remaining filesystem sink inventory.


## Checkpoint — 2026-12-24 — MASK-STORE-SYMLINK-001

- **Status:** `K:43-1-0-1-0` — source finding confirmed against upstream and fork pre-patch; remediation and tests committed; verification pending.
- **Finding:** `MASK-STORE-SYMLINK-001`; mask/model reads, writes, and cleanup followed symlinked cache directories/files under project `cache/masks`.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `693d9439a07d890366568afe17648cd26c604937`; fork pre-patch was identical.
- **Patch commits:** `b870efd2a4acf3db354d712f01979704135cb89f`; tests `f3e3e8d2f4549402e1f3e38fbf81e5491abbcdfe`; follow-up `cbd9590140b71a93e9defb7c8817b0562297d08e`; latest source blob `a124b228a004ded715c11002ff25444ebe2acfee`.
- **Completed:** cache-chain validation; linked/non-regular file filtering; exclusive writes; fail-closed clear; Unix regression tests defined.
- **Not completed:** tests/build/clippy/fmt/runtime; Windows runtime validation; concurrent replacement hardening.
- **Next queue:** audit job Tripwire marker handling and continue remaining `concat-vision`/project cache writers.


## Checkpoint — 2026-12-24 — TRIPWIRE-SYMLINK-001

- **Status:** `K:44-1-0-1-0` — source finding confirmed against upstream and fork pre-patch; remediation and tests committed; verification pending.
- **Finding:** `TRIPWIRE-SYMLINK-001`; job marker writes, reads, and removals followed linked directories or marker files.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `9e82ba932dab5a716563fad1f5be2504cded22e5`; fork pre-patch was identical.
- **Patch commits:** `57ca33e00cb2c49876a59e603e76c81f04525b2c`; tests `a3026bdcad9b8feca94f17f21033be5ff1f151a3`; latest source blob `ec4f7aeaffefac81f53a7203327c825ab42c6a4c`.
- **Completed:** cache-chain validation; exclusive marker creation; linked marker filtering; guarded clear/drop; Unix regression tests defined.
- **Not completed:** tests/build/clippy/fmt/runtime; Windows runtime validation; concurrent replacement hardening; review of existing-marker behavior across concurrent processes.
- **Next queue:** inspect remaining `concat-vision` store/caches and project-derived outputs; then reconcile all new patch semantics before final test planning.


ENHANCE follow-up: `b3ab0a6ceaba6d78142371268e6024ba37212b00` releases the reserved partial-video handle immediately after FFmpeg opens the output; latest `enhance.rs` blob `6c82a62a4374553300039335bea2675a18245e7e`. Path-reopen TOCTOU remains; not executed.


## Checkpoint — 2026-12-24 — PROXY / REVERSE / PLAYBACK cache review

- **Status:** `K:47-1-0-1-0` — three additional source-level findings confirmed against upstream and fork pre-patch; remediations and regression tests committed; verification pending.
- **Findings:** `PROXY-CACHE-SYMLINK-001`, `REVERSE-CACHE-SYMLINK-001`, `PLAYBACK-PCM-CACHE-SYMLINK-001`.
- **Evidence:** upstream `proxy.rs` blob `b7a26bd6ee7909bba90bfd5168bbab9f71ba0a49`; `reverse.rs` blob `92dfad2ac225d89e16e10ece2dbe9f3bd7c7b255`; `playback.rs` blob `68109026949037ac22880ae600c257001e3ccee2`.
- **Patch commits:** proxy `7c662b238013db19391b4254271ba4f2f42582a7`, tests `61fc3bef561cee8eb04827dc949c2f4f1b3377ca`; reverse `5b56692d9f70dc03a2c8cfa805317df44bb63888`, tests `f756175d954d65dacba5ca7a7a5a2e8a51dcba2d`; playback `603aca897ba61fe2f03db9b01145a56af01740da`, follow-up `58771a3e449c7992f0dd8b76d6ba8e8ed3af7557`, tests `5065bccd5c0bdb813ea92e473c9a5d328e595c3e`.
- **Completed:** project cache chain checks; regular-file checks; exclusive or unique partial reservations; symlink regression tests defined.
- **Not completed:** Rust tests/build/clippy/fmt/runtime; Android/Windows runtime validation; writer-reopen TOCTOU elimination.
- **Next queue:** continue audit of stabilization motion cache and other remaining project-derived caches; reconcile patches and test availability.


PLAYBACK follow-up: `ddea75f887c874e5d9d44116ca5209a72d74ef2d` uses typed I/O errors for unique temporary reservation and `ErrorKind::AlreadyExists` collision handling; latest `playback.rs` blob `1c1cabf8bc95396fb6b444bfa85f3d509d794908`. Not executed.


## Checkpoint — 2026-12-24 — STABILIZE-MOTION-CACHE-SYMLINK-001

- **Status:** `K:48-1-0-1-0` — source finding confirmed against upstream and fork pre-patch; remediation and tests committed; verification pending.
- **Finding:** `STABILIZE-MOTION-CACHE-SYMLINK-001`; motion-cache reads and predictable partial writes followed linked paths under project `cache/stabilize`.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `768a28f06c1dd9472b43c17e2aca0cc454fa5ecd`; fork pre-patch was identical.
- **Patch commits:** `69596f59350315ab8d9b17d6ba27979ccc455b85`; tests `2b85ef980961549f2a18d56fc15c25240c557540`; latest source blob `1776f9b7484f1d10d5f43ffe40f79a789a246f9a`.
- **Completed:** cache-chain validation; linked motion-file rejection; exclusive partial creation; Unix regression tests defined.
- **Not completed:** Rust tests/build/clippy/fmt/runtime; Windows runtime validation; concurrent replacement hardening.
- **Next queue:** continue filesystem sink inventory across remaining host/media modules; inspect other caches and re-evaluate cross-process partial-file semantics.


REVERSE follow-up: `5405a2f9ad76c8d71a4c361ed6b5f8491529e8be` reserves mux output before mixing and releases it when mux starts; latest `reverse.rs` blob `12fbf6e3f61df41ed11d99343d7d24c221ffc255`. Not executed.


## Session checkpoint — 2026-12-24 — expanded filesystem audit

- **Project:** Concat Android v0.2.14 security audit / `sabathuza/Concat-Audit-Fork`.
- **Progress:** no percentage assigned yet. The audit scope is still open and the complete repository-wide filesystem inventory has not been bounded; assigning a percentage now would be misleading. Review log has advanced through section 48.
- **Completed this continuation:** ten additional source-level symlink findings recorded and remediations/regression tests committed in the fork: `CARD-CACHE-SYMLINK-001`, `RECORDING-OUTPUT-SYMLINK-001`, `ENHANCE-OUTPUT-SYMLINK-001`, `LOG-FOLDER-SYMLINK-001`, `MASK-STORE-SYMLINK-001`, `TRIPWIRE-SYMLINK-001`, `PROXY-CACHE-SYMLINK-001`, `REVERSE-CACHE-SYMLINK-001`, `PLAYBACK-PCM-CACHE-SYMLINK-001`, and `STABILIZE-MOTION-CACHE-SYMLINK-001`.
- **Source/docs updated:** findings register, follow-up source review, and this checkpoint. Latest docs commits: register `1c316f6709869735df694b74b6657e30d1c8ac81`; review `896408d9ff944fc596f30ea431021249e39a7579`; checkpoint `2e68e1e35236373ede0dad789ab93fe4e20633c9`.
- **Verification evidence:** GitHub Actions workflow-runs API currently returns `total_count: 0`; this does not establish that Actions are disabled. Local runtime has Java only; `rustc`, `cargo`, `rustfmt`, and Gradle are unavailable. No Rust tests, build, clippy, formatting, Android build, emulator, or exploit reproduction was executed.
- **Owner decisions:** maintain upstream/fork provenance; do not label source patches as runtime-verified; keep local-attacker preconditions and TOCTOU limitations explicit.
- **Risks/blockers:** several new patches rely on path-based metadata checks and do not fully eliminate concurrent replacement; FFmpeg/audio writers reopen reserved pathnames; Windows behavior remains untested; recording creation now refuses existing destinations; Tripwire exclusive marker creation may alter stale/concurrent marker behavior.
- **Ongoing:** audit remaining repository filesystem sinks; review cross-process partial-file and retry behavior; prepare a reproducible verification matrix once a Rust/Android toolchain is available.
- **Next work queue:** inspect remaining `concat-host` modules and app-layer file selection/callers; review the new helpers for compile/API compatibility; run `cargo fmt`, focused crate tests, workspace tests/clippy, Android Gradle checks, and platform-specific symlink regressions when tooling is available.


## Checkpoint — 2026-12-24 — ACCOUNT-TOKEN-SYMLINK-READ-001

- **Status:** `K:49-1-0-1-0` — fork source-level unsafe read confirmed; hardening and regression test committed; upstream provenance unverified; verification pending.
- **Finding:** `ACCOUNT-TOKEN-SYMLINK-READ-001`; token loading followed a linked file path.
- **Evidence:** fork pre-patch `src/crates/concat-host/src/account.rs` blob `4523b15e9b2e5cc3712926d77c4298a61f1fb878`; upstream equivalent module/path not established.
- **Patch:** `3e3f9f57111ec4f1650f088e73ef03ae62bd89c1`; latest source blob `50803fdd403cd5a7ad58d18a15a8435f409dbec1`.
- **Completed:** regular-file/symlink/reparse-point checks before credential read; Unix regression test defined.
- **Not completed:** upstream provenance search, tests/build/fmt/runtime, parent config directory and concurrent replacement hardening.
- **Next queue:** inspect remaining app-layer and host filesystem callsites; determine whether the token-store read behavior exists under another upstream module name.


## Checkpoint — 2026-12-24 — PREFERENCES-STAGING-SYMLINK-001

- **Status:** `K:50-1-0-1-0` — source finding confirmed against upstream and fork pre-patch; remediation and tests committed; verification pending.
- **Finding:** `PREFERENCES-STAGING-SYMLINK-001`; settings staging writes followed links and settings loading read linked files.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `0f534b2ac13d28a53838d5e855b86c262325c808`; fork pre-patch blob `2656e05ac2ac885431d8a2b41f1de7d31c7fb816`.
- **Patch commits:** `3ee03464b456052e7c96fd9c2f1249d854741411`; tests `b5d608fdc71d97139435e3feeadc8f926d5fa1d8`; latest source blob `c252e79ee54dee3c51cb95800c681675a50298d4`.
- **Completed:** config directory validation; settings-file symlink rejection; exclusive staging creation; Unix regression tests defined.
- **Not completed:** tests/build/clippy/fmt/runtime; Windows runtime validation; parent path and concurrent replacement hardening.
- **Next queue:** continue app-layer filesystem inventory; inspect preset/font reads and project-open/import path handling; review all changes together once a toolchain is available.


## Checkpoint — 2026-12-24 — FONT-CACHE-SYMLINK-001

- **Status:** `K:51-1-0-1-0` — source finding confirmed against upstream and fork pre-patch; remediation and tests committed; verification pending.
- **Finding:** `FONT-CACHE-SYMLINK-001`; dangling font destination symlinks could redirect `std::fs::copy`, and font/preset cache reads followed linked entries.
- **Evidence:** upstream `jub0t/Concat@v0.2.14` blob `7eb668cfb7eb07de5bfc482e5e211cae97b4e150`; fork pre-patch blob `cfaef2a82f2a7e340c1e390ca2e859be473b6a22`.
- **Patch commits:** `a80f4fc189377056e2343a779814f4c14c8c8c2f`; tests `a903a71f223d4a036ee0d3edebdb7cea35f56e2d`; latest source blob `816463023b9cc59ea93100b9e047f41eaa4ccbe8`.
- **Completed:** fonts/preset directory validation; symlink filtering; exclusive font installation; Unix regression tests defined.
- **Not completed:** tests/build/clippy/fmt/runtime; Windows runtime validation; parent config path and concurrent replacement hardening.
- **Next queue:** inspect app-layer project open/save and remaining file chooser/import paths; reconcile all new cache helpers; obtain Rust/Android toolchain for verification.


## Session continuation update — 2026-12-24 — review through section 51

- **Progress basis:** follow-up source review is now recorded through section 51. A whole-repository completion percentage remains intentionally unassigned because the full source inventory and test matrix are still open.
- **New findings since the prior checkpoint:** 12 findings confirmed against upstream v0.2.14 and fork pre-patch across sections 39–48, 50, and 51; one additional fork source hardening item at section 49 has upstream provenance unverified. All source changes, regression-test definitions, and documentation changes are committed to the fork.
- **Latest documentation commits:** findings register `a472c258d915bf52b4ee42d611b654b9b0a8e9b9`; source review `2f2f42b73f37a63254ece098c4a4893e24be28e6`; checkpoint `28f9779d44b2522cdf816b356e7020468da7c390`.
- **Verification status:** GitHub Actions currently reports zero workflow runs; this is not proof that workflows are disabled. Local environment still lacks `rustc`, `cargo`, `rustfmt`, and Gradle. No source test, build, clippy, format, Android build, emulator, or runtime exploit reproduction has been performed.
- **Unresolved engineering risks:** FFmpeg/audio writers reopen reserved pathnames; multiple directory guards use path-based checks rather than descriptor-relative traversal; Windows reparse behavior and cross-process collision/retry semantics remain untested. Preferences and font caches validate their final directories but do not fully constrain every ancestor above the application-owned directory.
- **Next work queue:** continue app-layer project open/save, font/preset import and file chooser callsites; review all newly changed helpers for compile/API compatibility; once a suitable environment is available, run formatting, focused crate tests, workspace tests/clippy, Android Gradle verification, and Unix/Windows symlink regressions.



## Supplemental updater review — 2026-12-24 19:44 WIB

### Exact-release source comparison
- Exact upstream tag reviewed: `jub0t/Concat@v0.2.14`.
- Exact upstream `src/crates/concat-host/src/updates.rs` blob: `d1cb69c72df29c32c7d7a68eea3b641880bf1633`.
- Current fork `src/crates/concat-host/src/updates.rs` blob: `cd77f5e4c8ea7ec3d79bc476f192e49703a0ae85`.
- The fork's updater is materially hardened relative to the release tag: it rejects slash, backslash and colon in manifest package names; checks the final update staging directory against symlink/reparse-point substitution; and uses the hardened model-download partial-file opener and exclusive AppImage staging path. These are source observations, not runtime validation.

### UPDATE-PACKAGE-API-001 — Open hardening question; no exploit confirmed
- In both the release-tag code and current fork, `Package` has public fields and `download_package(&Package, ...)` joins `package.file` directly into `folder` to form the `.part` and final paths.
- The fork validates names in `package_from_manifest()`, but the public download function does not repeat that validation at its own boundary. Thus a caller that constructs `Package` directly can bypass manifest validation. The normal manifest path is validated; a reachable untrusted caller constructing arbitrary `Package` has not been established.
- Classification: API-boundary / defense-in-depth concern, not a confirmed remote path-traversal vulnerability. Next: inventory every production call site and add a direct-function regression test if the API can be called outside the validated manifest flow.

### UPDATE-MACOS-SWAP-001 — Review open; race/cleanup concern, not confirmed symlink exploit
- The exact v0.2.14 tag and current fork retain the same `swap_bundle()` structure: predictable sibling names `.app.new` and `.app.old`; best-effort `remove_dir_all` of both paths; `ditto` copies the mounted app to the staged path; then two renames swap the running bundle.
- The code ignores cleanup errors and does not reserve a unique staging directory or explicitly verify the staged/retired entries as real directories before the copy/swap. Rust's `remove_dir_all` symlink behavior means the static sequence alone does not prove an outside-target deletion. A concurrent local actor able to modify the bundle's parent may still create race conditions; this has not been reproduced.
- `replace_from_dmg()` also uses a predictable temp mount path `$TMPDIR/concat-update-<pid>`; safe ownership/creation behavior of the mountpoint has not yet been demonstrated.
- Classification: local filesystem race / robustness hypothesis. No confirmed arbitrary file write or symlink-following behavior. Next: inspect macOS filesystem semantics and add adversarial tests or refactor to exclusive unique staging before claiming a finding.

### UPDATE-TOCTOU-001 — Verify-then-path-rename hypothesis
- Fork `download_package()` downloads into a partial path, calls `models::verify(&partial, ...)`, then renames that path to the final package name. The model downloader itself opens partial files with no-follow/reparse-point protections and retains the handle while streaming; however, verification and final rename operate on the pathname in separate operations.
- A local actor able to modify the update staging directory could potentially replace the path between verification and rename, causing the final pathname to refer to bytes other than those hashed. Whether this is reachable depends on actual parent-directory permissions and concurrent local attacker capability; no exploit or runtime reproduction exists.
- Classification: TOCTOU hypothesis / defense-in-depth. Next: inspect `AppDirs` data-directory creation and permissions, verify implementation of `models::verify`, and consider hashing the exact open file handle that is atomically moved or using a private directory/file ownership model.

### Test and patch status
- No updater source change was made in this supplemental review.
- No Rust tests, macOS runtime test, race reproduction, build, or CI run was executed.
- Do not mark any of the three items above as confirmed vulnerabilities. The existing AppImage staging patch remains source-reviewed but runtime-unverified.

### Next queue
1. Trace all production `download_package()` and `install()` callers; establish whether any untrusted data can construct `Package`.
2. Inspect `AppDirs` data-directory permissions and `models::verify()`; assess whether an untrusted local process can write the updater directory.
3. Reproduce or disprove verify/rename path replacement under the actual directory permissions; add a regression test if feasible.
4. Review macOS `hdiutil` mountpoint behavior and `ditto` destination behavior with pre-planted symlink/file/directory paths; test failure rollback.
5. Review shader loop termination issue already recorded in this checkpoint; prioritize a conditional-break adversarial test when the Rust/GPU test environment is available.


## Updater API-boundary hardening patch — 2026-12-24 19:52 WIB

- Finding candidate `UPDATE-PACKAGE-API-001` received a narrow defense-in-depth patch.
- `valid_package_file_name()` now centralizes the existing cross-platform package-name rules and is applied both while parsing the release manifest and again at the public `download_package()` boundary. This prevents a caller that constructs the public `Package` struct directly from bypassing the manifest check and using slash/backslash/drive/ADS/dot-style path names.
- Added regression test `downloading_a_package_rejects_path_like_names_at_the_api_boundary`, covering POSIX traversal, Windows backslash traversal, drive-relative/ADS syntax, dot-prefixed names, and asserting the destination directory remains empty.
- Source commits:
  - `520df2842e021926a8db811080c5d65fa6d2164f` — validation at download boundary and regression test.
  - `459985e6f1171b2c060f7767bf48726bf3635c0d` — corrected the test case to exercise a single Windows backslash.
- Latest `updates.rs` blob after the test correction: `4c714ce7bdeb6035ed7a58d49b7bfa309b4200f8`.
- Status: patch and test definition are committed and source-retrieved. Rust formatting, compilation, unit test execution, and runtime behavior are **NOT VERIFIED**. Do not mark the test as passing.
- This patch does not resolve the separate verify-then-rename race hypothesis or macOS bundle staging questions.

### Updated next queue
1. Run `cargo fmt --check` and the focused `concat-host` updater test when a functioning Rust toolchain is available; then run broader crate/workspace checks.
2. Trace production `download_package()` and `install()` call sites to establish whether any untrusted caller constructs `Package`.
3. Inspect `AppDirs` data-directory creation/permissions and the model verifier; assess whether a concurrent local process can replace the partial path between digest verification and rename.
4. Review macOS `hdiutil` mountpoint and `ditto` destination semantics with pre-planted symlink/file/directory paths; verify rollback behavior.
5. Reproduce or disprove the shader conditional-break termination gap with a regression test; GPU runtime impact remains untested.


## Continuation — updater permissions, shader validator, and CI workflow review — 2026-12-24 20:06 WIB

### Updater staging / TOCTOU threat-model refinement
- Re-read fork `src/crates/concat-host/src/dirs.rs` (blob `17a852d50cf480f1550827089da3d591a590a0ce`) and `updates.rs` (blob `1146888a91c9a28a5932b8bf998ffb1cf87992c6`).
- `AppDirs::locate()` derives the update directory from the per-user app data location (macOS Application Support, Windows APPDATA/LOCALAPPDATA, Linux/XDG, or an explicitly user-created portable folder). The directory is created lazily by the updater; no explicit Unix mode/Windows ACL hardening for the update parent was identified in the reviewed code.
- The final `updates` component is checked with `symlink_metadata` after `create_dir_all`, and Windows reparse points are rejected. This does not validate every ancestor component and is path-based rather than handle-relative.
- Security significance is conditional: on Android, the app's private sandbox normally prevents another ordinary app from writing this directory; on desktop, a process running as the same user or a deliberately shared/portable directory may be able to race it. No evidence of an unauthenticated remote actor reaching this directory was established.
- `models::verify()` hashes by opening the pathname, then `download_package()` renames that pathname afterwards. The possible replacement window is therefore real at the path-operation level, but exploitability depends on write access to the parent staging directory. Keep `UPDATE-TOCTOU-001` as a local race hypothesis / hardening item, not a confirmed remote vulnerability.

### Shader loop validation — current source reconfirmed
- Current fork `src/crates/concat-effects/src/shader.rs` blob: `78c72999d16b7c81b627910941de9faaa1d6292b`.
- The current validator has improved since the earlier review: it excludes constant-false branches, constant-false `break if`, switch-local breaks, and nested-loop breaks when assessing an enclosing loop. Regression test `unreachable_and_switch_local_breaks_do_not_bound_a_loop` covers these cases.
- Remaining gap: for a runtime-dependent `if`, `breaks()` returns true if either branch contains a break. A loop such as `loop { if (uv.x < 0.0) { break; } }` can still pass although invocations for which the condition remains false do not terminate. The code comments explicitly describe this as a limitation, not a proof of termination.
- Classification remains `SHADER-LOOP-001`: confirmed static-validation gap / conditional GPU availability risk. No device hang is claimed or reproduced. A conservative policy change could reject legitimate content, so no source patch was applied without compatibility inventory and a policy decision.
- No GPU runtime watchdog/device-loss tests were run.

### GitHub Actions workflow review — source-level positive controls
- Reviewed current fork blobs:
  - `.github/workflows/ci.yml` `b40aa75f92fcaf0108a19bf3dc47624b19610ea3`
  - `.github/workflows/mobile.yml` `c9e50136ae7999eea3e2b6f749b67d223395da91`
  - `.github/workflows/release.yml` `f399098fa2d73efc3749b2d8ad1815e9e9007f4e`
  - `.github/workflows/build-app.yml` `31cd35c31ef8c16b65111229f74f028de2cfd4b1`
- Observed controls: default workflow permissions are `contents: read`; release publishing elevates only its publish job to `contents: write`; third-party actions are pinned to full commit SHAs; release tags are regex-validated and checked against the checked-out Cargo version; release build jobs run CI against the tag before publishing; Android signing secrets are only consumed in the reusable mobile workflow's `inputs.sign && matrix.ship` step, and the release caller sets `sign: true` only in the tag/manual release workflow.
- No `pull_request_target` or `workflow_run` trigger was found in these four workflows. This is a source review of these files only; it does not assess repository branch protection, environment approvals, secret settings, or org-level Actions policy.
- No workflow-level vulnerability scanner was found in the inspected CI file; this remains a coverage gap rather than proof of vulnerable dependencies.
- No workflow source change was made.

### Verification status
- GitHub Actions API returned zero runs associated with patch commit `459985e6f1171b2c060f7767bf48726bf3635c0d`; combined commit status also returned no statuses. This does not prove Actions are disabled, nor that the patch passes.
- Rust formatting, compilation, tests, clippy, Android build, macOS runtime and GPU runtime remain unexecuted.

### Next queue
1. Locate and inspect every production caller of `updates::download_package` / `updates::install` using the full repository tree and app-layer sources; verify only manifest-derived packages reach the installer.
2. Compare current `concat-effects/src/shader.rs` against exact upstream v0.2.14 and determine whether the loop-budget gap exists in the APK tag or only current main/fork.
3. Inventory built-in WGSL loop usage and package compatibility before considering a conservative static termination policy.
4. Continue filesystem sink review in remaining media/import/export and Android URI handling; prioritize path-based reopen after exclusive reservation.
5. Once a Rust/Android toolchain is available, run formatter, focused tests, workspace checks and platform-specific tests. Do not infer test success from committed test definitions.


## Continuation — updater production call-chain trace — 2026-12-24 20:11 WIB

- Reviewed `src/crates/concat/src/panes/settings.rs` blob `117bbf0c90128dd84db867b11b23cedd54b88870`.
- Production update flow is linear: selected `Release` is taken from the release list fetched from GitHub; `fetch_package(&release, kind)` obtains and parses that release's manifest; only its returned `Package` is passed to `download_package()`; the returned verified path is then passed to `install()`. No UI text field or user-supplied arbitrary package path was observed in this caller.
- This materially lowers the reachability of the original package-name bypass in the normal UI path. The public API boundary check remains useful defense in depth for other/future callers, but `UPDATE-PACKAGE-API-001` should not be represented as a confirmed remotely exploitable issue.
- The app-layer caller is desktop `concat/src/panes/settings.rs`; Android's `ModelStore.kt` uses the host model RPC for model downloads and does not call the desktop release updater. This is consistent with Android app-store/update distribution.
- No other production `download_package()` or `install()` caller was identified in the reviewed call-chain. Repository-wide code search indexing returned no results, so this conclusion is based on the identified UI caller and module export, not a formal exhaustive compiler call graph.
- No source change in this pass. Current checkpoint documentation commit: to be recorded below.


## Continuation — Android media import, URI handling, and export review — 2026-12-24 WIB

### Source scope and exact-release comparison
- Fork files reviewed:
  - `android-native/app/src/main/AndroidManifest.xml` blob `d8908deca426b0fdea4bf29464be474bb3070a50`
  - `android-native/app/src/main/res/xml/file_paths.xml` blob `96df817113727e18bf9ba2e25a754e15880d11df`
  - `android-native/app/src/main/java/app/concat/editor/ConcatApplication.kt` blob `9d6c2fdc47ec40041d6054243407a29fdf63bad9`
  - `ui/editor/EditorScreen.kt` blob `e365200f9e063fd0eb1b9673d2494383d93b63a2`
  - `ui/editor/EditorViewModel.kt` blob `559c52aa8bd12190a103df377f16137e287f3502`
  - `ui/editor/MediaImport.kt` blob `a6b0320ab1dee908befc832c1743cdf4a21d49e4`
  - `api/ConcatApi.kt` blob `77521f435402ee296dff925c16faec0859f086a7`
  - `export/ExportManager.kt` blob `15223daaffbe00f948a5af5382a9ee754c51e17f`
  - `export/ExportService.kt` blob `953a941cff27a1b5a32dca2440a4a50d1f779b0e`
  - `media/MediaCache.kt` blob `2e1b520c5403836546826fc6fee007eaa1caa6e8`
- Exact upstream tag `jub0t/Concat@v0.2.14` has `EditorViewModel.kt` blob `5e04f1d7bd198a2bd7f699e17e07236d00179c12`; the standalone `MediaImport.kt` helper path is not present at that tag. The tag's older `copyIn()` used a timestamp/name-derived destination with ordinary output-stream creation and did not have the fork's unique temp-file/cancellation/failure-cleanup helper. The fork is therefore hardened in this area compared with the tagged source.
- Upstream `src/crates/concat-host/src/media.rs` blob `1456639f2ed4f2aa94f1094a9234807b38e32573` contains a 64 MiB cap for `read_bytes()`, but that helper is for whole-file reads such as still/font assets; it is not an import-copy cap and does not limit the ContentResolver-to-`filesDir/media` copy. Do not mistake it for a bound on imported video/audio size.

### Android URI and import flow — confirmed source behavior
- Main UI uses Android Photo Picker for images/videos (multi-select bounded to 50 or 10 depending on action), and Storage Access Framework `OpenDocument(s)` for audio/replacement audio. Cover/replacement images use Photo Picker. No persistable URI grant is explicitly taken; the app copies the selected stream immediately into private storage, so it does not rely on long-lived URI access after the copy.
- `copyIn(uri)` queries `OpenableColumns.DISPLAY_NAME`, opens a ContentResolver input stream, and copies it into `app.mediaDir` under app-private `filesDir/media`. The helper sanitizes the display name to ASCII filename characters, limits the suffix to 80 characters, creates a unique temp file, checks coroutine cancellation during copy, and deletes only that new partial file on failure.
- `withPickedFile()` cleans up a copied file if the consuming action fails or cancellation occurs before adoption. On successful media import/replacement/cover adoption, the file remains in private media storage as expected by the engine. Subtitle import deletes its temporary copy after parsing.
- FileProvider is `exported=false`, grants URI permissions explicitly, and exposes only `cache/exports/` and `files/app.concat.editor/logs/`. It does not expose the entire files/cache roots.
- Manifest permissions reviewed: INTERNET, RECORD_AUDIO, foreground-service types, POST_NOTIFICATIONS, and WRITE_EXTERNAL_STORAGE limited to API 28 and below. Launcher activity is exported with only MAIN/LAUNCHER filter; ExportService and FileProvider are not exported. No broad storage permission on modern Android was found in this manifest.
- These are source-level observations; Android runtime permission/URI behavior was not exercised on a device or emulator.

### ANDROID-IMPORT-RESOURCE-001 — Unbounded imported stream / storage exhaustion candidate
- Evidence: fork `EditorViewModel.kt` `copyIn(uri)` opens the selected ContentResolver stream and calls `copyToMediaDirectory(input, app.mediaDir, name)`; `MediaImport.kt` copies until EOF with cancellation checks but no byte ceiling, free-space threshold, per-file cap, or aggregate media-directory quota in the reviewed path.
- The picker limits the number of selected visual assets, not the bytes per file or total bytes. SAF audio selection also has no source-level byte limit in this path.
- A very large or non-terminating provider stream can consume app-private storage until copy completion/failure. This is primarily a local/user-mediated resource-exhaustion condition: a user must select the content URI, and no remote attacker path was established.
- The host media `MEDIA_READ_CAP = 64 MiB` applies to `read_bytes()` only and does not mitigate this copy operation.
- Classification: **LOW-SEVERITY RESOURCE-EXHAUSTION / HARDENING CANDIDATE**, not a confirmed remote vulnerability. No proof of a malicious provider stream exploit or user-visible device-wide exhaustion was produced.
- No patch applied yet. A safe cap needs a product decision because legitimate long/high-resolution video and audio files may be large. Potential hardening options: configurable per-file ceiling with a clear error, free-space preflight plus a hard cap, aggregate quota/cleanup policy, and a bounded streaming copy that aborts before writing beyond the configured limit. Any implementation should preserve support for intended large media and test cancellation/provider failures.

### Export and cache observations
- Export output is written beneath app cache `exports/`; the output filename is sanitized from the project title and includes a millisecond timestamp. It is passed to the engine via `export.run`. The export event's output path is then wrapped as a `File` and copied to MediaStore, or shared via the narrow FileProvider cache path if publication fails.
- MediaStore publication creates a pending row on Android Q+, copies the file, then clears IS_PENDING; exceptions delete the inserted row. The export copy uses a 1 MiB buffer.
- No explicit deletion/retention policy for old completed files in `cache/exports` was identified in the reviewed ExportManager. This is an additional disk-usage/cleanup question, not a confirmed security issue. Need inspect engine output cleanup and lifecycle before recommending deletion.
- `MediaCache` uses LRU caches (24 MiB for strips, separate nearest-strip cache, 48 peak entries) and gates concurrent decoding to two requests. It bounds cached bitmap memory, but decoded input complexity/decoder resource behavior needs a separate media-parser review.
- No path traversal was observed in the sanitized export title path. No external app can directly invoke ExportService or FileProvider based on the reviewed manifest.

### Current conclusions and verification status
- Fork media-import helper materially improves on the exact v0.2.14 tagged implementation: unique temp creation, filename sanitization, cancellation checks, and cleanup on failed adoption.
- No confirmed URI permission bypass, FileProvider overexposure, or import path traversal was identified in these reviewed paths.
- `ANDROID-IMPORT-RESOURCE-001` remains a low-severity candidate pending engine call-chain and product-limit review; do not describe it as remotely exploitable.
- No patch, Android build, unit test, emulator test, malicious ContentProvider test, storage exhaustion reproduction, or runtime permission test was performed in this pass.
- Remaining next work: inspect complete native `media.import` request dispatch and parser/decode call chain; determine whether any downstream byte/time/resource bounds exist; inspect export output cleanup and cache lifecycle; inspect Android backup/data-extraction policy and release build manifest merging; then compare the relevant source at exact upstream tag and fork.


### Import engine boundary follow-up — no byte cap found in reviewed call chain
- Traced Kotlin `ConcatApi.import(path, file)` to UniFFI `EditorApi.call()` → `concat_api::Api::dispatch()` → `Request::MediaImport` → `Api::import()` in `src/crates/concat-api/src/lib.rs` → `concat_host::media::probe(file)`.
- Fork source blobs: `concat-mobile/src/api.rs` `07a1df86832ade4171b9a48901f7412b29f9e865`; `concat-api/src/lib.rs` `07a1df86832ade4171b9a48901f7412b29f9e865` (file wrapper blob); `concat-media/src/probe.rs` `07725809d8f56e044b1bbb9c452d1111393d8d43`.
- `Api::import()` probes the path and adds its summary to the project; no byte-count check is applied there. `concat_media::probe()` initializes FFmpeg and opens the media input; the inspected probe implementation contains no file-size, duration, stream-count, or wall-clock timeout ceiling. This does not establish that FFmpeg itself has no internal safety limits; no such limit was identified in the inspected wrapper.
- The 64 MiB `MEDIA_READ_CAP` in `concat-host/src/media.rs` is not used by this import call chain. It limits a separate whole-file helper.
- This strengthens the source evidence for the import storage-exhaustion candidate: bytes are copied without a cap, then the engine opens/probes the full selected file without an application-level byte ceiling in the inspected boundary. A specially crafted media file may also exercise FFmpeg parsing/metadata resource costs, but no parser crash, hang, or exploit was reproduced; keep that as a separate unverified parser-hardening question.
- Exact upstream tag comparison: the older v0.2.14 Kotlin `copyIn()` also had no size cap, and its import path called the same API-level probe pattern. The fork's unique-temp/cancellation/cleanup changes improve filesystem safety but do not add a byte quota.
- No source patch or test was added. Runtime impact remains unverified.


### Android backup / data-extraction policy review
- Recursive fork tree inspection shows `android-native/app/src/main/res/xml/` contains only `file_paths.xml`; no `backup_rules.xml` or `data_extraction_rules.xml` was found.
- The reviewed `<application>` element in `AndroidManifest.xml` does not set `android:allowBackup`, `android:fullBackupContent`, or `android:dataExtractionRules`. Android's platform default for `allowBackup` is enabled unless overridden by a merged manifest or build tooling; the final merged release manifest was not available in this source-only check.
- App-private `filesDir/media` stores user-selected source media, and the app also stores project/config/model data under app-controlled directories. With default backup behavior, some private app data may be eligible for Android Auto Backup / device transfer unless excluded by final manifest rules. Exact inclusion depends on backup mode, Android version, OEM behavior, and final merged manifest.
- Classification: **PRIVACY / DATA-RETENTION POLICY QUESTION**, not a confirmed data disclosure. Backup can be a legitimate user expectation, but the app should make an explicit decision whether imported source media, models, caches, logs, and project files are backed up. Recommended: inspect the merged release manifest and document intended backup behavior; add explicit include/exclude rules (or disable backup) if sensitive media should remain device-local.
- No manifest change made; no release APK was rebuilt or inspected for merged backup attributes.


## Continuation — parser/resource boundaries, project cleanup, and export lifecycle — 2026-12-24 WIB

### Files reviewed in this pass
- `src/crates/concat-media/src/probe.rs` blob `07725809d8f56e044b1bbb9c452d1111393d8d43`
- `src/crates/concat-media/src/svg.rs` blob `b128fce00080b226db8928f4f1cfd00701da5e98`
- `src/crates/concat-media/src/ffi.rs` blob `30ef17795e32d53653a9b3f84d5d395f5b80f76b`
- `src/crates/concat-media/src/decode.rs` blob `60c19c9a29b9938de072707ddc9fd5c1e6b47adb`
- `src/crates/concat-media/Cargo.toml` blob `e5586ef486798dcdf810749a9193f33d998635d4` (FFmpeg wrapper dependency and resvg 0.48)
- `src/crates/concat-host/src/projects.rs` blob `363bd548377acb29367d1995acdc4599b2998dde`
- `android-native/app/src/main/java/app/concat/editor/export/ExportManager.kt` blob `15223daaffbe00f948a5af5382a9ee754c51e17f`
- `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorScreen.kt` blob `e365200f9e063fd0eb1b9673d2494383d93b63a2`
- `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt` blob `559c52aa8bd12190a103df377f16137e287f3502`
- `android-native/app/src/main/AndroidManifest.xml` blob `d8908deca426b0fdea4bf29464be474bb3070a50`
- `android-native/app/build.gradle.kts` blob `68e0536c2b000ba33a3fff90d3f295fe4ee59309`

### Media parser / SVG observations
- `concat_media::probe()` calls `svg::readable()` for SVG/SVGZ paths, then opens the resulting path through FFmpeg's `format::input()`. The reviewed wrapper does not set explicit FFmpeg protocol/format whitelists, input byte caps, or a wall-clock probe timeout.
- SVG handling reads the entire source file with `std::fs::read()` into memory and parses/renders it through resvg/usvg. It scales the rendered long side to 3840 pixels, which bounds output dimensions, but there is no explicit source SVG byte ceiling in this function. The SVG renderer is an additional parser/resource boundary beyond FFmpeg.
- The media import candidate therefore includes more than disk consumption: very large SVG input can create memory pressure during the render stage, and media probing has no explicit application-level timeout visible in the wrapper. No crash, hang, parser exploit, external file read, or network request was reproduced. Keep these as hardening questions, not confirmed vulnerabilities.
- `EditorScreen.kt` uses Android Photo Picker for images/videos and `OpenMultipleDocuments()` with `audio/*` for audio. It does not expose a general arbitrary-file picker in the reviewed import entry points. The picker limits count in selected flows but does not enforce file byte size.
- Further protocol/playlist analysis remains pending: FFmpeg's default demuxer/protocol behavior should be verified for selected local playlist/container formats before asserting whether a crafted file can cause outbound network or secondary-file access. No SSRF claim is made.

### Project/cache cleanup review
- `projects::clear_cache()` checks the cache root with `symlink_metadata`, refuses symlink/non-directory roots (and Windows reparse points), recursively walks entries using `DirEntry::file_type()`, and removes symlink entries as links rather than following them. It preserves derived media and paths referenced by the saved project document.
- Existing unit tests include a cache-root symlink refusal test and preservation/removal tests for cache contents. These tests were source-reviewed only; they were not run in this audit session.
- Project history removal (`projects::forget()`) removes a project from the recents list but intentionally leaves its folder intact. This is documented behavior, not a deletion vulnerability. User data remains until the user removes the project folder through the supported project/file management workflow; inspect the UI and actual folder deletion paths separately.
- No obvious symlink-following bug was identified in the reviewed cache sweep. Race resistance against a same-user actor swapping entries during cleanup was not proven.

### Export lifecycle review
- Android exports are written under `cacheDir/exports` with a sanitized title and timestamp. They are copied into MediaStore; on copy/publication failure the partially created MediaStore row is deleted. On success, the export file under cache remains available for in-app sharing through FileProvider if needed.
- No explicit deletion of completed export cache files was found in the reviewed `ExportManager`; however, these are under Android's cache directory, which the OS may clear. This is a disk-retention/cleanup improvement candidate, not a confidentiality boundary failure. No code change made.
- ExportService is non-exported in the manifest. FileProvider is non-exported and configured for the exports cache and app logs only.

### Backup policy and build configuration qualification
- Manifest sets `targetSdk = 35`, but no explicit `allowBackup`, `fullBackupContent`, or `dataExtractionRules` attributes were found in the source manifest. No backup-rule XML exists in the app's `res/xml` tree at this revision.
- The final merged release manifest and generated APK were not inspected. Therefore, backup eligibility of imported media remains a policy concern pending merged-manifest/APK verification; no data disclosure has been demonstrated.

### Current conclusions
- `ANDROID-IMPORT-RESOURCE-001` remains a low-severity user-mediated resource-exhaustion/hardening candidate; the engine probe and SVG rendering wrapper also lack explicit resource ceilings in the reviewed code.
- `ANDROID-BACKUP-001` remains a backup-policy question pending release artifact verification.
- Project cache cleanup contains meaningful symlink defenses; no confirmed traversal issue found.
- Export cache retention is a cleanup concern only.
- No source patch was made in this pass. No tests, Android build, APK inspection, device/emulator test, malicious media test, SVG stress test, FFmpeg network/protocol test, or storage exhaustion reproduction was run.
- Next: inspect FFmpeg feature/protocol behavior and accepted formats; inspect full project deletion UI/engine path and export cancellation/failure cleanup; inspect Android release manifest merging and backup behavior; then prioritize a configurable streaming import limit and bounded SVG source size with compatibility tests.


### Android project deletion path review
- `ProjectsScreen.delete(project)` first attempts to close the project and then calls `File(project.path).deleteRecursively()`. Project creation uses `app.projectsDir`, which resolves to Android `getExternalFilesDir(null)/Concat` (or private `filesDir/Concat` fallback).
- Project entries are loaded from the engine's recent-project list. The Android UI path reviewed does not show a document picker that accepts arbitrary project-folder paths; however, deletion itself does not independently canonicalize and constrain `project.path` to `app.projectsDir`.
- The path is normally app-generated and stored in app-private engine configuration, so no untrusted remote or ordinary external-app route to control it was found. A malformed/tampered recent-project record could nevertheless make the delete operation target an unintended path if such a record can be introduced (e.g. through local data modification or a future import/restore feature).
- Classification: **DEFENSE-IN-DEPTH PATH-CONTAINMENT GAP**, not a confirmed exploitable vulnerability. Recommended hardening: canonicalize both project root and selected project path; require the selected path to be a strict child of the canonical projects directory (not the directory itself); reject symlink/reparse-point roots; and test sibling-prefix tricks, `..`, absolute outside paths, and symlink cases before calling recursive deletion. Apply equivalent containment checks to duplicate/template operations if their source path can ever be externally influenced.
- No patch made because the intended behavior for projects restored/moved from another app-controlled location has not been confirmed. No Android runtime test was run.

### Latest checkpoint pointer
- This pass's documentation commit: `5f005916e2f2043e1de0411860d56e184dde2142`.


## Follow-up — Android project path provenance (2026-12-24 WIB)

### Files and call chain reviewed
- `android-native/app/src/main/java/app/concat/editor/ui/projects/ProjectsScreen.kt` (blob `10c966382017dbe822c9bb97892b9b86faa5d6a3`).
- `android-native/app/src/main/java/app/concat/editor/api/ConcatApi.kt` (blob `77521f435402ee296dff925c16faec0859f086a7`).
- `src/crates/concat-host/src/projects.rs` (blob `363bd548377acb29367d1995acdc4599b2998dde`).

### Confirmed behavior
- Android `ProjectsViewModel.reload()` calls `app.api.listProjects()`; project cards are created from returned `ProjectInfo.path`.
- Android `ConcatApi.listProjects()` sends `project.list` and maps returned JSON objects directly into `ProjectInfo`. It does not normalize or constrain paths in Kotlin.
- Rust `projects::list(config)` reads the recents JSON and filters entries only by `is_project(Path::new(&entry.path))`. It does not require the path to be inside the Android projects directory.
- Rust `read_recents()` deserializes `recents.json` from the engine config directory; a missing/corrupt file becomes an empty list. The reviewed code does not validate each stored path against an allowed root.
- Android create flow passes `app.projectsDir` to `project.create`, so normally created projects are placed under the app's Concat project directory. This does not establish that every later recents entry is constrained there.
- Android delete calls `File(project.path).deleteRecursively()`; duplicate uses `source.copyRecursively(target)`; save-template and rename/open pass the same path into API calls. These operations trust the path returned from the engine.
- The recents file is in the engine config directory, not inside a project. A path outside the intended root therefore requires local modification/corruption of app config or another trusted/local mechanism that can create such a recents entry. No ordinary remote or untrusted app input path to recents was identified in this review.

### Updated classification
- `ANDROID-PROJECT-DELETE-001`: **DEFENSE-IN-DEPTH / LOCAL-TAMPERING-DEPENDENT PATH-CONTAINMENT GAP**. The source path is not constrained to the app project root before recursive deletion. This is not a demonstrated remote vulnerability, and no exploit was reproduced.
- Related operations have the same trust boundary: duplicate, open/rename and save-template consume the recents path. Duplicate can recursively copy an out-of-root source if a malicious recents entry is present; save-template/open may read an out-of-root project. These are related consequences of the same unvalidated local path provenance, not separate confirmed vulnerabilities.
- Android `projectsDir` uses `getExternalFilesDir(null)/Concat` with a private-files fallback. The actual engine config location and backup/restore behavior were not yet traced, so do not assume whether an attacker can modify `recents.json` without elevated/device-local access.

### Recommended hardening and verification
- Establish an explicit allowed project-root policy at the API/host boundary, not only in the Compose UI.
- Canonicalize both root and target; require target to be a strict descendant of an allowed root (not equal to root); reject symlink/reparse-point roots and unsafe path components. Consider legitimate projects on removable/external volumes before enforcing a single root, because desktop/shared project workflows may intentionally allow arbitrary locations.
- Add tests for sibling-prefix paths, `..`, absolute outside paths, root itself, symlinked project roots, symlink components, and legitimate external project locations.
- Apply equivalent policy to delete, duplicate, open, rename and template-save according to their intended supported path semantics.
- No patch was applied. No unit tests, Android build, device test, malicious-recents test, or exploit reproduction was run.

### Scope note
This follow-up inspects the current fork's checked-out `main` source. It is not by itself proof that every behavior is identical in the official v0.2.14 APK; retain the release-tag/source distinction documented above.


## Follow-up — Android config boundary, FFmpeg and SVG parser review (2026-12-24 WIB)

### Engine config / recents provenance
- `NativeEngineBridge.kt` blob `eeb98f4bbb2697d2de50a88670b8a8a32dd083f4` initializes the native engine with `home = File(context.filesDir, "app.concat.editor")`, passing that path as both engine home/config locations.
- `ConcatApplication.kt` blob `9d6c2fdc47ec40041d6054243407a29fdf63bad9` places new Android projects under `getExternalFilesDir(null)/Concat` (private-files fallback), while imported media is copied into `filesDir/media`.
- This narrows the earlier `ANDROID-PROJECT-DELETE-001` threat model: ordinary third-party Android apps should not be able to edit the private config directory directly. Local privileged access, app data manipulation, or a restore/tampering scenario would be needed. No such scenario was reproduced. Keep as defense-in-depth, not a remote vulnerability.
- Manifest still omits explicit `android:allowBackup`, `fullBackupContent`, and `dataExtractionRules`; target SDK is 35. Android's effective merged manifest and actual backup behavior were not inspected. Because user media is stored in `filesDir/media` and project folders are app-specific external storage, verify whether the intended backup/restore policy includes them. Treat as privacy/retention policy review, not confirmed disclosure.

### FFmpeg import / protocol candidate
- `concat-media/src/probe.rs` blob `07725809d8f56e044b1bbb9c452d1111393d8d43` calls `ffmpeg::format::input(&drawn)` directly; no per-input protocol whitelist, interrupt callback, or explicit probe timeout is visible in this wrapper.
- `concat-media/Cargo.toml` blob `e5586ef486798dcdf810749a9193f33d998635d4` enables FFmpeg codec/filter/format bindings.
- Android FFmpeg build script `src/scripts/ffmpeg-mobile.sh` was reviewed. It configures static FFmpeg and does not pass an explicit `--disable-network` or protocol allowlist flag. This alone does not prove a reachable network request: the exact compiled protocols and demuxer behavior were not tested.
- Potential next test: create a benign local playlist/container that references a controlled HTTP endpoint, make it available through the Android import picker under a supported MIME type/extension, and observe whether import/probe causes an outbound request. Also test redirects, localhost/private-network targets only in a controlled lab. Do not report SSRF unless reproduced and the user-mediated path/impact are established.
- Current classification: `ANDROID-MEDIA-FFMPEG-NET-001` **UNVERIFIED SECURITY TEST CANDIDATE**, not a confirmed finding. No network request, SSRF, local-network access, or hang was reproduced.

### SVG parser / resource bounds
- `concat-media/src/svg.rs` blob `b128fce00080b226db8928f4f1cfd00701da5e98` reads the entire SVG with `std::fs::read` before parsing; no explicit source-byte cap is present.
- Rendering scales the longest side to 3840 pixels and asks `tiny_skia::Pixmap::new` to allocate the resulting raster. Allocation failure returns an error, but there is no explicit source-size, complexity, CPU-time, or aggregate-memory budget in this wrapper.
- `usvg::Options.resources_dir` is set to the SVG's parent directory to support relative placed images. This is intended functionality; traversal/absolute-path behavior and whether external resource references can access files outside that directory were not verified. Do not claim arbitrary file read or external network loading.
- Android's reviewed Photo Picker path may not expose SVG as a selectable visual asset; the cross-platform media crate remains in scope, but Android reachability through current UI is unproven.
- Current classification: `MEDIA-SVG-RESOURCE-001` **RESOURCE-EXHAUSTION HARDENING CANDIDATE**. No malformed SVG crash, excessive allocation, external file read, or network fetch was reproduced.

### Tests / build / status
- Source review only. No FFmpeg build, protocol test, malicious media import, SVG stress test, backup/restore test, Android build, or device/emulator test was run.
- No source patch was made. Findings above remain candidates/hardening observations unless explicitly classified otherwise.


## Follow-up — SVG external-image path resolution (2026-12-24 WIB)

### Dependency version and upstream source verification
- `src/Cargo.lock` pins `usvg 0.48.1` (checksum `977d0a4abdef933f424a99fe09f95576e089b90aebc6f016a3bc813762493e91`); `concat-media/Cargo.toml` requests `resvg = "0.48"`.
- Verified the exact upstream `linebender/resvg` tag `v0.48.1` source:
  - `crates/usvg/src/parser/image.rs`: default string resolver describes local-file loading as enabled by default, resolves the href, checks `path.exists()`, calls `std::fs::read(&path)`, then accepts PNG/JPEG/GIF/WebP/SVG image data.
  - `crates/usvg/src/parser/options.rs`: `get_abs_path()` returns `resources_dir.join(rel_path)`; an absolute path can replace the base path under standard PathBuf join semantics, and `..` components are not constrained here.
  - `crates/usvg/src/parser/mod.rs`: explicitly documents that usvg performs no network requests; nested SVG references ignore external string paths.
- Concat's `src/crates/concat-media/src/svg.rs` sets `resources_dir` to the parent folder of the source SVG and uses `Options::default()`, retaining the default file resolver. This confirms local external-image file reads are possible at the dependency API level; it does not imply HTTP/URL fetches through usvg.

### Updated security assessment
- New issue ID: `MEDIA-SVG-LOCAL-READ-001`.
- Classification: **LOCAL FILE-INCLUSION / INFORMATION-DISCLOSURE CANDIDATE, USER-MEDIATED; ANDROID REACHABILITY UNCONFIRMED**.
- A crafted SVG can reference an absolute local image path or a relative path escaping the SVG folder. If Concat can access that file and it is recognized as PNG/JPEG/GIF/WebP/SVG, the resolver reads it into the SVG tree and the renderer can incorporate it into the generated PNG. This could disclose the contents of local image files through preview/export when a user opens an attacker-supplied SVG.
- This is not arbitrary byte exfiltration: the resolver only accepts recognized image formats, and no network request is made by usvg. The realistic impact is limited to image content that the Concat process can read.
- Android UI uses `PickMultipleVisualMedia(ImageAndVideo)` for ordinary visual imports; SVG exposure in the Android system Photo Picker is not established. The media crate is shared with desktop builds, where file-path based SVG import is more likely reachable. Do not claim this is exploitable on Android until a supported Android import route is demonstrated.
- Existing SVG tests verify a legitimate relative sibling image is rendered, but do not test absolute paths, `..` traversal, symlink escapes, or rejection of out-of-directory resources.
- No exploit PoC, malicious SVG, local file disclosure, Android picker test, or rendered output demonstrating disclosure was run. Therefore this remains a confirmed unsafe resolver behavior in the dependency configuration, but a candidate application-level vulnerability pending end-to-end reachability/impact validation.

### Recommended remediation
- Replace the default `ImageHrefResolver` string handler with a custom resolver that only permits canonicalized image paths strictly below the canonical SVG resource directory; reject absolute paths and traversal. Canonicalization must account for symlinks and race conditions; a lexical `starts_with` check is insufficient.
- If compatibility requires external placed images, provide an explicit import-time allowlist/copy policy that imports approved sibling assets into a controlled project media directory, rather than allowing arbitrary process-readable paths.
- Add tests for sibling image success, `../` traversal rejection, absolute path rejection, symlink escape rejection, nested SVG external references, and valid data URLs.
- Do not silently disable all placed images without checking product compatibility: the existing `a_picture_named_beside_the_svg_is_drawn` test establishes that sibling-image support is intentional.

### FFmpeg protocol note
- Upstream usvg v0.48.1 explicitly says it does not perform network requests for SVG image hrefs. This closes the SVG-based HTTP-fetch hypothesis only; it does not settle the separate FFmpeg demuxer/protocol candidate in `ANDROID-MEDIA-FFMPEG-NET-001`.


## Follow-up — Android picker reachability, FFmpeg protocols, and backup defaults (2026-12-24 WIB)

### Android SVG reachability narrowed
- `EditorScreen.kt` uses `PickMultipleVisualMedia(50)` for visual media and launches it with `PickVisualMedia.ImageAndVideo`; overlays and replacement visuals use the same Photo Picker family.
- Audio uses `OpenMultipleDocuments()` with MIME filter `audio/*`; replacement sound uses the same audio filter.
- `EditorViewModel.copyIn()` copies the selected ContentResolver stream into app-private `app.mediaDir`, preserving a sanitized display-name suffix, then calls the media import API.
- No SVG-specific Android picker/import path was found in the reviewed UI. Therefore `MEDIA-SVG-LOCAL-READ-001` is **not currently demonstrated reachable through ordinary Android visual/audio picker flows**. Desktop/native file-dialog reachability remains to be reviewed. Do not describe this as a confirmed Android exploit.

### FFmpeg network/protocol exposure: evidence strengthened
- `src/scripts/ffmpeg-mobile.sh` builds FFmpeg 8.1.4 and passes a common configuration without `--disable-network`, `--disable-protocols`, or an explicit protocol allowlist. It also does not selectively disable HLS/HTTP protocols.
- `concat-media/src/probe.rs` calls `ffmpeg::format::input(&drawn)` directly. `concat-media/src/ffi.rs` initialises FFmpeg and configures logging only; no `protocol_whitelist`, `rw_timeout`, or interrupt callback setup was found in the reviewed file.
- The Android manifest declares `INTERNET`.
- Official FFmpeg protocol documentation states that supported protocols are enabled by default at build time and all protocols are allowed by default at input unless constrained by `protocol_whitelist`. See FFmpeg Protocols documentation: https://ffmpeg.org/ffmpeg-protocols.html.
- The Android import UI's audio picker filters by `audio/*`. A provider that advertises a playlist as an audio MIME type could potentially make a playlist selectable; the copied filename suffix is derived from the provider's display name and retained by `copyToMediaDirectory()`. Whether stock providers expose M3U8 playlists under an `audio/*` MIME type is **not established**.
- New issue ID: `ANDROID-MEDIA-FFMPEG-NET-001` remains a **USER-MEDIATED NETWORK-ACCESS / SSRF TEST CANDIDATE**, not a confirmed vulnerability. A controlled test must show: playlist can be selected through supported picker; FFmpeg recognises it; and import causes an outbound request to a controlled endpoint. A second controlled test can verify whether private/local IP destinations are reachable. No endpoint should be probed without explicit authorization.
- No runtime test, APK inspection, FFmpeg protocol listing, packet capture, or malicious playlist reproduction was performed. The exact linked FFmpeg build's enabled protocols remain unverified, despite the configuration strongly indicating network support is not disabled.

### Android backup default and user-media implications
- Reviewed `android-native/app/src/main/AndroidManifest.xml`: the `<application>` element omits `android:allowBackup`, `android:fullBackupContent`, and `android:dataExtractionRules`.
- Recursive source tree contains only `android-native/app/src/main/res/xml/file_paths.xml`; no backup-rules or data-extraction-rules XML exists in app main resources.
- `android-native/app/build.gradle.kts` targets SDK 35, has a single main app source set and release build type, and no app-specific manifest overlay was found in the reviewed source tree. The final merged manifest and packaged APK were not built/inspected.
- Android's official documentation says `android:allowBackup` defaults to `true`; apps targeting API 23+ participate in Auto Backup by default. Android 12+ device-to-device migration behavior can vary by manufacturer. References: https://developer.android.com/identity/data/autobackup and https://developer.android.com/guide/topics/manifest/application-element.html.
- App-imported media is copied into app-private `filesDir/media`; project directories are under app-specific external storage (or private fallback). In the absence of exclusion rules, these are candidates for inclusion in app backup/restore according to Android backup behavior.
- Issue ID: `ANDROID-BACKUP-001` upgraded from an open question to a **CONFIRMED SOURCE-LEVEL DEFAULT-BACKUP CONFIGURATION / PRIVACY-POLICY REVIEW ITEM**. It is not a cross-app disclosure: backups are handled by Android's backup infrastructure and account/device settings. The product owner must decide whether user media/projects should migrate to new devices or be excluded. Recommend explicit `dataExtractionRules` (and legacy `fullBackupContent` if required for supported OS versions) with documented include/exclude policy; do not blindly disable all backups if project continuity is desired.
- No backup/restore, cloud backup, D2D migration, merged-manifest, or APK test was run. Do not claim that a particular user's content has actually been uploaded/backed up.

### Status / limitations
- No source patch or test was made in this follow-up.
- Android SVG picker route remains unconfirmed; desktop SVG path remains to inspect.
- FFmpeg network capability is supported by build configuration and official defaults, but playlist selection and outbound access are not reproduced.
- Backup defaults are clear from the source manifest and Android documentation, but actual packaged merge and runtime backup contents remain unverified.


## Desktop SVG import and local image-resource resolution — 2026-12-24 follow-up

- Scope verified against the exact upstream `v0.2.14` tag as well as the fork `main` source for the corresponding files; the relevant SVG/import flow is present in both.
- `src/crates/concat/src/lib.rs`: `IMPORT_MEDIA_EXTENSIONS` includes `svg`; the editor Import dialog routes selected paths to `MediaMsg::Import`. The File menu's `import` action calls `pick_files_then(..., None, ...)`, so it has no extension filter. Desktop drag-and-drop also routes dropped files to `MediaMsg::Import`; launch-screen drops retain regular files and import them after project creation.
- `src/crates/concat/src/panes/media_bin.rs`: `MediaMsg::Import` calls `concat_host::media::probe()` for each supplied path on a worker. `src/crates/concat-host/src/media.rs` delegates to `concat_media::probe()`. `src/crates/concat-media/src/probe.rs` calls `crate::svg::readable(path)` before FFmpeg opens the generated drawing.
- `src/crates/concat-media/src/svg.rs`: `readable()` reads the selected SVG and `draw()` uses `resvg::usvg::Options::default()` while setting `resources_dir` to the SVG's parent directory.
- Exact lockfile dependency: upstream `v0.2.14` `src/Cargo.lock` pins `usvg 0.48.1`. Verified upstream `linebender/resvg` tag `v0.48.1`: `crates/usvg/src/parser/image.rs` default string resolver treats the href as a local path, checks `path.exists()`, reads it using `std::fs::read()`, and accepts recognized raster image formats; source comments explicitly say local files are allowed by default and usvg makes no network requests. `options.rs::get_abs_path()` joins the href to `resources_dir`; absolute paths and `..` traversal are not constrained by Concat's wrapper.
- Finding `MEDIA-SVG-LOCAL-READ-001` status upgraded to **CONFIRMED SOURCE-LEVEL REACHABILITY + LOCAL IMAGE FILE READ; END-TO-END DISCLOSURE IMPACT NOT REPRODUCED**. An untrusted SVG opened by the user through desktop Import, unfiltered File-menu Import, or drag-and-drop can request a local image path outside its own folder; the renderer can load that image and incorporate its pixels into the SVG's rendered PNG. This is a user-mediated local file inclusion path. It is not arbitrary file read: only formats recognized as images by usvg's resolver are rendered. No network fetch via usvg. Potential confidentiality impact depends on whether the rendered image/preview/export is subsequently observed or shared; no automatic exfiltration is established.
- Android ordinary picker reachability remains unproven: its visual picker is images/videos and audio picker is `audio/*`; no SVG-specific route found.
- No malicious SVG proof-of-concept, runtime local-file read, rendered disclosure, exported disclosure, symlink escape test, or device/desktop test has been run. No patch or test was applied.
- Recommended remediation: replace default `resolve_string` with a custom resolver that canonicalizes the SVG resource root and target, rejects absolute paths and traversal, resolves symlinks before enforcing strict-child containment, then reads only supported image files. Preserve legitimate sibling image support. Add tests for sibling-image success, `../` traversal rejection, absolute path rejection, symlink escape rejection, and supported image rendering. Consider a source SVG byte cap and render-time/resource budget separately.
- Source links: `https://github.com/jub0t/Concat/blob/v0.2.14/src/crates/concat/src/lib.rs`, `https://github.com/jub0t/Concat/blob/v0.2.14/src/crates/concat/src/panes/media_bin.rs`, `https://github.com/jub0t/Concat/blob/v0.2.14/src/crates/concat-media/src/svg.rs`, `https://github.com/linebender/resvg/blob/v0.48.1/crates/usvg/src/parser/image.rs`, `https://github.com/linebender/resvg/blob/v0.48.1/crates/usvg/src/parser/options.rs`.
- Session status: source audit only; no exploit reproduction, source patch, build, automated tests, APK/desktop binary validation, or CI success claimed.

- Additional rendering-path verification: `src/crates/concat-media/src/decode.rs` `Decoder::open()` also calls `crate::svg::readable(path)` before FFmpeg opens the picture. Therefore the same SVG resolver is used not only during initial probe/import but again when decoding frames for preview/export. The SVG source path remains the project media path, so a later decode can repeat the external-image resolution. This strengthens the reachable dataflow; it still does not establish that an attacker receives the output automatically.


## Desktop SVG reachability and Wayland drop resource review — 2026-12-24 (WIB)

### Desktop SVG import reachability (confirmed source path; impact not reproduced)
- Sources: `src/crates/concat/src/lib.rs`, `src/crates/concat/src/panes/media_bin.rs`, `src/crates/concat-host/src/media.rs`, `src/crates/concat-media/src/probe.rs`, `src/crates/concat-media/src/svg.rs`.
- Desktop `IMPORT_MEDIA_EXTENSIONS` explicitly includes `svg`; `Editor.on_import_media` calls `host::pick_files_then`, then routes selected paths to `MediaMsg::Import`.
- Desktop drag-and-drop routes paths to the same `MediaMsg::Import` path (or start-screen pending media import); `MediaMsg::Import` calls `concat_host::media::probe`, which calls `concat_media::probe`, which calls `svg::readable` for `.svg`/`.svgz` paths.
- Therefore `MEDIA-SVG-LOCAL-READ-001` is now **CONFIRMED REACHABLE THROUGH THE DESKTOP IMPORT FLOW AT SOURCE LEVEL**, unlike Android's reviewed Photo Picker/audio flows. The underlying resvg/usvg resolver behavior and ability to reference absolute/parent-traversal local image paths were previously verified at dependency source level.
- A crafted SVG can potentially cause Concat to read supported image files accessible to the process and incorporate them into the rendered SVG preview/export. This remains a **local-file disclosure candidate, user-mediated**, not a demonstrated disclosure. No crafted SVG PoC, secret-file read, screenshot/export leak, or desktop runtime test was performed.
- The standard Import Media dialog filter includes `svg` but omits `svgz`; drag-and-drop passes dropped paths to the common import path without that picker filter. `svgz` remains handled by `svg::is_svg` if passed through another supported path.
- Remediation remains: restrict external image resolution to canonicalized resources strictly inside the SVG's resource directory; reject absolute paths and traversal/symlink escapes; preserve legitimate sibling-image support. Add tests for sibling success, `../`, absolute paths, symlink escapes, and nested SVG references.

### Wayland drag-and-drop input size (source-level resource-exhaustion hardening candidate)
- Source: `src/crates/concat/src/wayland_drop.rs`.
- Native Wayland listener accepts `text/uri-list`; on drop, `receive()` reads the pipe in 4 KiB chunks into an unbounded `Vec<u8>` and then parses every line into a `Vec<PathBuf>`.
- `SOURCE_MS = 2000` is used as a `poll()` timeout for each read iteration, not as a total transfer deadline. A producer that continues supplying data before each timeout can cause unbounded allocation/time; there is no cumulative byte cap, URI count cap, or total deadline in the reviewed function.
- Parsed paths are passed to the window drop handler and then imported/probed. This requires a local drag-and-drop interaction and a Wayland data source; it is not a remote network attack and no reproduction or memory exhaustion was performed.
- Classification: **LOCAL USER-MEDIATED RESOURCE-EXHAUSTION / HARDENING CANDIDATE**, not a confirmed exploitable vulnerability. Recommend cumulative byte limit (e.g. a conservative fixed maximum), URI count/path length caps, and one absolute deadline; stop reading and reject the entire offer when exceeded. Add tests for oversized list, too many entries, malformed URI, and a slow/continuous producer.

### Scope and test status
- These desktop observations are from the current fork `main` source tree. Do not backdate them to upstream APK v0.2.14 unless exact-tag source is independently checked.
- No patch applied; no compilation, unit tests, desktop runtime, Wayland compositor test, SVG exploit reproduction, or export disclosure test performed.


## Wayland URI-list and desktop import batch limits — 2026-12-24 (WIB)

- Rechecked `src/crates/concat/src/wayland_drop.rs::receive()` and `paths_in()`: `receive()` copies every 4 KiB read into `Vec<u8>` until EOF or a `poll()` call returns <= 0. `SOURCE_MS = 2000` is supplied anew on each `poll()`, so it is an inactivity timeout per wait, not a cumulative deadline. Continuous data arriving within each wait can keep the operation alive and grow memory without a total byte ceiling.
- `paths_in()` then allocates a `Vec<PathBuf>` from every non-empty `file:` URI line; no URI count, line length, or decoded path length cap is present. Existing unit tests cover normal file URIs and malformed percent escapes only, not oversized lists, large counts, or slow continuous writers.
- `src/crates/concat/src/lib.rs` forwards Wayland dropped paths to the same `MediaMsg::Import` route. `src/crates/concat/src/panes/media_bin.rs` iterates the full path vector and collects one probe result per path without a batch-count limit. The native desktop `DropHandler.pending` also accumulates dropped paths before dispatch. This is a local drag/drop resource-exhaustion hardening area; it requires a local drop/provider interaction, and no memory exhaustion or hang was reproduced.
- Classification remains **LOCAL USER-MEDIATED RESOURCE-EXHAUSTION / HARDENING CANDIDATE**, not a confirmed exploitable vulnerability. The clearest missing controls are a cumulative URI-list byte cap, maximum URI count and per-path length, one absolute receive deadline, and a maximum imported-file batch size. Rejection should be explicit and avoid partially importing an oversized batch.
- No source patch, unit test execution, Wayland compositor reproduction, desktop runtime test, or build was performed.


### Follow-up: desktop batch import and FFmpeg network-capability review — 2026-12-24

#### Desktop import batch
- Current fork source: `src/crates/concat/src/panes/media_bin.rs`, blob `c38e9866cba875ffe33e8fe7ed4a0906565f25d2`.
- `MediaMsg::Import(Vec<PathBuf>)` accepts the full vector. The handler spawns one worker and maps `media::probe()` over every path, collects all results into a vector, then applies all successful imports as one batch. No maximum path count, aggregate byte budget, per-file probe deadline, or bounded concurrency/batch chunking is visible in this handler.
- Desktop import sources include filtered Import Media dialog, unfiltered File > Import action, and platform drag/drop forwarding. This confirms the unbounded batch reaches the probe layer from ordinary user-mediated desktop UI.
- Classification remains **LOCAL USER-MEDIATED RESOURCE-EXHAUSTION / HARDENING CANDIDATE**. It is not a demonstrated denial of service; actual impact depends on file count, file contents, available memory/CPU, and the worker executor.
- Recommendation: cap count and aggregate estimated bytes at the UI/host boundary; process bounded chunks with cancellation and an overall deadline; reject over-limit batches clearly. Keep separate limits for SVG parsing and FFmpeg probing.

#### FFmpeg network-capability review
- Current fork Android build script: `src/scripts/ffmpeg-mobile.sh`, blob `4ac23b9a46df8827d0f299a00fcbdcebf8c8a967`. It pins FFmpeg 8.1.4 by default and does not pass `--disable-network`, `--disable-protocols`, a protocol allowlist, or `--disable-demuxers` to configure.
- Current fork macOS build script: `src/scripts/ffmpeg-macos.sh`, blob `3e13b2414e349cdae279c71aad92c5d1205cba0a`. It likewise does not disable network protocols or demuxers.
- `src/crates/concat-media/src/probe.rs`, blob `07725809d8f56e044b1bbb9c452d1111393d8d43`, passes the supplied path directly to `ffmpeg::format::input(&drawn)`; no explicit `protocol_whitelist`, network-disable option, interrupt callback, or probe deadline is visible at this call.
- Desktop File > Import passes no extension filter (`src/crates/concat/src/lib.rs)); media import calls `MediaMsg::Import` and then `concat_host::media::probe`. Thus an arbitrary local playlist/container path can reach FFmpeg's format probing through a normal user action.
- FFmpeg's official protocol documentation says all supported protocols are enabled by default unless disabled at build time, and documents `protocol_whitelist`; its format documentation says demuxers are enabled by default unless disabled. Sources consulted: FFmpeg Protocols Documentation and Formats Documentation (web refs `turn701364search0`, `turn701364search6`).
- Finding ID: `MEDIA-FFMPEG-REMOTE-RESOURCE-001`.
- Classification: **USER-MEDIATED NETWORK-ACCESS / SSRF CANDIDATE; NOT CONFIRMED**. A malicious playlist selected by the user may cause FFmpeg to request referenced network resources during probe, depending on demuxer/protocol behavior and build. This could include unintended internal endpoints, but no request to localhost/private networks, redirect behavior, or data exfiltration has been demonstrated. A user must first select/drop the crafted local file; no remote attacker-to-import route has been established.
- Android UI's reviewed audio picker uses `OpenMultipleDocuments()` with `audio/*`, while visual picker is image/video only; normal Android picker reachability for playlist files remains unconfirmed. The Android build's protocol capability alone does not establish Android UI reachability.
- Required validation before reporting as vulnerability: use a controlled local HTTP listener and a harmless test playlist referencing only that listener; import it through the desktop unfiltered File > Import path; observe whether probe sends a request; record exact FFmpeg build/protocols; then test redirect handling only against controlled endpoints. Do not probe real internal/private targets.
- Recommended mitigation: explicitly restrict protocols for untrusted media probe (typically local file only unless remote media is a deliberate feature), restrict demuxers where compatible, set an interrupt/deadline and size limits, and add regression tests for nested playlist references. Validate compatibility with legitimate media formats before enforcing.
- No runtime network request test, SSRF reproduction, exploit PoC, patch, build, or test was performed.



### Scope adjustment and Android/Windows-focused review — 2026-12-24

#### Audit scope
- Owner requested focus on Android and Windows because Concat is for personal use, not public distribution.
- Going forward, prioritize Android and Windows source paths, runtime behavior, import/export, storage, updater, and local data safety.
- Do not spend time building or testing macOS/Linux-specific code. Review shared code only when it materially affects Android/Windows or is quick and important.
- This is a scope/prioritization change, not a claim that all other platforms have been audited.

#### Windows drag/drop and media import
- `src/crates/concat/src/platform.rs`, blob `ee7a893eb0b6e446416e0c201a98b7ada4b447cf`: Windows uses winit `WindowEvent::DroppedFile`; every dropped path is appended to `DropHandler.pending`, and `about_to_wait()` drains the whole vector to the app callback.
- `src/crates/concat/src/panes/media_bin.rs`, blob `c38e9866cba875ffe33e8fe7ed4a0906565f25d2`: `MediaMsg::Import` probes every path and collects all results; no count/aggregate-size/deadline cap at this layer.
- File > Import has no extension filter in `src/crates/concat/src/lib.rs`; the Import Media dialog has a media extension filter.
- This confirms the desktop batch-import hardening concern applies to Windows (not just the earlier Wayland path). It remains a **local user-mediated resource-exhaustion candidate**, not a demonstrated crash or vulnerability.
- Personal-use context lowers exposure to untrusted remote attackers, but a large accidental selection or malformed media file can still affect the owner's own app/data.

#### Windows Clear Cache / reparse-point review
- `src/crates/concat-host/src/projects.rs`, blob `363bd548377acb29367d1995acdc4599b2998dde`: `clear_cache()` rejects a cache root that is a symlink or Windows reparse point. Recursive `sweep_dir()` uses `DirEntry::file_type()` and only recurses when `file_type.is_dir()`; otherwise it removes the entry as a file.
- Rust standard-library source/docs consulted: `DirEntry::file_type()` does not follow symlinks; Windows implementation classifies name-surrogate reparse points (including directory symlinks/junction-style mount points) as symlink-like, not ordinary directories. Web refs: `turn683914search0`, `turn683914search1`.
- Source-level assessment: **no junction-following path found in the reviewed cache sweep**. A reparse entry should not be recursed into as a normal directory; removal may fail safely for some directory reparse types, but should not traverse the target.
- This is not a runtime Windows confirmation. No junction/reparse fixture was created, no deletion test was run on Windows, and no patch is indicated from current evidence.
- Existing Rust tests include Unix symlink-root coverage, but the reviewed test suite does not show a Windows junction-specific test. A Windows regression test would be useful but is lower priority than Android/Windows media import limits and FFmpeg probing.

#### Windows installer/updater spot check
- `src/crates/concat-host/src/updates.rs`, blob `1146888a91c9a28a5932b8bf998ffb1cf87992c6`: Windows installer selection distinguishes Setup via adjacent `unins000.exe` and MSI via Program Files location. Package names are rejected if empty, dot-prefixed, or containing slash, backslash, or colon; the check is repeated at download boundary. Staging folder refuses a symlink/reparse-point final component. Downloaded package SHA-256 is checked against release manifest before launch.
- Windows Setup launch invokes the downloaded package directly; MSI launch invokes `msiexec /i <package>`. This is the intended install flow. Integrity still relies on the HTTPS-delivered GitHub release manifest and the repository/release publishing account; no independent signature verification of the manifest was found in this spot check.
- No installer was run, no update package downloaded, no Windows UAC/elevation behavior tested, and no code patch/build performed.
- Given personal-use scope, updater supply-chain review remains lower priority unless the user relies on in-app self-updates.

#### Next Android/Windows priorities
1. Android: establish practical limits for ContentResolver import copying and FFmpeg probe; test only with benign oversized/slow local fixtures if device/emulator access becomes available.
2. Windows: controlled local HTTP listener test for whether an imported playlist triggers FFmpeg network access; no real internal/private target probing.
3. Both: validate SVG local-image resource resolution with benign fixture files and confirm whether the rendered preview/export exposes the referenced image.
4. Windows: add focused regression coverage for junction/reparse behavior only if a Windows runtime/test environment is available.
- No new vulnerability was reproduced; no code patch, build, or runtime test was performed in this scope pass.



### Android/Windows follow-up: import boundaries and Windows updater integrity — 2026-12-24

#### Android selected-file copy
- Current source `android-native/app/src/main/java/app/concat/editor/ui/editor/MediaImport.kt`, blob `a6b0320ab1dee908befc832c1743cdf4a21d49e4`.
- `copyToMediaDirectory()` sanitizes display names, creates a unique temp file in app-private media storage, streams input in 1 MiB chunks, checks coroutine activity between reads, and deletes its own partial file on failure/cancellation.
- The copy loop has no maximum bytes per file, aggregate import quota, free-space preflight, or read-time deadline. A provider stream that keeps returning data can continue filling private storage while the operation remains active.
- Existing UI limits picker selection count (Photo Picker multi-select count differs by action; audio OpenMultipleDocuments path is separate). A count limit does not bound each file's byte size.
- Classification: **ANDROID USER-MEDIATED STORAGE-EXHAUSTION / HARDENING CANDIDATE**. The user must select a content URI; no remote attacker path is established. No oversized or slow ContentProvider fixture, storage exhaustion, crash, or runtime test was performed.
- Recommendation: enforce per-file and aggregate byte ceilings while copying; check available space where practical; expose cancellation; clean up partial files on all failure paths (already implemented); separately bound FFmpeg probe time and parsed media complexity.

#### Windows drag/drop confirmation
- Current source `src/crates/concat/src/platform.rs`, blob `ee7a893eb0b6e446416e0c201a98b7ada4b447cf`.
- Windows `WindowEvent::DroppedFile(path)` appends every path to `DropHandler.pending`; `about_to_wait()` drains the entire vector to the callback. This is not Wayland-only: the batch-import candidate applies to Windows too.
- The media-bin handler `src/crates/concat/src/panes/media_bin.rs`, blob `c38e9866cba875ffe33e8fe7ed4a0906565f25d2`, probes every path then collects all results. No cap is visible at either point.
- Classification remains **LOCAL USER-MEDIATED RESOURCE-EXHAUSTION / HARDENING CANDIDATE**, not a demonstrated denial of service. No test was run.

#### Windows updater: integrity and remaining limits
- Current updater source `src/crates/concat-host/src/updates.rs`, blob `1146888a91c9a28a5932b8bf998ffb1cf87992c6`; downloader `src/crates/concat-host/src/models.rs`, blob `3e9ab682d5f26757572b8b5516d9684163abf3fe`.
- Package filenames are validated at manifest parsing and again at download boundary; separators, drive/ADS colon, dot-prefixed and empty names are rejected.
- Update staging folder rejects a symlink/reparse-point final component. Partial package is opened without following final reparse point, and Windows hard-link count is checked. Downloaded package is SHA-256 verified before launch.
- The SHA-256 and URL are both obtained from the HTTPS GitHub release manifest (the same trust root). No independent signed manifest/signature verification is visible in the reviewed path. This is a supply-chain trust assumption, not a standalone vulnerability in the normal trusted-release model.
- Downloader uses 20-second connect and 30-second read timeouts and streams in 64 KiB chunks. However, package `bytes` is used as an estimate/progress value; received bytes are not visibly capped to that expected size. A compromised/misconfigured release asset endpoint could consume excessive disk before digest mismatch is detected.
- Classification: **LOW-PRIORITY DISK-RESOURCE HARDENING CANDIDATE** for personal-use Windows updater. Add a hard maximum package size and abort if streamed bytes exceed manifest bytes (with explicit tolerance only if protocol semantics require it). Do not treat this as a confirmed remote exploit; successful attack requires trusted update metadata/asset delivery to be compromised or otherwise misdirected.
- No Windows update was downloaded or installed; no Windows reparse/hard-link fixture was run; no package-size-overrun test, build, or runtime test was performed.

#### Current priority ordering (Android + Windows only)
1. Windows controlled HTTP playlist import test to establish or reject FFmpeg network requests.
2. Windows SVG fixture test to establish actual local-image rendering/disclosure.
3. Android per-file/aggregate import byte limits and FFmpeg probe resource limits.
4. Windows batch import count/size/deadline limits.
5. Windows updater package-size ceiling (lower priority for a personal install).
- macOS/Linux-specific build and runtime work remains out of scope unless a shared-code issue directly affects Android or Windows.

## Follow-up — exact SVG resolver behavior and decode-path confirmation (2026-12-24 WIB)

- Re-fetched current fork `main` source:
  - `src/crates/concat-media/src/svg.rs` `b128fce00080b226db8928f4f1cfd00701da5e98`
  - `src/crates/concat-media/src/probe.rs` `07725809d8f56e044b1bbb9c452d1111393d8d43`
  - `src/crates/concat-media/src/decode.rs` `60c19c9a29b9938de072707ddc9fd5c1e6b47adb`
- Independently fetched the exact locked dependency source from `linebender/resvg` tag `v0.48.1`: `crates/usvg/src/parser/image.rs`, blob `35a908b9bdd580aa9f6f636d3350299d936f4811`.
- Exact dependency implementation confirms:
  - `ImageHrefResolver::default_string_resolver()` is the default resolver.
  - It calls `opts.get_abs_path(Path::new(href))`, checks `path.exists()`, then calls `std::fs::read(&path)`.
  - It accepts supported image formats (JPEG, PNG, GIF, WebP, SVG/SVGZ) and rejects non-image file data.
  - The source comment explicitly states local-file loading is allowed by default and usvg does not make network requests.
- In Concat `svg.rs::draw()`, `resources_dir` is set to the parent of the selected SVG, and `Options::default()` retains that default resolver. No canonicalization, containment check, absolute-path rejection, or `..` traversal rejection is applied in Concat's wrapper.
- `probe.rs::probe()` calls `svg::readable()` before FFmpeg opens the rendered PNG. `decode.rs::Decoder::open()` also calls `svg::readable()` and then opens the returned `drawn` path. Thus both import/probe and later decode/preview/export processing use the same external-image resolver.
- Finding `MEDIA-SVG-LOCAL-READ-001` remains **CONFIRMED SOURCE-LEVEL LOCAL IMAGE FILE READ / USER-MEDIATED; OUTPUT DISCLOSURE NOT REPRODUCED**. An SVG selected/opened by the user can name an absolute or parent-traversal path to a supported local image outside its own directory; usvg reads that image and makes its pixels available to the rendered SVG. This is not arbitrary file read, does not establish access to non-image secrets, and does not automatically transmit data over a network.
- Security impact for a personal-use installation depends on whether the user opens an untrusted SVG and whether the resulting preview/export is exposed to someone else. The most immediate impact is local embedding/display of an image the SVG author should not be able to reference outside its resource folder.
- Recommended fix unchanged: custom resolver with canonicalized root and target, reject absolute paths and traversal, resolve symlinks before strict-child containment, allow only supported image formats, and preserve legitimate sibling-image references. Regression tests: sibling success, `../` rejection, absolute path rejection, symlink escape rejection, and nested SVG behavior.
- **Validation limits:** source-level confirmation only. No Windows runtime test, crafted SVG PoC, local image fixture, preview/export inspection, symlink test, patch, build, or test execution was performed. Do not call this an end-to-end exploit reproduction.

## Follow-up — Windows FFmpeg binary provenance and protocol validation limits (2026-12-24 WIB)

- Rechecked `src/crates/concat-media/Cargo.toml`: FFmpeg is linked through `ffmpeg-the-third`; desktop builds use FFmpeg development libraries on the machine or `FFMPEG_DIR` rather than a Concat-owned Windows configure script.
- Rechecked `scripts/ci/deps.lock` (blob `6f122941d37e47236c574a632f72122dc83ed195`): the repository pins BtbN FFmpeg LGPL shared packages for Windows x64 and Windows ARM64 from the `autobuild-2026-09-30-13-08` release. The Windows x64 archive is `ffmpeg-n8.1.3-9-g29e619e767-win64-lgpl-shared-8.1.zip`, SHA-256 `3e47bda1607740550141e37c0e49d1e5182b34699f15adfd137ee266d346811a`; Windows ARM64 archive SHA-256 is `7674d11915c95c8f65eeec36b329917c3023f6bae5786549cc47aed52cc1cea7`.
- This establishes which third-party FFmpeg package the current repository's dependency lock intends to use, but the Concat repository does not record the exact FFmpeg configure flags for that external build in the reviewed lock entry. Do not infer from the package name or version alone that every network protocol is enabled in the actual DLLs.
- Android's own FFmpeg build script (`src/scripts/ffmpeg-mobile.sh`, blob `4ac23b9a46df8827d0f299a00fcbdcebf8c8a967`) configures FFmpeg 8.1.4 without `--disable-network`, `--disable-protocols`, or a protocol allowlist. Windows uses the pinned external BtbN shared build; exact enabled protocols still require inspecting the actual binary configuration or a controlled runtime test.
- `MEDIA-FFMPEG-REMOTE-RESOURCE-001` therefore remains a **USER-MEDIATED NETWORK-ACCESS CANDIDATE, NOT CONFIRMED** for Windows. The source-level import path is reachable, but no Windows network request, private-address access, or SSRF behavior has been reproduced.
- Next validation remains a benign playlist referencing only a controlled HTTP listener, imported through Windows File > Import. Prefer recording the actual FFmpeg library configuration (`avformat_configuration()` or equivalent build metadata) alongside observed listener requests. Do not probe third-party or private network targets.
- No Windows FFmpeg binary was downloaded/executed, no runtime test, build, or patch was performed in this pass.

## Follow-up review — Windows FFmpeg import/network boundary (2026-12-24 WIB)

### Source facts reviewed
- `src/crates/concat-media/src/probe.rs` (blob `07725809d8f56e044b1bbb9c452d1111393d8d43`): `probe()` calls `ffmpeg::format::input(&drawn)` directly after SVG preprocessing. No per-input FFmpeg options, protocol allowlist, format allowlist, interrupt callback, or explicit probe deadline are configured at this call site.
- `src/crates/concat-media/Cargo.toml` (blob `e5586ef486798dcdf810749a9193f33d998635d4`): FFmpeg wrapper enables the `format` feature; no wrapper-level security feature or protocol restriction is configured here.
- `scripts/ci/deps.lock` (blob `6f122941d37e47236c574a632f72122dc83ed195`): Windows x64 and ARM64 builds use BtbN FFmpeg 8.1.3 LGPL shared archives, pinned by URL and SHA-256. The lockfile does not record the archive's configure flags or a `--disable-network` / `--disable-protocols` guarantee.
- `scripts/ci/fetch.sh` (blob `8bfda8439eade612d38c44dc89089482701ec53d`): verifies downloaded dependency bytes against the pinned SHA-256; this establishes byte consistency with the repository lock, not which protocols were compiled into that binary.
- The Windows desktop import entry points and unrestricted File > Import / drag-drop route were reviewed in earlier sections of this checkpoint. A user-selected local playlist/container can therefore reach the same probe call without an application-level extension allowlist on the File > Import route.

### FFmpeg behavior and assessment
- FFmpeg's official protocol documentation says supported protocols are enabled by default at build time unless disabled, and that `protocol_whitelist` can constrain input protocols. This is generic FFmpeg behavior, not direct inspection of the exact BtbN archive's build configuration.
- Consequently, the prior network-access hypothesis is strengthened but remains **NOT RUNTIME-CONFIRMED FOR THE PINNED WINDOWS BINARY**. A crafted, user-selected playlist (for example an HLS/M3U8 or another demuxer-supported manifest) may cause FFmpeg to request referenced resources while probing. No request to localhost, a private network, or an external endpoint has been demonstrated.
- Classification: **USER-MEDIATED NETWORK-ACCESS / SSRF-LIKE CANDIDATE; exact packaged protocol support and reachability still unverified**. It is not evidence of an unauthenticated remote attacker path, and no data exfiltration has been shown.
- Recommended controlled validation: on a Windows test machine, use a harmless playlist referencing only a test HTTP listener bound to loopback and observe whether importing the playlist causes a request. Do not test against real private-network services or third-party endpoints.
- Recommended hardening: open untrusted media with a narrowly scoped protocol allowlist (normally local file input only, with only explicitly required nested protocols), set bounded probe/analyze sizes and a deadline/interrupt callback, and reject playlist/container types that are not needed by the product. Validate nested-protocol behavior so a playlist cannot escape the intended allowlist.
- No Windows runtime test, binary `-buildconf` inspection, malicious playlist test, network capture, patch, build, or automated test was performed in this review.

### Evidence and confidence
- Confirmed: direct FFmpeg input call with no visible per-call protocol restrictions; pinned Windows FFmpeg archive identity/hash; generic FFmpeg default protocol behavior documented upstream.
- Not confirmed: exact protocol set in the pinned BtbN archive; whether a specific playlist format is accepted by this exact build; whether probe initiates a network request; whether a request can reach sensitive services or disclose data.


## Release-tag cross-check — FFmpeg probe boundary (2026-12-24 WIB)

- Retrieved the exact upstream release-tag files directly from `jub0t/Concat@v0.2.14`, rather than assuming the fork's current `main` matches the installed release:
  - `src/crates/concat-media/src/probe.rs`: `probe()` invokes `ffmpeg::format::input(&drawn)` after SVG preprocessing. No per-input FFmpeg options, protocol allowlist, format allowlist, interrupt callback, or explicit probe deadline is configured at this call site.
  - `src/crates/concat-media/Cargo.toml`: `ffmpeg-the-third` enables `format` and other media features; it does not configure protocol restrictions.
  - `src/crates/concat/src/panes/media_bin.rs`: desktop import worker maps over every selected/dropped path and calls `media::probe()`; no per-batch count/byte/deadline cap is present in this handler.
  - `.github/workflows/build-app.yml`: Windows build downloads the BtbN FFmpeg shared archive through `scripts/ci/fetch.sh`, unpacks it, and sets `FFMPEG_DIR`; the exact external archive configure flags are not recorded in Concat's workflow.
  - `src/scripts/ffmpeg-mobile.sh` and `.github/workflows/mobile.yml`: Android FFmpeg is built from source. The build configuration does not add `--disable-network`, `--disable-protocols`, or a protocol allowlist.
- This cross-check confirms that the direct FFmpeg probe call and lack of app-level per-input restrictions are present in the **exact v0.2.14 release source**, not merely the current fork branch.
- Windows: the exact BtbN archive's compiled protocol set is still not proven from Concat's lockfile/workflow. Keep `MEDIA-FFMPEG-REMOTE-RESOURCE-001` as a **user-mediated network-access candidate**, not a confirmed SSRF or data leak, until a benign Windows loopback-listener test or inspection of the exact shipped DLL build configuration confirms behavior.
- Android: the app's FFmpeg build does not explicitly disable network support, but the normal Android import pickers constrain selected MIME categories (visual media and audio). A normal UI path for importing a playlist that triggers nested network access has not been established. Keep Android reachability **unverified**, not confirmed.
- The direct probe path also lacks an explicit wrapper-level time/resource bound in the reviewed call. This supports the existing import/probe resource-exhaustion hardening recommendation; it does not prove a hang or crash.
- Validation limits: no Android or Windows runtime test, no listener observation, no private-network test, no FFmpeg binary configuration extraction, no build, and no patch were performed.



## Follow-up — Android media import and SVG resolver boundary (2026-12-24 WIB)

### Android import copy and FFmpeg handoff
- Re-fetched `android-native/app/src/main/java/app/concat/editor/ui/editor/MediaImport.kt` (blob `a6b0320ab1dee908befc832c1743cdf4a21d49e4`) and the relevant `EditorViewModel.kt` import flow.
- `copyToMediaDirectory()` streams the picked ContentResolver input into a unique app-private temporary file in 1 MiB chunks and checks coroutine cancellation between reads. It deletes the newly created partial file if copying fails or is cancelled. `withFileCleanupOnFailure()` also removes the copied file if the subsequent import action fails.
- The import loop adopts files one at a time through `api.import(path, copied.absolutePath)`. A later failure in a multi-file batch does not visibly roll back earlier imports already accepted by the engine; this is a transactional/cleanup question, not yet a confirmed orphan or data-loss defect. Existing project/media cleanup and engine adoption semantics need tracing before classification.
- No per-file byte ceiling, aggregate batch quota, free-space preflight, or copy deadline is visible in the copy helper. This corroborates the previously recorded user-mediated local storage-exhaustion hardening candidate; it does not establish a remote attacker path or a reproduced exhaustion event.
- Android FFmpeg build script `src/scripts/ffmpeg-mobile.sh` (blob `4ac23b9a46df8827d0f299a00fcbdcebf8c8a967`) does not pass `--disable-network`, `--disable-protocols`, or a protocol allowlist. However, Android's normal picker URI is first copied to an app-private filesystem path before `api.import`; no direct URL/remote Content URI handoff was found in this flow. Whether an imported playlist/container can trigger nested protocol access remains unverified because picker MIME filtering, FFmpeg demuxer/protocol support, and runtime behavior have not been tested together.
- No Android runtime/emulator test, oversized/slow provider fixture, multi-file failure fixture, FFmpeg configuration extraction, build, or patch was performed.

### SVG local-resource resolver — Android impact qualification
- Re-fetched `src/crates/concat-media/src/svg.rs` (blob `b128fce00080b226db8928f4f1cfd00701da5e98`). Concat passes the selected SVG's parent directory as `resvg::usvg::Options.resources_dir` and otherwise uses default options. The wrapper itself does not canonicalize/contain image hrefs or reject absolute/parent-traversal paths.
- Existing tests positively cover a legitimate sibling image, but do not cover absolute paths, `../` traversal, or symlink escape. This remains the previously documented `MEDIA-SVG-LOCAL-READ-001`: source-level local image-file read through an SVG selected by the user; pixel disclosure through preview/export has not been reproduced.
- Android's normal import copies the SVG into app-private media storage before the engine opens it. This means relative sibling assets from the original picker location are not necessarily copied alongside it; the Android-specific reachability and practical impact of absolute/traversal references are not established. Do not overstate this as arbitrary file read, network exfiltration, or a confirmed Android exploit.
- Recommended next review: inspect the exact locked resvg/usvg resolver implementation used by this fork, then add resolver tests for sibling success, parent traversal, absolute paths, and symlink escape. Verify output pixels only with benign fixtures in an isolated test directory. A secure fix should preserve supported relative asset workflows while constraining resolved targets to an explicitly trusted resource root.

### Updated next queue (Android/Windows scope)
1. Android: test/implement bounded per-file and aggregate import copying; inspect batch adoption/rollback and media cleanup.
2. Android: verify the exact SVG resolver dependency version and build containment tests; establish Android-specific reachable paths without assuming desktop filesystem behavior.
3. Android: inspect FFmpeg build configuration and import MIME/document-picker constraints; do not classify remote-resource access as confirmed without a controlled benign fixture.
4. Windows: retain the controlled loopback-listener FFmpeg playlist test and SVG fixture test as runtime validation items; no private-network probing.
5. Windows: batch import limits and updater package-size cap remain lower-priority hardening candidates.

- No application code was changed in this follow-up. No build, test suite, device/emulator test, or Windows runtime test was run. This checkpoint records static source review only.



## Follow-up — Android backup privacy and dependency-resolved SVG review (2026-12-24 WIB)

### Android Auto Backup: imported media privacy exposure (new finding)
- Re-fetched `android-native/app/src/main/AndroidManifest.xml` (blob `d8908deca426b0fdea4bf29464be474bb3070a50`): the `<application>` element does not explicitly set `android:allowBackup`, `android:dataExtractionRules`, or legacy `android:fullBackupContent`.
- Re-fetched `android-native/app/src/main/java/app/concat/editor/ConcatApplication.kt` (blob `9d6c2fdc47ec40041d6054243407a29fdf63bad9`): `mediaDir` is `File(filesDir, "media")`, so user-picked source media is copied into app internal files storage.
- The app targets SDK 35 in `android-native/app/build.gradle.kts` (blob `68e0536c2b000ba33a3fff90d3f295fe4ee59309`). Android's official Auto Backup documentation says apps targeting API 23+ participate by default, `allowBackup` defaults to true, and files under `getFilesDir()` are backed up unless excluded. It also documents a 25 MB per-app backup quota and notes Android 12+ device-to-device behavior can differ by manufacturer. Source: https://developer.android.com/identity/data/autobackup
- Therefore imported media in `filesDir/media` is eligible for Android Auto Backup under the current visible manifest/configuration, subject to device backup settings, quota, OS behavior, and any manifest merge overrides not yet inspected. This is a privacy/configuration finding, not evidence of public exposure or compromise of Google-account backup.
- Proposed finding ID: `ANDROID-BACKUP-MEDIA-001`; severity provisional **Medium privacy risk / hardening**, pending product decision. If media is intended to remain device-local, add API-31+ `data-extraction-rules` and legacy `full-backup-content` exclusions for the media directory, and test both cloud backup and device transfer behavior. Alternatively move transient imported source media to `noBackupFilesDir` only if lifecycle/restore semantics support it. Do not disable all backup blindly: project documents/settings may have intentional restore requirements.
- No manifest or app code was changed. No merged-manifest inspection, Android backup transport test, restore test, or OEM D2D test was run.

### Android import: existing test coverage reviewed
- Re-fetched `android-native/app/src/test/java/app/concat/editor/ui/editor/MediaImportTest.kt` (blob `a7041a498ac6d6679f6df0b1ffadfc3860da1f7f`). Existing unit tests cover partial-copy failure, source close failure, cancellation cleanup, adoption failure/cancellation cleanup, successful adoption, and distinct temp files for repeated display names.
- Existing tests do not cover maximum bytes, aggregate batch limits, disk-full behavior, slow/non-terminating ContentProvider streams, multi-URI partial adoption rollback, or storage cleanup after project/media deletion. This narrows the previous observation: cleanup behavior has meaningful unit coverage, but import resource bounds and batch atomicity remain unverified.
- Android picker import copies a ContentResolver stream into app-private storage before handing a filesystem path to the engine. This supports the conclusion that ordinary picker import is not a direct URL handoff; it does not prove that all imported formats/demuxers are unable to reference other resources.

### SVG dependency and resolver qualification
- Re-fetched `src/Cargo.lock` (blob `e7cfc2e53d00c2ee83c0c4d183fccf2`): the locked direct `resvg` version is `0.48.1`; the `concat-media` manifest requests `resvg = "0.48"`.
- Upstream usvg API documentation describes the default image-href resolver as loading local file paths (absolute or relative to the SVG/resources directory) and explicitly says usvg does not make network requests. The API also allows a custom resolver to forbid local file access. References: https://docs.rs/usvg/0.48.1/usvg/struct.ImageHrefResolver.html and https://docs.rs/usvg/0.48.1/usvg/parser/struct.Options.html
- The checked-in Concat wrapper sets `resources_dir` to the SVG's parent folder and leaves the default resolver intact. This substantiates a local-image-file read primitive for SVGs that reference external images. It does **not** substantiate HTTP/SSRF, nor reading arbitrary non-image files as rendered pixels. The precise 0.48.1 implementation and Android runtime behavior still need a controlled test.
- Android's import copy places the SVG in `filesDir/media`; a relative `../` reference could potentially resolve outside that subdirectory but remains within Android's app sandbox unless the app has other file access. An absolute path may only read paths the app process itself can access. No sensitive-file read or pixel disclosure was reproduced.
- Existing SVG tests cover sibling-image loading but not parent traversal, absolute paths, or symlinks. Keep `MEDIA-SVG-LOCAL-READ-001` provisional until controlled tests establish impact and supported workflow expectations.

### Updated queue
1. Android: inspect merged release manifest and confirm backup attributes/rules; decide intended backup policy for imported media vs projects/settings; implement only after policy decision and add backup/restore tests.
2. Android: add byte-counting and aggregate import limits with cancellation/disk-full tests; inspect cleanup on project deletion and partial multi-file adoption.
3. SVG: add isolated fixtures for sibling image, `../` path, absolute path, and symlink escape on Windows and Android; verify whether the resulting pixels disclose file contents. Use only benign test files.
4. FFmpeg: inspect actual Android-linked protocols/demuxers and MIME filtering; validate with a local controlled fixture only.
5. Windows: continue prioritizing filesystem resolver behavior and local media import resource bounds.

- No application code was changed. This entry is static source/dependency review plus documentation review; no builds, test suites, emulator tests, or Windows runtime tests were run.

## Remediation branch — Android picked-file byte ceiling (2026-12-24 WIB)

- Branch: `security/android-import-size-limit`, based on audit checkpoint `29ba3eaa2e0b67db831b8f402424142250501ac2`.
- Changed `android-native/app/src/main/java/app/concat/editor/ui/editor/MediaImport.kt`: streaming copy now enforces a hard 1 GiB per-picked-file ceiling (`MAX_PICKED_FILE_BYTES`) while bytes are read. The check does not trust ContentProvider size metadata; the file that crosses the ceiling is rejected before the excess chunk is written, and the existing failure cleanup removes the partial target.
- The ceiling applies to every Android path using `withPickedFile` (media import, replace, cover picture, and subtitle import), not only multi-select import.
- Changed `android-native/app/src/test/java/app/concat/editor/ui/editor/MediaImportTest.kt`: added tests for rejecting an over-limit stream and cleaning its partial file, and accepting a stream exactly at the configured limit.
- The 1 GiB ceiling preserves the previously discussed 450 MB test case while bounding an individual provider stream. It is a conservative first guardrail, not a complete storage policy.
- **Not yet implemented:** aggregate batch byte quota, maximum number of selected files, free-space preflight, bounded stream read deadline, multi-file adoption rollback, Android backup exclusions, SVG resolver containment, and FFmpeg protocol restrictions.
- **Validation:** source changes were written to the GitHub branch and re-fetched for review. Tests have been added but have **not been run**; no Gradle build, emulator test, or Windows runtime test has been performed. The existing `mobile.yml` pull-request workflow is configured to build Android arm64 and x86_64 and run API 30/35 emulator smoke tests when a PR is opened; no PR has been opened and no CI result exists for this branch.
- No production release or upstream repository was changed. The default branch remains unchanged; this work is isolated on the remediation branch pending validation/review.

### Next remediation steps
1. Add aggregate multi-file import limits and verify failure behavior for partially adopted batches.
2. Inspect and test the merged release manifest, then apply a targeted backup policy that excludes source media without accidentally excluding projects/settings.
3. Add SVG resolver containment tests and a narrow fix that preserves legitimate sibling assets.
4. Add bounded FFmpeg probing and local-only protocol policy after confirming required import formats on Android and Windows.

## Backup policy remediation — Android imported media (2026-12-24 WIB)

- Owner decision: exclude imported source media from backup/restore transfer; retain normal backup behavior for the rest of app data.
- `android-native/app/src/main/AndroidManifest.xml` now explicitly sets `android:allowBackup="true"`, `android:fullBackupContent="@xml/backup_rules"`, and `android:dataExtractionRules="@xml/data_extraction_rules"`.
- Added `android-native/app/src/main/res/xml/backup_rules.xml`: legacy Auto Backup excludes only `<files-dir>/media/` (`domain="file"`, `path="media/"`).
- Added `android-native/app/src/main/res/xml/data_extraction_rules.xml`: Android 12+ cloud backup and device-transfer sections each exclude only `domain="file"`, `path="media/"`.
- `ConcatApplication.mediaDir` remains `File(filesDir, "media")`; projects remain under `getExternalFilesDir(null)/Concat` (or the app external-files fallback). The exclusions are scoped to the imported media subdirectory and do not disable backup globally.
- Validation status: XML and manifest source files have been re-fetched from the remediation branch and reviewed. The merged release manifest, actual cloud backup/restore, and device-to-device transfer have not yet been executed. CI/build validation is pending a pull request.
- The changes remain isolated on `security/android-import-size-limit`; no production/default branch merge or release has occurred.

## SVG resource confinement remediation — Android and Windows (2026-12-24 WIB)

- Verified the exact locked upstream source at `linebender/resvg` tag `v0.48.1`, `crates/usvg/src/parser/image.rs`: its default string resolver treats `xlink:href` as a filesystem path, opens it, and accepts absolute paths or paths relative to `Options::resources_dir`; URLs are ignored rather than fetched. This confirms a local-image-file read primitive, not HTTP/SSRF.
- Updated `src/crates/concat-media/src/svg.rs`: canonicalize the SVG's containing resource directory and each requested image path; allow the resolved target only when it remains under the canonical resource directory. This preserves legitimate sibling/child image assets while rejecting `../` escapes, absolute paths outside the directory, and symlinks resolving outside it. The shared Rust media crate means this applies to Android and Windows builds.
- Added tests for `../` traversal and absolute outside paths, plus symlink escapes on Unix and Windows (Windows symlink case skips if the runner lacks symlink privileges). Existing sibling-image rendering test remains the compatibility guard.
- The resolver continues to use the upstream default string resolver after the containment check, so image-format validation remains upstream behavior. Data URLs are unchanged. No network fetch was introduced.
- Validation: exact upstream v0.48.1 source was inspected; Concat patch and tests are committed to the remediation branch. Tests, Clippy, Windows CI, and Android CI have not yet been observed as passing. The PR is open as a draft so the repository's CI can exercise Linux and Windows engine tests and Android builds/emulator smoke checks.
- Remaining concerns: aggregate multi-file Android import quota and partial multi-file adoption behavior; backup runtime verification on Android 12+ and legacy backup; Windows filesystem import resource bounds beyond SVG path containment; FFmpeg demuxer/protocol behavior remains unverified.

## Pull request and CI follow-up — 2026-12-24 WIB

- Pull request #8 is open and marked ready for review: https://github.com/sabathuza/Concat-Audit-Fork/pull/8. It is not merged.
- The repository's `.github/workflows/ci.yml` is active and its configured PR checks include Linux engine tests/lints plus Windows desktop engine tests; `.github/workflows/mobile.yml` builds Android arm64/x86_64 and runs Android API 30/35 emulator smoke checks.
- After marking PR #8 ready, queried GitHub Actions runs for head `9571201fe2d534ef57424cec690ed2bc9bd66da5`; GitHub returned zero workflow runs and the combined commit status is empty. Therefore no CI/build/test result is available yet; do not treat this as pass or fail.
- The PR includes the Android backup exclusions, Android per-file import cap/tests, and shared Rust SVG path confinement/tests. The PR head remains `security/android-import-size-limit`; base/default branch remains unchanged.
- Exact upstream `v0.48.1` resolver source confirms default local-file path loading and no URL fetching. The Concat fix canonicalizes both resource root and target and confines image loads to the resource root. Added traversal, absolute-path, and symlink regression tests; these remain unexecuted pending CI.

## FFmpeg protocol surface follow-up — Android and Windows (2026-12-24 WIB)

- `concat-media/src/probe.rs` and `decode.rs` call `ffmpeg::format::input()` with the local filesystem path; no explicit URL is passed by the reviewed picker import path.
- Android picker review: visual media uses `PickMultipleVisualMedia(50)` (image/video), audio uses `OpenMultipleDocuments()` with `audio/*`, replacement audio uses `OpenDocument()` with `audio/*`. This narrows ordinary picker exposure but is not a proof that nested container/playlist references cannot invoke additional protocols.
- `src/scripts/ffmpeg-mobile.sh` builds FFmpeg 8.1.4 but does not pass `--disable-network`, `--disable-protocols`, or an explicit protocol allowlist. Therefore the build configuration alone does not establish network protocols are absent.
- No protocol restriction patch applied: must first verify the required local container/protocol combinations on Android and Windows and inspect the ffmpeg-the-third wrapper's dictionary/open API. A premature whitelist could break legitimate imports. No SSRF/private-network access has been reproduced; this remains a hardening question, not a confirmed exploit.
- Android batch import has a 50-item visual-picker cap but audio multi-document selection has no visible count cap. The per-file 1 GiB limit does not yet impose a total batch quota; adding one safely requires understanding engine media rollback/adoption semantics because imports are currently adopted sequentially.
- PR #8 is now marked ready for review, remains open and unmerged. GitHub Actions still reports no runs/statuses for the current PR head, so all newly added tests remain pending execution.


## Android multi-file import transaction review — 2026-12-24 WIB

- Reviewed `EditorViewModel.import(uris, audio)` and `importOverlay(uris)` on `security/android-import-size-limit`. Both process selected URIs sequentially: copy one file, call `api.import(path, copied.absolutePath)` (which adopts it into the project), then proceed to the next URI. Timeline placement occurs only after the sequential media-import loop for the standard import path; overlay placement is performed per item.
- Confirmed partial-batch state risk: if a later copy/probe/adoption fails or the coroutine is cancelled, earlier successful `media.import` calls have already mutated the project. The current loop has no enclosing rollback. This is a verified failure-atomicity gap in the source flow, not evidence of remote exploitation or data corruption. Overlay imports can also leave earlier clips/tracks applied if a later item fails.
- The shared API wire enum supports `RemoveMedia { media_id }` and the native media-bin UI uses a corresponding remove operation, but Android's `Commands` helper does not currently expose a remove-media helper. The project-level removal semantics and whether they also delete the copied source file were not fully verified; therefore no rollback patch was attempted. A safe implementation must separately handle project model rollback, timeline/track rollback, and copied-file cleanup without deleting media that was already present before this batch.
- Picker review reconfirmed: visual import uses `PickMultipleVisualMedia(50)`; overlay uses `PickMultipleVisualMedia(10)`; audio uses `OpenMultipleDocuments()` with no application-level selected-item cap. Android's official Photo Picker documentation notes that the platform max is ignored when the picker falls back to `ACTION_OPEN_DOCUMENT`; therefore the UI picker limit alone is not a universal hard limit. Source: https://developer.android.com/training/data-storage/shared/photo-picker.
- The official Android Storage Access Framework documentation confirms `ACTION_OPEN_DOCUMENT` can return multiple selected documents through `ClipData`; it does not establish an app-level aggregate byte quota. Source: https://developer.android.com/guide/components/intents-common.html.
- Current remediation already limits each copied file to 1 GiB, but there is no aggregate batch byte quota or audio item-count guard in the reviewed ViewModel path. Do not add a naive quota only after adoption; preflight must account for unknown ContentProvider sizes and streaming bytes, and abort/rollback must be designed before adoption or be transactionally reversible.
- No source changes were made in this review. No Android build, unit tests, emulator tests, or Windows tests were run. PR #8 remains open, ready for review, unmerged; verified head remains `de701034bcbf81192573f570e1b09b14cb2aeed7`.

### Next steps
1. Inspect engine `media.import` and `RemoveMedia` implementation to establish whether removing a media record is reversible and whether physical source files are deleted or retained.
2. Inspect the Android audio picker fallback and UI feedback path; design a hard application-level item cap independent of picker implementation.
3. Implement batch preflight/rollback only after proving the cleanup semantics. Add tests for failure on item N, cancellation mid-batch, duplicate URI, and cleanup of newly copied files while preserving pre-existing media.


## Deeper Android import transaction and cancellation review — 2026-12-24 WIB

- Fetched PR #8 discussion and review timeline: zero issue comments, zero inline review comments, and zero review submissions were returned at audit time.
- Read src/crates/concat-doc/src/commands/project.rs: Ed::remove_media removes the media record and every item using it, clears enhanced-copy references, picture/sequence backgrounds, and cover references, and sweeps transitions. It is a destructive document operation for any timeline use, not a safe generic cleanup primitive. The doc command does not delete the underlying file path; physical file deletion is not performed by this method.
- Read src/crates/concat-doc/src/history.rs: undo restores the prior document snapshot; a batch of commands applied in one draft is one undo step. This supports designing an atomic batch command rather than issuing one API import request per URI.
- Read src/crates/concat-api/src/lib.rs: Api::import probes one file then calls apply_doc(AddMedia); each Android api.import call is a separate document apply/history commit. Api::apply(SetCover Picture) also first commits AddMedia if the picture is not already in the bin, then applies SetCover separately.
- Read EditorViewModel.change: all ViewModel edits run under a shared Kotlin Mutex (edits.withLock), which serializes the ViewModel's edit operations. This is relevant if a rollback design uses undo, but does not prove that every engine/API operation in the application shares that lock.
- Confirmed the standard multi-import path performs sequential api.import commits and then one addClipsInSequence command. Overlay import commits media, then adds a track and clip per item. Therefore a failure/cancellation can leave partial media and, for overlays, partial tracks/clips. The source code comments describe these operations but do not implement a batch transaction.
- Identified a high-confidence cancellation consistency hazard in withPickedFile: the adoption callback is wrapped by withFileCleanupOnFailure, which deletes the copied file for any thrown error including CancellationException. ConcatApi.request itself uses withContext(Dispatchers.IO) around synchronous engine.call. If the native request commits successfully but coroutine cancellation wins the dispatcher handoff before the result reaches the caller, withPickedFile treats the operation as failed and deletes a file the project may now reference. The helper's existing tests only simulate cancellation by throwing before adoption; they do not model a committed native operation followed by a cancelled return. This is a source-level race analysis, not yet a runtime reproduction.
- Affected callers include normal media import, overlay media import, clip replacement, and cover-picture setting. Subtitle import intentionally consumes the file contents into captions and deletes the temporary file on success, so it needs separate treatment.
- Existing MediaImportTest.kt covers copy failure, close failure, copy cancellation, adoption failure, successful adoption, cancellation during adoption, unique filenames, and per-file size boundary. It has no test for native adoption committed but caller receives cancellation, no multi-file partial-failure rollback test, and no overlay rollback test.
- No production code was changed in this deeper review. Proposed safe direction: (1) add an engine/API batch-import operation that probes all paths before changing the document and applies all AddMedia commands in one DocCommand::Batch/history step; (2) make copied-file adoption state cancellation-safe, so a committed API operation cannot cause cleanup of a referenced file; (3) handle timeline/overlay placement failure by rolling back the single batch step while still inside the ViewModel edit mutex, then delete only newly-created copied files; (4) never use RemoveMedia as cleanup without accounting for its deletion of all clips/background/cover references.
- No Android/Windows build or runtime tests were run. PR #8 still open and unmerged. This checkpoint is recorded on the existing PR branch.


## Kotlin cancellation semantics and Windows comparison — 2026-12-24 WIB

- Cross-checked the cancellation race against official kotlinx.coroutines documentation: withContext dispatches a result back to the original dispatcher with a prompt-cancellation guarantee when the dispatcher changes; if the original context is cancelled before it resumes, the result is discarded and CancellationException is thrown. The Android ConcatApi.request switches to Dispatchers.IO from the ViewModel coroutine, and EngineBridge.call invokes the native API synchronously. Thus the commit-can-succeed/result-can-be-discarded window is supported by the documented runtime semantics. Source: https://kotlinlang.org/api/kotlinx.coroutines/kotlinx-coroutines-core/kotlinx.coroutines/with-context.html.
- Android helper comment already acknowledges that withContext can discard a completed result on return from the copy step, but that safeguard only preserves the copied File reference; the adoption wrapper still deletes it on any CancellationException. This strengthens the source-level finding. Runtime reproduction and an end-to-end regression test remain pending.
- Compared Windows desktop import in src/crates/concat/src/panes/media_bin.rs: it probes all selected paths first, gathers successful AddMedia commands, then applies them together using Command::Batch. This is one document transaction for successful imports, unlike Android's one media.import commit per URI. Probe failures are collected and successful items still import; the UI reports the first failure. No Android-style copy-and-adopt cancellation cleanup race is present in this desktop path because it uses user-selected filesystem paths directly.
- Windows desktop's batch is atomic for the successful AddMedia commands, but the flow intentionally supports partial success when some probes fail. No claim is made that this is a security vulnerability. The shared SVG path-confinement patch remains relevant to Windows because it lives in concat-media.
- No source changes or runtime tests were made. Next remediation priority remains Android: atomic batch import, cancellation-safe adoption tracking, rollback of timeline placement, and tests for dispatcher-return cancellation and partial overlay failure.


## Android picked-file cancellation consistency fix — 2026-12-25 WIB

- Changed `android-native/app/src/main/java/app/concat/editor/ui/editor/MediaImport.kt`: `withFileCleanupOnFailure` now deletes a copied file for definitive non-cancellation failures, but preserves it when the action throws `CancellationException`.
- Rationale: `ConcatApi.request` invokes the synchronous native `engine.call` inside `withContext(Dispatchers.IO)`. Kotlin's documented prompt-cancellation guarantee can discard a completed result during dispatcher handoff. Therefore cancellation does not prove that native adoption failed. Deleting the file in that ambiguous state could leave the project referring to a missing source file.
- Trade-off recorded explicitly in code: cancellation before native commit can leave an orphan copy. This conservative change prioritizes project/media consistency over eager cleanup. Copy-stage cancellation still removes partial/unadopted targets because adoption has not started.
- Updated `MediaImportTest.kt`: the cancellation-during-adoption test now asserts that the copied file is preserved. This is a helper-level regression test; it does not simulate a real native commit followed by dispatcher cancellation.
- Verified source/test changes by re-fetching both files from the PR branch. The two GitHub file updates produced commits `a70a4547a6cb48f943e83e554f070621361586c6` and `6935f6b4aa53b8669598e31aa3596f23753a5698`; current PR head observed as `6935f6b4aa53b8669598e31aa3596f23753a5698`.
- **Still not fixed:** multi-file imports remain sequential and can partially mutate the project if a later file fails; overlay import can leave earlier tracks/clips. No aggregate batch quota or application-level audio item cap has been added. A proper engine-level transaction and placement rollback still need implementation.
- **Validation:** tests are added but not run. No Gradle build, Android emulator test, Windows test, or CI pass is claimed. PR #8 remains open and unmerged; GitHub's latest metadata response reports `mergeable=false`, which must be rechecked rather than interpreted as a confirmed conflict.


## Android multi-file import transaction — 2026-12-25 WIB

- Added document command `ImportMediaAndPlace` in `src/crates/concat-doc/src/commands/mod.rs`. It adds all already-probed media and creates the selected sequence/overlay clips in the same document draft. If placement fails, the draft is dropped; no partial media or clips are committed. A successful batch is one history/undo step.
- Added API request `media.importBatch` in `src/crates/concat-api/src/message.rs` and dispatch/implementation in `src/crates/concat-api/src/lib.rs`. The API validates 1..=50 paths and the start time, confirms the target project is open, probes every path first, then submits one `ImportMediaAndPlace` command.
- Added placement modes:
  - `sequence`: selected files are placed end-to-end starting at the supplied time.
  - `overlay`: each file gets a newly-created top lane and is placed at the same start time, preserving the prior Android overlay behavior.
- Android API wrapper: `android-native/app/src/main/java/app/concat/editor/api/ConcatApi.kt`.
- Android ViewModel: `EditorViewModel.import` and `importOverlay` now copy the complete selection, then make one API request instead of importing each file and placing clips in separate edits.
- Android batch copy guardrails: at most 50 files and 4 GiB total per batch; the existing 1 GiB per-file streaming ceiling remains. If copying fails or the batch limit is exceeded before the API call, all newly copied files are cleaned.
- Adoption cleanup is conservative: copied files are removed only after an explicit `ApiException` rejection. Cancellation, transport errors, and response-decoding errors preserve the files because the native transaction may already have committed even if the caller did not receive a usable result. This can leave orphan files after an ambiguous failure, but avoids dangling project references.
- Added Rust regression tests in `src/crates/concat-api/src/lib.rs` for request parsing, one-step sequence import/undo, overlay lanes/undo, refused placement rollback, and invalid-batch rejection without project mutation.
- Added Android helper tests in `MediaImportTest.kt` for batch cleanup on explicit API rejection, preservation on cancellation, and preservation on ambiguous transport failure.
- **Validation not yet run:** no local checkout/build environment is available in this session; GitHub Actions returned no workflow runs for the latest observed PR head. Rust formatting, cargo tests/clippy, Android Gradle tests/build, and runtime Android import/undo/cancellation tests remain pending.
- **Current branch/PR:** `security/android-import-size-limit`, PR #8 remains open and unmerged. Latest verified head before this checkpoint update: `9ff9b9db8136f5cb4176b222c271d8521b437ce4`. GitHub metadata currently reports `mergeable=false`; this is recorded as metadata only and is not being labeled a confirmed conflict.


## Final transaction review and refinements — 2026-12-25 WIB

- Re-reviewed the complete PR patch for the new batch path. Overlay placement now explicitly creates a fresh top lane per picked file, preserving the previous Android behavior; the API enum and comments describe this accurately.
- Android aggregate-size accounting uses a subtraction-based bound check before addition, avoiding integer overflow and avoiding dependence on newer `Math.addExact` runtime support.
- Cleanup policy was tightened: only an explicit `ApiException` (the native API's definitive rejection response) triggers deletion after the batch request starts. Cancellation, transport/IO failures, and response-decoding failures preserve all copied files because the transaction may already have committed.
- Confirmed by source re-fetch that the Rust document command, API dispatch/probe-all-before-apply flow, Android batch wrapper/ViewModel, regression tests, and checkpoint are all present on the branch.
- Latest verified code head before this checkpoint append: `7bb92076668901dc2e27542c57e8ec2ae2bca66e`.
- GitHub reports the CI workflow is active, but the repository has zero Actions runs for the PR event and no run for the latest head. Tests and builds remain unexecuted; no pass is claimed.
- PR #8 remains open and unmerged. A direct GitHub PR metadata read after the previous batch showed `mergeable=true` / `mergeable_state=clean`; recheck after this append for the current state.


## Android aggregate import quota — enforced while streaming — 2026-12-25 WIB

- Re-reviewed the newly-added 4 GiB Android batch limit and found that the first implementation checked aggregate size only after each selected file had been fully copied. This meant a batch at its remaining quota could temporarily write up to one additional per-file allowance (up to 1 GiB) before rejecting and cleaning the batch.
- Fixed EditorViewModel.withPickedFiles: before copying each URI, it computes the remaining batch allowance and passes min(1 GiB per-file cap, remaining batch bytes) into copyIn.
- Extended copyIn to forward the selected maximum into copyToMediaDirectory, whose streaming loop rejects the first chunk that would exceed the limit and removes that partial target. The batch now cannot write more than 4 GiB in aggregate (apart from the bounded in-memory read buffer), while retaining the 1 GiB per-file ceiling.
- Re-fetched the updated Kotlin source from security/android-import-size-limit and inspected the exact commit diff. Commit: https://github.com/sabathuza/Concat-Audit-Fork/commit/16a90684b02267c426e0438d1b344d479f78f273.
- Validation: source/diff review only. No Kotlin/Gradle test or Android build was executed; no CI run exists for this commit. Existing helper tests cover exact and exceeded streaming byte limits, but the ViewModel-to-helper aggregate budget path remains untested at runtime.
- PR #8 remains open and unmerged. Android/Windows scope unchanged. Do not merge until CI and runtime checks are available.


## Final source review — overlay lane compile correction — 2026-12-25 WIB

- A manual compile-oriented review of the new document command found one definite Rust name-resolution error: the overlay branch used Stack::Top without importing Stack into this module. The existing code qualifies the same enum as place::Stack elsewhere.
- Corrected the new lane call to place::Stack::Top. Exact updated source was re-fetched and the commit diff confirms the one-token qualification fix.
- Fix commit: https://github.com/sabathuza/Concat-Audit-Fork/commit/d26e587b04b09498a53be1a1c6c2086a4cde5a15.
- Combined with the preceding aggregate-quota streaming fix (16a90684b02267c426e0438d1b344d479f78f273), this is source review only. Rust formatting, cargo check/test/clippy, Kotlin/Gradle test/build, and device runtime tests remain unexecuted.
- GitHub Actions returned no pull_request workflow run for the fix commit. Do not claim CI passed. PR #8 remains open and unmerged.


## Android batch-import and Windows validation-path review — 2026-12-25 WIB

- Re-read the complete Android streaming copy helper, ViewModel batch orchestration, Rust API batch handler, document command and clip-placement helper, SVG resolver, backup rules, and Android regression tests from the current branch.
- Confirmed the sequence placement guard is meaningful: add_clips_in_sequence returns an empty selection when the combined duration cannot be represented, and ImportMediaAndPlace rejects that draft so media and clips do not commit. The overlay branch creates a separate top lane for each clip and commits as one document edit.
- Confirmed Android enforces both the 1 GiB per-file ceiling and 4 GiB aggregate ceiling in the streaming copy path; the streaming helper rejects over-limit chunks and removes partial files. Batch cleanup preserves files when the native outcome is ambiguous, avoiding document references to deleted media.
- Reviewed backup configuration: filesDir/media/ is excluded from legacy cloud backup, Android 12+ cloud backup, and device transfer; other file-domain data remains eligible. Manifest merging and device runtime behavior still need validation.
- Reviewed .github/workflows/ci.yml: pull requests are configured to trigger CI; engine jobs include Linux and Windows 2022/2025 coverage. The workflow does not build/test the Android Gradle app. The Windows symlink-escape test is present under cfg(windows) and is intended to run on the Windows engine job, but no successful run for this PR head has been observed.
- No further definite source-level defect was confirmed in this pass. This is not a build/test result: Rust formatting, Cargo tests/clippy, Windows tests, Android Gradle tests/build, and device runtime tests remain unexecuted.
- PR #8 remains open and unmerged. Do not merge based on source review alone.



## FFmpeg nested-input and network-protocol audit — 2026-12-25 WIB

- Scope: Android and Windows media-import/probe/decode paths. This pass was source review plus comparison with FFmpeg's official protocol/format documentation; no malicious media sample was executed.
- Confirmed direct FFmpeg input-opening call sites:
  - `src/crates/concat-media/src/probe.rs`: `probe()` calls `ffmpeg::format::input(&drawn)`.
  - `src/crates/concat-media/src/decode.rs`: `Decoder::open()` calls `ffmpeg::format::input(path)`.
  - `src/crates/concat-media/src/audio.rs`: audio mix opens clip paths through `ffmpeg::format::input(path)`; mux opens its video/audio inputs the same way.
  - The reviewed call sites do not pass an explicit FFmpeg input dictionary/options containing `protocol_whitelist`, and the source reviewed does not install a custom AVIO layer or per-input protocol restriction.
- Android FFmpeg build configuration: `src/scripts/ffmpeg-mobile.sh` builds FFmpeg 8.1.4. Its configure arguments disable several libraries/devices and optional codecs, but do not include `--disable-network`, `--disable-protocols`, or a selective protocol allowlist. The script also does not disable the default demuxer set.
- FFmpeg's official protocol documentation says supported protocols are enabled by default unless disabled at configure time, and describes `protocol_whitelist` as the input control for allowed protocols. Official formats documentation describes HLS and concat demuxers; the concat demuxer reads a text list of referenced files. Sources reviewed: https://www.ffmpeg.org/ffmpeg-protocols.html and https://www.ffmpeg.org/ffmpeg-all.html.
- Android import reachability nuance:
  - Visual media selection uses `PickMultipleVisualMedia` with image/video types.
  - Audio import uses `OpenMultipleDocuments()` launched with MIME filter `audio/*`.
  - This means not every arbitrary playlist/container extension is necessarily selectable through the normal Android UI. Some audio playlist MIME types may still match `audio/*`; actual provider behavior and end-to-end HLS/playlist reachability have not been tested.
  - Android app manifest INTERNET permission was recorded in the earlier manifest audit. If a supported imported playlist reaches FFmpeg's HLS/network-capable demuxers, the process has the permission needed for outbound connections.
- Windows import path: `src/crates/concat/src/panes/media_bin.rs` receives selected filesystem paths and probes them with `media::probe`; successful probe results are batched into the document. The picker/filter implementation and the exact Windows FFmpeg distribution's enabled protocol/demuxer set were not established in this pass.
- Security significance: this is a confirmed missing defense-in-depth control at the FFmpeg input boundary and a plausible nested-resource/network access attack surface. It is **not yet recorded as a reproduced SSRF or arbitrary-file-read vulnerability**: actual input reachability, protocol registration in the shipped binaries, and nested-resource behavior still require controlled tests on Android and Windows.
- No production code was changed. Do not add a blanket protocol allowlist until the normal local media formats and nested local-file requirements are enumerated; an over-broad restriction could break legitimate imports.
- Next verification:
  1. Identify exact Windows picker filters and Android MIME-provider behavior for playlist formats.
  2. Inspect the actual Android and Windows linked FFmpeg builds (protocols/demuxers registered).
  3. In an isolated test harness, use a harmless loopback HTTP endpoint and crafted playlist fixtures to verify whether probe/decode causes nested requests; test local secondary-file references separately.
  4. If confirmed, enforce an input protocol policy consistently at every FFmpeg open path and add regression tests that prove local media still works while network and out-of-root nested references are denied.
- Validation status: source inspection only. No Android/Windows runtime test, network trace, build, or CI result was obtained. PR #8 remains open and unmerged; this checkpoint is not a security certification.



## FFmpeg platform packaging and Windows picker review — 2026-12-25 WIB

- Inspected the actual Android FFmpeg configure script and desktop packaging workflow.
- Android FFmpeg is built from FFmpeg 8.1.4 source as static libraries. The configure array enables cross-compilation, static/PIC, JNI and MediaCodec and disables selected libraries/devices, but leaves FFmpeg's default protocol and demuxer registration enabled; no `--disable-network`, `--disable-protocols`, or `--disable-demuxer` appears in the configure arguments.
- Android app manifest declares `android.permission.INTERNET`; the comment says it is used for speech model downloads. This permission is also relevant if a reachable media demuxer attempts network access. Permission presence alone does not prove a playlist can reach a network protocol.
- Windows desktop build obtains a prebuilt BtbN FFmpeg 8.1 LGPL shared archive from `scripts/ci/deps.lock`; the exact archive URL and SHA-256 are pinned. The build workflow unpacks it and points `FFMPEG_DIR` to the directory. The repository does not build Windows FFmpeg from its own configure script, so the shipped protocol/demuxer set must be determined from that exact pinned archive (not inferred from Android's script).
- Confirmed Windows native picker implementation in `src/crates/concat/src/platform.rs`: `pick_files` applies an optional extension filter using `rfd::FileDialog::add_filter`, then calls `pick_files()`. The platform drop handler separately accepts filesystem paths dropped onto the app; picker filters therefore cannot be treated as a security boundary for all imported files. Exact call-site filter values and actual drop-path validation remain to be mapped.
- Confirmed media probing in `src/crates/concat-host/src/media.rs` delegates directly to `concat_media::probe(path)`; this does not add a protocol policy.
- No production source was changed. No Windows binary was downloaded or inspected, and no Android/Windows runtime/network test was run. No vulnerability reproduction is claimed.
- Next: map every picker and drag/drop import callsite, inspect the exact pinned BtbN archive's FFmpeg configuration/protocols/demuxers, and test with harmless local HTTP and secondary-file fixtures before deciding on a protocol allowlist.

## Follow-up — Windows import entry-point and drag-and-drop resource-boundary review (2026-12-25 WIB)

### Scope and evidence
- Reviewed `src/crates/concat/src/lib.rs`, `src/crates/concat/src/host.rs`, `src/crates/concat/src/platform.rs`, and `src/crates/concat/src/panes/media_bin.rs` on `security/android-import-size-limit`.
- Editor Media Bin's `on_import_media` calls `host::pick_files_then` with `IMPORT_MEDIA_EXTENSIONS`, then forwards returned paths to `MediaMsg::Import`.
- The File menu's `import` action calls the same `pick_files_then` helper with `filter: None`; therefore this entry point does not constrain the selected file extensions in the native dialog.
- Windows native `platform::pick_files` applies `rfd::FileDialog::add_filter` only when a filter is provided. This is a user-interface convenience, not a security boundary.
- Windows drag-and-drop is handled by winit `WindowEvent::DroppedFile`; each path is appended to `DropHandler.pending`, and `about_to_wait` drains the entire vector to the application callback. There is no count cap at this event-collection boundary.
- The application callback in `lib.rs` routes dropped media paths to `MediaMsg::Import` (or the launch-screen start flow). The media-bin import handler probes each supplied path and gathers results before applying successful imports. The picker and drop paths therefore converge on the same media probe path.
- The desktop media-bin handler does not show a maximum path count, aggregate-byte budget, or per-probe deadline. Android's recently added 50-file / 4-GiB streaming limits do not protect the Windows desktop entry points.

### Assessment
- Finding candidate: `WINDOWS-MEDIA-IMPORT-RESOURCE-001`.
- Classification: **LOCAL USER-INTERACTION RESOURCE-EXHAUSTION HARDENING GAP; NOT A REPRODUCED VULNERABILITY**.
- Evidence supports an unbounded number of dropped paths being accumulated and handed to a worker for probing. A large drag/drop batch or a large multi-select batch can therefore consume memory, I/O, CPU, and FFmpeg parser resources. No hang, crash, memory exhaustion, or denial-of-service reproduction was performed.
- The unfiltered File menu route means arbitrary local files can reach FFmpeg probing through an ordinary user action; extension filtering on the Media Bin dialog cannot be relied upon as a security control.
- No production patch was made. A safe fix should enforce limits at the shared import boundary so it covers Media Bin picker, File menu picker, and drag-and-drop together; include a maximum file count, aggregate byte budget, bounded probe concurrency/deadline, clear rejection feedback, and cleanup semantics. The exact compatible Windows limits should be tested before choosing values.
- Existing FFmpeg network-resource candidate remains separate: this review establishes import reachability and missing app-level batch bounds, not that an imported playlist causes outbound network access.

### Validation and next work
- Source review only. No Windows build/test, runtime drag/drop test, stress test, or FFmpeg controlled-listener test was run.
- Next: trace `MediaMsg::Import` worker lifecycle and cancellation; identify the narrowest shared host boundary to enforce count/size/probe limits without breaking legitimate multi-file workflows; inspect the exact Windows FFmpeg DLL configuration or perform a benign loopback-listener test only with a controlled local endpoint.

### Additional worker-lifecycle detail — Windows desktop batch probing
- A follow-up read of `media_bin.rs` confirms `MediaMsg::Import(paths)` captures the complete vector and submits one `spawn_in_project` job. Inside that job it iterates `paths` and calls `media::probe()` for each path, collecting every result into a `Vec` before delivering it back to the UI.
- `spawn_in_project` submits to the scheduler's `Io` lane with a project epoch. The epoch prevents results from being delivered into a different/closed project; it is not a per-file probe timeout or an import batch size/byte limit.
- Probing is sequential within this job (not an unbounded one-task-per-file fan-out), which reduces concurrency amplification, but the total work and result vector remain proportional to the entire user-supplied path batch. No cancellation token, per-file deadline, or aggregate-byte preflight is visible in this import handler.
- This refines the assessment: the source does not show unlimited parallel FFmpeg probes from this handler, but it does show one potentially unbounded sequential batch job and result collection. Keep the issue classified as a local user-mediated resource-hardening gap, not a demonstrated denial of service.

## Follow-up — SVG source-size and shared media-import resource boundaries (2026-12-25 WIB)

### SVG source read
- Reviewed `src/crates/concat-media/src/svg.rs` at the current PR head.
- `svg::readable(path)` obtains metadata and checks whether a cached drawing exists. If it must render, it calls `std::fs::read(path)` to load the entire SVG source into a `Vec<u8>` before parsing.
- The renderer constrains the output drawing's longest side to 3840 pixels and checks whether `tiny_skia::Pixmap::new(width, height)` succeeds. This is an output-raster bound, not a source-file byte bound; it does not prevent the complete source file from being read and parsed first.
- The project media-bin path invokes `concat_media::probe`, which calls `svg::readable` for SVG/SVGZ inputs. The same readable path is also used by the decoder for later picture processing (previously reviewed).
- Android's copied media imports have a per-file streaming ceiling of 1 GiB, and its multi-file picker has 50-file / 4-GiB limits. Those controls bound the Android copy path but do not provide a practical SVG-specific parser budget; desktop imports operate on filesystem paths directly and do not use the Android copy helper.
- Candidate: `MEDIA-SVG-UNBOUNDED-SOURCE-001`.
- Classification: **LOCAL INPUT RESOURCE-EXHAUSTION HARDENING GAP; NOT REPRODUCED**. A very large or pathological SVG may consume substantial memory/CPU during source read and parsing. No OOM, hang, crash, or malicious SVG reproduction was performed.
- No production patch made. Proposed mitigation: reject SVG/SVGZ source files above an explicit byte ceiling before `std::fs::read`, and add tests for exact-boundary acceptance, over-boundary rejection, SVGZ handling, and cache-hit behavior. Choose the ceiling based on representative legitimate design-tool SVGs and test sibling image compatibility. Consider separately bounding referenced sibling-image decoding and parse/render time; source-byte cap alone does not constrain all SVG complexity.
 
### Shared import boundary review
- `MediaMsg::Import(paths)` is the common desktop media-bin handler reached from the filtered Media Bin dialog, unfiltered File > Import dialog, and Windows drag-and-drop. It receives the full vector, schedules one project-scoped I/O job, probes every path sequentially, and collects every result before delivery.
- The project epoch in `spawn_in_project` prevents stale results being applied to a different project; it is not a cancellation deadline or count/byte budget.
- Android's `withPickedFiles` enforces 50 files and 4 GiB while streaming each URI to app-private storage. Single-file replace, cover-picture and subtitle helpers use the 1-GiB per-file cap. This review did not identify a route in the inspected Android ViewModel methods that copies picked content without `copyIn`; the desktop path remains distinct.
- The narrowest practical desktop enforcement point appears to be the shared `MediaMsg::Import(paths)` handler before scheduling probes, with byte accounting based on filesystem metadata plus a streaming/actual-size check where feasible. Metadata-only checks are not sufficient against concurrent file replacement or sparse/virtual files; a safe implementation should define behavior for unreadable files and avoid reading every file fully just to count it.
- No desktop code change made because an untested hard-coded threshold could reject legitimate professional media workflows. Need define product-compatible limits and add focused unit tests before patching.

### Validation
- Source review only. No SVG stress test, Windows runtime import, Android runtime test, memory profiling, or build/test was run.
- These candidates remain distinct from the FFmpeg nested-resource/network candidate. No SSRF, arbitrary-file-read, or remote attacker-to-import path is established by this pass.
- Next: inspect available test seams around `MediaMsg::Import` and SVG parsing; determine whether an existing media-size policy or user-configurable setting exists; propose measured desktop limits before changing code.

## Follow-up — SVG fixture inventory and existing import-policy search (2026-12-25 WIB)

### SVG compatibility evidence
- Enumerated the tracked repository tree at the current audit head and identified all 14 tracked .svg files.
- The tracked SVGs are application branding/assets, ranging from 16,035 to 39,695 bytes. The repository tree contains no tracked .svgz sample and no representative user-authored design-tool SVG corpus.
- These small brand assets demonstrate that the app's own icons are not large, but they are not representative of imported customer artwork, embedded vector illustrations, or SVGs with placed images. They do not justify choosing a hard source-byte ceiling.
- The existing SVG test module exercises rendering, cache reuse, sibling image resolution, path traversal rejection, symlink confinement, and malformed input, but does not include source-size boundary tests or a representative large SVG corpus.
- Decision: do not add an arbitrary SVG source-size cap yet. Obtain representative user-generated SVG/SVGZ samples (including placed images) and measure compatibility before selecting a threshold. The unbounded full-file read remains a hardening candidate, not a reproduced vulnerability.

### Existing desktop import-policy search
- Searched the current repository code index for file-size/import quota patterns and reviewed the shared MediaMsg::Import path. No existing general desktop media-import count/aggregate-size policy was identified in the returned source results.
- The current desktop handler still accepts the complete path vector, probes sequentially in one project-scoped I/O job, and collects all probe results before returning them. The worker is not an unbounded per-file parallel fan-out; its total work/result memory still scales with the supplied batch.
- Decision: no desktop cap was added. A compatible policy needs representative professional workflows and explicit UX for rejected files; Android's 50-file/4-GiB policy is not automatically portable to desktop.

### Validation / state
- Source and repository-tree review only. No build, test, stress test, memory profile, or SVG compatibility corpus run.
- PR #8 remains open and unmerged. No pull_request workflow run was returned for head 03839b52caa2e9fea4926f8de2dce2187d81501c.
- No production code changed in this pass.
- Next: inspect the scheduler's I/O queue behavior and probe cancellation/lifecycle, then review the exact Windows FFmpeg distribution configuration. Keep all resource-exhaustion items labeled as hardening gaps until reproduced.

## Follow-up — desktop probe scheduler and cancellation semantics (2026-12-25 WIB)

- Reviewed the shared host worker and scheduler implementation. Desktop media imports are submitted as one `Lane::Io` job via `spawn_in_project`; the worker closure itself iterates the entire path vector sequentially and gathers all probe results.
- The scheduler is not globally unbounded: its default per-lane waiting-queue limits are `[64, 64, 256, 4096, 4096, 4096]` in Lane::ALL order (Frame, Save, Foreground, Prefetch, Background, Io). Thus the I/O lane can queue up to 4,096 jobs, but this is a limit on import jobs, not the number of paths inside one import batch.
- Project close calls `cancel_owner` for that project's scheduled jobs, but the media-import closure uses ordinary `paths.iter().map(media::probe)` and does not receive a cancellation token or check cancellation between files. Project epoch checking prevents stale delivery; it does not interrupt a currently running import probe loop.
- This narrows the earlier resource assessment: there is bounded scheduler queueing and sequential probing, but no per-batch path-count/byte limit and no cooperative cancellation inside the batch. A single very large batch can still occupy an I/O worker and grow its result vector in proportion to the number of paths.
- Candidate remains `WINDOWS-MEDIA-IMPORT-RESOURCE-001`, classified as a local user-interaction resource-exhaustion hardening gap, not a reproduced vulnerability. No crash, hang, OOM, or denial-of-service reproduction.
- No production code change. A future fix should bound the batch at the shared import boundary and use a cancellable per-file loop (or equivalent scheduler-aware probing) while preserving clear partial-failure behavior.

### Validation / state
- Source review only; no scheduler or Windows runtime tests were executed in this pass.
- Checkpoint commit: 7d69fe9e47ae7e8a0e2165d05dc6401a4f086a53. PR #8 remains open and unmerged; the pull_request workflow lookup for this commit returned no runs.
- Next: inspect the exact Windows FFmpeg package configuration and remaining Android import error/limit handling; do not infer protocol availability or exploitability from the build recipe alone.

## Follow-up — Windows FFmpeg packaging evidence (2026-12-25 WIB)

- Re-read the exact Windows dependency lock and build workflow. Windows x64 and ARM64 both use the pinned BtbN FFmpeg 8.1.3-9 shared LGPL archives from autobuild-2026-09-30-13-08; the SHA-256 values are recorded in scripts/ci/deps.lock.
- The Windows workflow downloads the locked archive, expands it, sets FFMPEG_DIR to the unpacked distribution, and later copies its DLLs into the application package.
- The repository contains the archive URL and digest but not the archive's configure/build configuration or a local copy of the DLLs. Therefore this source review cannot establish the exact protocol/demuxer registration of the shipped Windows binary. Do not assume the Windows archive has the same configuration as Android's FFmpeg build.
- No Windows FFmpeg binary was downloaded or inspected, and no loopback-listener test was run. The possible nested-playlist/network-protocol issue remains unverified; no SSRF or arbitrary-file-read vulnerability is claimed.

### Validation / state
- Documentation-only checkpoint; no production code changed.
- PR #8 remains open and unmerged. Latest pull_request workflow lookup for checkpoint commit dd921109b3e79f145acfa615b27204b6d6ef313e returned no runs.
- Next: if continuing this line, inspect the exact locked Windows archive's build configuration or safely test only a controlled local media fixture against the shipped runtime. Keep the result separate from the already documented import-resource hardening gaps.


## Additional SVG resource-boundary review — 2026-12-25 (WIB)

### SVG/SVGZ unbounded source and decompression allocation
- Reviewed branch source: `src/crates/concat-media/src/svg.rs` (blob `750c47825a422c515d17e18addab26b71617baab`), `src/crates/concat-media/Cargo.toml` (blob `e5586ef486798dcdf810749a9193f33d998635d4`).
- `readable()` obtains metadata, checks the generated-PNG cache, then calls `std::fs::read(path)` with no source-byte ceiling before parsing.
- `.svgz` is explicitly accepted by `is_svg()`. The direct `resvg = "0.48"` dependency does not disable default features; upstream resvg/usvg v0.48.1 defaults include `svgz`.
- Exact upstream implementation reviewed at `linebender/resvg` tag v0.48.1: `Tree::from_data()` detects gzip data and calls `decompress_svgz()`; that function creates a Vec and calls `GzDecoder::read_to_end()` without an output-size limit. Therefore a small compressed SVGZ can expand to a much larger allocation before XML parsing.
- usvg v0.48.1 does enforce a maximum of 1,000,000 SVG elements, which is a useful parser guard, but it does not bound the decompressed byte buffer or the initial full-file read.
- SVG fixtures directory currently contains no SVG/SVGZ sample assets; its listed fixtures are small video/audio samples, so this repository does not provide compatibility evidence for selecting a safe production size threshold.
- Classification: `MEDIA-SVG-SVGZ-UNBOUNDED-INPUT-001` — **LOCAL INPUT RESOURCE-EXHAUSTION HARDENING GAP; NOT REPRODUCED**. Source behavior is confirmed; no OOM, hang, crash, or crafted decompression-bomb reproduction was performed.
- Proposed mitigation for a future patch: enforce a documented compressed-source byte ceiling before reading and a separate bounded decompressed-output ceiling in a controlled SVGZ decode path; preserve ordinary SVG compatibility based on real design-tool sample measurements. Add exact-boundary/over-limit, SVGZ expansion, malformed gzip, and cache-hit regression tests. A pre-read metadata check alone is not a complete race-safe read bound; the actual read/decompression must stop at the limit.

### Windows shared import batch boundary — compatibility evidence update
- Reconfirmed `src/crates/concat/src/panes/media_bin.rs`: `MediaMsg::Import(Vec<PathBuf>)` schedules one worker that sequentially probes every supplied path and collects all results; this shared boundary has no visible path-count, aggregate-byte, or per-probe deadline guard.
- `src/crates/concat-media/fixtures` contains no representative large production media or SVG samples. The available fixtures are only about 1.7 KB–53 KB. Therefore they cannot justify a desktop cap compatible with professional editing workloads.
- Keep `WINDOWS-MEDIA-IMPORT-RESOURCE-001` classified as a **LOCAL USER-INTERACTION RESOURCE-EXHAUSTION HARDENING GAP; NOT REPRODUCED**. No arbitrary desktop limit was introduced.

### Validation and state
- Documentation-only checkpoint; no production code changed in this pass.
- No tests/builds/runtime stress tests were executed. The upstream resvg source review is static and pinned to tag v0.48.1.
- PR #8 remains open and unmerged at the time of this checkpoint. CI status must be checked against the resulting checkpoint commit; absence of a run is not a passing test.


## Android picker-limit and copy-boundary revalidation — 2026-12-25 (WIB)

### Picker contracts versus ViewModel enforcement
- Files reviewed at the PR branch:
  - `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorScreen.kt` (blob `e365200f9e063fd0eb1b9673d2494383d93b63a2`)
  - `android-native/app/src/main/java/app/concat/editor/ui/editor/EditorViewModel.kt` (blob `2cedc64df74ff00995115a9f34e230731c6eb5eb`)
  - `android-native/app/src/main/java/app/concat/editor/ui/editor/MediaImport.kt` (blob `122210043ece1906528f29e2036460fa675fc318`).
- Visual-media picker declares a 50-item maximum; overlay visual picker declares 10. Audio picker uses `OpenMultipleDocuments()` without a picker-level selection count.
- The common ViewModel `withPickedFiles()` rejects empty selection and any selection above 50 before opening/copying the selected streams. Thus the audio picker UI itself has no count cap, but the downstream Android import path enforces the shared 50-file ceiling before copying.
- Each stream copy enforces `maxBytes` while reading, before writing a chunk that would exceed the allowance. Per-file default is 1 GiB; batch caller passes the smaller of 1 GiB and remaining 4 GiB batch allowance. Batch accounting adds the actual copied file length after each completed copy.
- The inspected picked-content operations route through these helpers: normal/overlay import, replace, cover picture, and subtitle import. No bypass was identified in these specific ViewModel operations.
- Classification: **NO NEW ANDROID PICKER COUNT-BYPASS FOUND IN THE REVIEWED PATHS**. Audio picker can present a large selection, but ViewModel rejects >50 before stream copying. Runtime behavior with different Android document providers remains untested.

### Copy-loop resource note
- The stream copy uses a 1 MiB buffer and rejects a chunk before writing it if that chunk exceeds the remaining byte allowance. A provider may deliver the final read chunk into that bounded buffer before rejection, but the excess chunk is not persisted to app storage; memory overshoot at this point is bounded by one buffer, not the declared file/batch limit.
- This is not a finding requiring a patch based on the source reviewed.

### Validation and state
- Documentation-only checkpoint; no production code changed.
- No Android Gradle tests/build, device/provider integration test, or runtime test executed.
- The existing tests cover stream byte boundaries and cleanup behavior, but this pass did not execute them.


## Follow-up — nested SVG recursion and embedded-resource allocation review (2026-12-25 WIB)

### Nested SVG reference recursion
- Reviewed the exact PR-branch implementation in `src/crates/concat-media/src/svg.rs` and upstream resvg/usvg v0.48.1 at its release tag.
- Concat's custom `resolve_string` resolver canonicalizes external image paths and rejects paths outside the SVG's containing directory. This is an important path-confinement control, but it does not track already-parsed SVG files or impose a nested-SVG depth limit.
- Upstream usvg v0.48.1's default string resolver reads a referenced image file completely with `std::fs::read`. When the detected image format is SVG/SVGZ, it calls `load_sub_svg()`; that calls `Tree::from_data_nested()`, which parses nested image references with a resolver that forwards data-URI resolution and ignores external-file references only inside that nested tree. For a nested SVG's own sibling reference, the outer configured resolver remains the one used while parsing the nested tree.
- The reviewed path therefore permits same-directory SVG files to refer to one another recursively (for example, A.svg includes B.svg and B.svg includes A.svg). No cycle/visited-set or explicit nesting-depth guard was identified in the reviewed Concat resolver or upstream parser path. This can plausibly cause unbounded recursive parsing/stack exhaustion, but no reproducer was run; do not call this a confirmed crash or exploitable vulnerability yet.
- Candidate: `MEDIA-SVG-NESTED-RECURSION-001` — **LOCAL INPUT PARSER-RESOURCE-EXHAUSTION HARDENING GAP; NOT REPRODUCED**.
- Separate related boundary: sibling raster references are loaded as full byte vectors by the upstream default resolver, and data URIs are decoded fully before image-kind resolution. Concat currently has no independent byte ceiling for those referenced resources or decoded data URI payloads. This is source-confirmed unbounded allocation behavior, not a demonstrated OOM.
- SVGZ remains separately covered by `MEDIA-SVG-SVGZ-UNBOUNDED-INPUT-001`: full source read plus upstream gzip `read_to_end()` without an output limit.

### Mitigation direction (not implemented)
- Add a bounded, cycle-aware resolver for external SVG image references. Track canonical paths along the active parse chain (not a global visited set that would incorrectly reject legitimate reuse) and enforce a conservative maximum nesting depth; reject only the cyclic/depth-exceeding reference while preserving the parent SVG.
- Enforce byte limits while actually reading referenced raster/SVG resources, not only via metadata checks. Apply a separate decoded-size ceiling to data URI payloads and a decompressed-output ceiling to SVGZ.
- Preserve legitimate sibling-image references and common design-tool output. The repository has no representative SVG/SVGZ corpus, so do not choose arbitrary thresholds or change production behavior until sample compatibility is checked.
- Add regression fixtures for direct self-reference, two-file cycles, an allowed shallow nested SVG, repeated non-cyclic reuse, oversized raster references, oversized data URI payloads, and SVGZ expansion. Include platform-independent tests where possible.

### Windows import worker lifecycle follow-up
- Reconfirmed that the Windows/shared desktop import handler submits one project-scoped I/O job and probes the supplied paths sequentially. Project-epoch ownership prevents stale result delivery and queued jobs for a closed project are cancelled by the scheduler; however, the running closure does not check cancellation between individual files.
- Scheduler queue bounds limit the number of queued jobs, not the number of paths or total bytes inside one import job. This remains a separate batch-resource hardening gap; no runtime exhaustion was reproduced.

### Validation and state
- Source review only. No SVG cycle fixture was executed, no stack/OOM behavior was reproduced, and no builds or tests were run.
- No production code changed in this pass; this entry records a candidate and a bounded mitigation design only.
- PR #8 remains open and unmerged at the previously verified head. No CI result is inferred from this documentation update.


## Correction — nested SVG external-reference cycle assessment (2026-12-25 WIB)

- A closer read of upstream usvg v0.48.1 `Tree::from_data_nested()` shows that it constructs nested options with `resolve_string: Box::new(|_, _| None)`. This deliberately disables external-file image references inside a nested SVG.
- Therefore the previously described two-file external cycle (A.svg -> B.svg -> A.svg) is **not supported by the reviewed resolver path**: B.svg is parsed as a nested SVG, but its attempt to load A.svg through an external path is rejected by the nested resolver. The earlier candidate `MEDIA-SVG-NESTED-RECURSION-001` is withdrawn as an external-file cycle finding. Do not report that cycle as a vulnerability or active finding.
- Data-URI resolution is forwarded into nested SVG parsing, so finite nested data-URI SVG payloads can still cause repeated decode/parse work proportional to their nested structure; no self-referential external-file cycle was established. The size/allocation boundary for data URIs remains a valid source-review hardening concern.
- The confirmed source-level concerns retained from the prior section are: (1) full unbounded read of the top-level SVG/SVGZ source; (2) unbounded SVGZ decompression via upstream `read_to_end()`; (3) full-file reads for external image resources referenced by the top-level SVG; and (4) full data-URI decoding. These remain **resource-boundary hardening gaps, not reproduced vulnerabilities**.
- Mitigation direction is narrowed accordingly: bounded source/resource reads, bounded SVGZ output, and bounded data-URI decoding. A cycle detector for external nested SVG references is not justified by the reviewed behavior. Keep tests for sibling SVG inclusion and nested data-URI size limits; do not add a cycle regression test for an unsupported external-file cycle.
- This correction is documentation-only. No production code changed and no tests/builds were run.


## Follow-up — FFmpeg imported-playlist protocol boundary (2026-12-25 WIB)

### Source path and input options
- Re-read src/crates/concat-media/src/probe.rs: probe(path) first resolves SVG through svg::readable(), then calls ffmpeg::format::input(&drawn) directly. No explicit per-input dictionary/options are supplied at this call site.
- Re-read media decode input sites in src/crates/concat-media/src/decode.rs: the reviewed open sites likewise call ffmpeg::format::input(path) / ffmpeg::format::input(&path) without an explicit protocol whitelist at those call sites.
- Re-read Android's exact FFmpeg build recipe src/scripts/ffmpeg-mobile.sh: it configures FFmpeg 8.1.4 with static libraries and a set of feature exclusions, but does not pass --disable-protocols, nor a selective --enable-protocol=... allowlist. FFmpeg's official protocol documentation states that supported protocols are enabled by default unless disabled at configure time, and that input protocol_whitelist is the mechanism to restrict protocols. This makes the Android build configuration a meaningful exposure candidate; exact registered protocol list in the resulting app binary has not been enumerated.
- Windows ships the pinned BtbN FFmpeg 8.1.3-9 LGPL shared archive from scripts/ci/deps.lock. The repo does not contain its configure log or exact protocol list. Do not infer the Windows archive's registered protocols from Android's separately built FFmpeg or from FFmpeg defaults alone.
- Windows desktop import accepts filesystem paths from drag-and-drop and has a File > Import route with no extension filter. The media probe auto-detects formats via libavformat. A local playlist/container whose contents reference other URLs or local resources is therefore a concrete input class to test. Android's visual picker and audio document picker have narrower declared MIME filters, and provider MIME behavior / playlist reachability remain unverified.

### Security interpretation
- A user-selected playlist or container can potentially cause libavformat to open nested resources if the selected demuxer supports them and the shipped build registers the necessary protocols. This could include network destinations or additional local files depending on the format and protocol set.
- No protocol_whitelist is passed at the reviewed probe/decode open sites. No test against a real packaged Concat binary was run, no loopback listener was used, and no private-network request or arbitrary local-file read was reproduced.
- Candidate: MEDIA-FFMPEG-NESTED-INPUT-PROTOCOL-001 — **UNVERIFIED NESTED-INPUT RESOURCE-ACCESS HARDENING GAP; NOT A CONFIRMED SSRF OR ARBITRARY-FILE-READ VULNERABILITY**.
- This is separate from the Windows desktop batch-resource finding and the SVG byte/decompression limits.
- Do not add a blanket file-only allowlist without checking supported local media formats and nested local references. Next validation should enumerate actual protocols/demuxers from the exact Android and Windows shipped builds, then use controlled fixtures and a loopback-only listener to determine whether importing a local playlist triggers nested network access. If the risk is confirmed, apply a narrow per-input policy that retains required local-file workflows and blocks unnecessary network protocols; test all supported playlist/container formats and normal media.
- Also inspect FFmpeg probing limits (probesize, analyzeduration, stream count, and read timeouts) separately; no explicit hardening options were visible at the reviewed open call sites, but runtime defaults and demuxer-specific behavior have not yet been measured.

### Validation and state
- Static source review plus official FFmpeg protocol documentation. No runtime reproduction, build, or tests executed.
- No production code changed in this pass. The candidate is recorded without asserting exploitability.


## Follow-up — FFmpeg open-call inventory and scope refinement (2026-12-25 WIB)

- Expanded the source inventory beyond media probing:
  - probe.rs opens the probed media path through ffmpeg::format::input().
  - decode.rs has three additional input-open call sites; these are used by decoder paths.
  - audio.rs opens project clip paths during audio mixing and opens both source video/audio paths during mux.
  - The reviewed production call sites use the convenience input() API and do not pass a caller-supplied AVOption dictionary or protocol whitelist.
  - Some audio.rs occurrences open Concat-generated output files in tests; these are not separate user-controlled entry points and should not be counted as additional exposure paths.
- This confirms the missing explicit protocol policy is shared by multiple input consumers, not just the initial import probe. A malicious local playlist imported into a project may be opened again during decode or audio processing, depending on the selected stream and operation.
- It does not prove every imported format can trigger nested access: actual demuxer detection, protocol registration in each platform's FFmpeg binary, file-extension/MIME routing, and demuxer-specific nested-resource behavior still need runtime verification.
- Refined candidate MEDIA-FFMPEG-NESTED-INPUT-PROTOCOL-001 remains **UNVERIFIED NESTED-INPUT RESOURCE-ACCESS HARDENING GAP; NOT A CONFIRMED SSRF OR ARBITRARY-FILE-READ VULNERABILITY**.
- No production change. No build, tests, or packaged-binary runtime test performed.



## Follow-up — SVG allocation paths and FFmpeg 8.1.4 probe defaults (2026-12-25 WIB)

### SVG / SVGZ — exact upstream implementation rechecked
- Re-read Concat's current `src/crates/concat-media/src/svg.rs` and the exact upstream resvg/usvg v0.48.1 source used by the declared `resvg = "0.48"` dependency.
- Top-level SVG path: `readable()` calls `std::fs::read(path)` after metadata/cache checks, then `Tree::from_data()`. No source-byte ceiling is applied before the full allocation.
- SVGZ path: usvg v0.48.1's `decompress_svgz()` constructs a `GzDecoder` and calls `read_to_end()` into an expanding `Vec`; there is no decompressed-output ceiling in that function.
- Referenced image path: upstream default string resolver calls `std::fs::read(&path)` before classifying the image. Concat wraps this resolver with canonical path confinement, but does not bound bytes read for an allowed sibling image.
- Data URI path: upstream `get_href_data()` calls `decode_to_vec()` before invoking Concat's resolver callback. The resolver extension point receives already-decoded bytes, so Concat's current callback cannot prevent that allocation after the fact.
- usvg exposes custom data and string resolver callbacks, but its public data callback receives a decoded `Arc<Vec<u8>>`; a strict pre-decode limit may require a controlled parser fork/upstream API change or a pre-scan/restricted parsing layer. Do not claim the current callback alone solves the data-URI allocation.
- usvg's default features include `svgz`; the `svgz` feature maps to flate2. Disabling that feature and performing a bounded gzip decode in Concat before calling the parser is a plausible route for top-level SVGZ, but must be checked against resvg's feature unification and nested SVG behavior before implementation.
- The 3840px raster output cap is downstream of source read, XML parse, resource resolution and SVGZ decompression; it does not bound those earlier allocations.
- Candidate `MEDIA-SVG-SVGZ-UNBOUNDED-INPUT-001` remains **LOCAL INPUT RESOURCE-EXHAUSTION HARDENING GAP; NOT REPRODUCED**. No crafted expansion, OOM, crash, or hang was tested.
- No arbitrary threshold or production patch selected because the repository has no representative SVG/SVGZ design corpus. Proposed design remains: bounded actual source reads, bounded gzip output, bounded sibling-resource reads, and a pre-decode data-URI ceiling where technically enforceable; preserve supported sibling images and common design-tool files.

### FFmpeg 8.1.4 probing defaults — source-verified, not runtime measured
- Exact Android build recipe pins FFmpeg 8.1.4 and does not pass `--disable-protocols` or a selective protocol allowlist. It also does not add per-input FFmpeg options in the reviewed build recipe.
- Exact FFmpeg 8.1.4 `libavformat/options_table.h` declares generic `probesize` default as 5,000,000 bytes and `max_analyze_duration` default as 0 (heuristic).
- Exact FFmpeg 8.1.4 `libavformat/demux.c` resolves the zero analyze-duration value to 5 seconds for most formats, with larger special cases for FLV (90 seconds per stream) and MPEG/MPEG-TS (7 seconds); subtitle analysis is 30 seconds.
- These are useful default probe bounds, but they are not a global import deadline, a hard total-I/O cap across every demuxer, or a bound on all later decode/mix work. They do not replace a per-input protocol policy or a bounded batch-import policy.
- FFmpeg's public `AVFormatContext` documentation says `max_streams` is a caller-set decoding limit. This review did not yet verify the initialized default value used by the exact shipped Android/Windows binaries, so no numeric stream-count limit is asserted here.
- No explicit `probesize`, `analyzeduration`, `max_streams`, interrupt callback, or protocol whitelist is passed at Concat's reviewed `ffmpeg::format::input()` call sites.
- Android configuration is source-verified; the actual registered protocol/demuxer list in the packaged app binary remains unknown. Windows uses a pinned BtbN FFmpeg 8.1.3-9 LGPL archive, but the repository does not include its exact configure log/protocol list. Do not extrapolate Android build facts to Windows.
- Candidate `MEDIA-FFMPEG-NESTED-INPUT-PROTOCOL-001` remains **UNVERIFIED NESTED-INPUT RESOURCE-ACCESS HARDENING GAP; NOT A CONFIRMED SSRF OR ARBITRARY-FILE-READ VULNERABILITY**. No loopback fixture or packaged-binary test has been run.

### Validation and state
- Source-only review of Concat's PR branch, upstream usvg v0.48.1, and FFmpeg n8.1.4 source.
- No production code changed. No Rust/Android/Windows build or test was executed. No packaged binary protocol enumeration, loopback test, or resource-exhaustion reproduction was performed.
- PR #8 remains open and unmerged at the previously verified commit until this checkpoint update is committed; re-fetch PR head and CI state after the write.



## Follow-up — FFmpeg stream-count defaults and resvg feature/decoder boundary (2026-12-25 WIB)

### FFmpeg 8.1.4 defaults clarified
- Read the exact upstream FFmpeg n8.1.4 `libavformat/options_table.h`, matching the Android build recipe's FFmpeg version.
- In addition to the previously recorded 5,000,000-byte `probesize` and zero/heuristic `analyzeduration`, the source declares:
  - `max_streams = 1000`
  - `max_probe_packets = 2500`
  - `indexmem = 1 MiB per stream`
  - `formatprobesize = PROBE_BUF_MAX` (symbolic compile-time constant; no numeric value asserted in this checkpoint).
- `avformat_new_stream()` checks `s->nb_streams >= s->max_streams` before adding another stream. Thus the default 1,000-stream cap is a real library guard, not an unlimited stream count. However, 1,000 is a generous ceiling for a consumer editor and can still permit high metadata/allocation cost. Concat does not override it at reviewed input-open call sites.
- `max_probe_packets` limits packets probed per codec stream, not total packets read by every demuxer or all later decoding. The analyze-duration heuristic is format-specific and is not a hard wall-clock deadline.
- Security interpretation refined: FFmpeg does have meaningful default probe and stream-count guards. The gap is lack of app-specific tighter limits, cancellation/deadline enforcement and per-import resource budgets—not absence of all FFmpeg bounds. No excessive-stream fixture or resource exhaustion was reproduced. Do not label this a confirmed vulnerability.

### resvg/usvg feature graph and practical SVG mitigation
- Exact upstream resvg v0.48.1 `Cargo.toml` declares default features `svgz`, `text`, `system-fonts`, `memmap-fonts`, and `raster-images`. Concat's `resvg = "0.48"` dependency does not disable defaults, so SVGZ support is enabled in the dependency graph.
- usvg v0.48.1's `svgz` feature enables flate2. Its top-level `Tree::from_data()` calls `decompress_svgz()`, whose `GzDecoder::read_to_end()` is unbounded.
- A plausible bounded top-level SVGZ route is to disable resvg default features selectively while retaining required text/system-font/raster-image features, then perform a Concat-owned gzip decode with a hard output cap and pass only bounded uncompressed SVG bytes to usvg. This is a design candidate only; Cargo feature unification and Slint's other resvg/usvg dependencies must be checked before assuming the feature can actually be disabled in the final graph.
- Exact usvg v0.48.1 `get_href_data()` calls `data_url::DataUrl::process()` then `decode_to_vec()` before invoking the configured `resolve_data` callback. The public resolver therefore cannot enforce a pre-decode size cap. A strict data-URI allocation ceiling likely requires an upstream parser API change/fork or a safe pre-parser policy; a post-decode callback size check only bounds subsequent processing, not the already incurred allocation.
- The default external string resolver calls `std::fs::read()` before classifying the resource. Concat's canonical-path wrapper constrains location but does not constrain the read size. Replacing it with a custom bounded file reader is feasible at Concat's resolver boundary, provided it preserves image magic detection and SVG/SVGZ handling.
- Top-level source read can be bounded directly by reading from an opened file with a byte-limited reader rather than relying only on metadata (which is subject to races). A separate output cap is still required for SVGZ decompression.
- No patch was made because the repository has no representative SVG/SVGZ corpus and the exact final feature graph (including Slint) has not been resolved. No arbitrary byte thresholds selected.

### Status and validation
- Static source review only. No build, test, runtime fixture, or packaged binary inspection was performed.
- No production code changed. FFmpeg stream count default and SVG parser feature behavior are documented as source-verified implementation facts; no exploitation or crash is claimed.


## Follow-up — FFmpeg wrapper API and Android quota verification (2026-12-25 WIB)

### FFmpeg wrapper capability — verified; no production change
- The branch's `src/Cargo.lock` pins `ffmpeg-the-third 6.0.0+ffmpeg-9.0` (registry checksum recorded in the lockfile), not the older 5.x line.
- The wrapper exposes `format::input_with_dictionary`, which passes an `AVDictionary` to `avformat_open_input`; it also exposes an interrupt-callback input opener. This establishes that a future hardening change can pass selected FFmpeg input options and cancellation/deadline callbacks through the existing Rust wrapper, rather than requiring an immediate wrapper replacement. Docs: https://docs.rs/ffmpeg-the-third/6.0.0+ffmpeg-9.0/ffmpeg_the_third/format/fn.input_with_dictionary.html and https://docs.rs/ffmpeg-the-third/6.0.0+ffmpeg-9.0/ffmpeg_the_third/format/fn.input_with_interrupt.html.
- Important implementation detail from the wrapper source: `input_with_dictionary` passes the dictionary to `avformat_open_input`, then invokes `avformat_find_stream_info` with a null options pointer. The separate interrupt opener installs the interrupt callback before open and stream-info discovery. Do not assume one API automatically supplies both controls; verify the exact 6.0 wrapper surface/source before designing a combined opener.
- Concat's reviewed production call sites still use the convenience `ffmpeg::format::input(...)` path; no app-specific protocol whitelist, tighter probe options, or interrupt deadline was found in those reviewed paths.
- This is a **confirmed hardening opportunity**, not evidence that a remote request, SSRF, arbitrary file read, or resource-exhaustion exploit has been reproduced. No FFmpeg option policy or patch was applied because local playlist/nested-file workflows and supported formats must first be inventoried and tested on the shipped Android and Windows builds.

### Android batch quota — source revalidation
- Re-fetched `EditorViewModel.withPickedFiles`: it rejects empty selections and more than 50 URIs, tracks cumulative bytes, and passes `minOf(MAX_PICKED_FILE_BYTES, MAX_PICKED_BATCH_BYTES - totalBytes)` to the streaming copy for each subsequent file. The copy rejects a chunk that would exceed the remaining allowance before writing that chunk. The 4 GiB aggregate and 1 GiB per-file ceilings are therefore present in the reviewed source path.
- The reviewed unit tests cover per-file streaming boundary/partial cleanup and batch cleanup behavior. No dedicated test was identified that drives a multi-file batch across the 4 GiB aggregate boundary through `withPickedFiles`; this remains a test-coverage gap, not evidence the quota is bypassed.
- The ViewModel path is private and no Android Gradle test/build could be executed in this environment. No test success is claimed.

### PR and validation status
- PR #8 remains open, unmerged, and mergeable. Its current head is verified as `2a5d2fbe4111dd704871b6b13a6f0fc6a2912d71`.
- No production code was changed in this follow-up; this checkpoint records source and wrapper-API research only.
- Rust formatting/Cargo checks, Android Gradle tests/build, Windows tests, runtime protocol fixtures, and CI execution remain unverified. No new vulnerability was reproduced.


## Follow-up — Android batch quota and native API trust boundary (2026-12-25 WIB)

- Re-reviewed the Android batch import implementation in `EditorViewModel.kt` and `MediaImport.kt`.
- Confirmed the Android client rejects more than 50 picked URIs before copying. It maintains a running byte total and passes the remaining aggregate allowance into the streaming copy helper for each next file. The per-file ceiling is the smaller of 1 GiB and the remaining 4 GiB batch allowance.
- The stream helper checks the actual bytes read before writing a chunk. Provider-reported size metadata is not trusted for enforcement. A final over-limit read can consume at most the fixed 1 MiB buffer before rejection; that excess chunk is not written.
- Cleanup remains conservative: failures before the native batch request remove copied files; once the native request starts, ambiguous transport/cancellation outcomes preserve copies because the document transaction may have committed without a reply.
- Re-reviewed `Request::MediaImportBatch` and `Api::import_batch` in `src/crates/concat-api/src/message.rs` and `src/crates/concat-api/src/lib.rs`. The native API independently enforces non-empty batches and a maximum of 50 paths, validates the start time and open project, and probes all files before mutating the document. It does **not** independently enforce a per-file or aggregate byte ceiling.
- Assessment: **DEFENSE-IN-DEPTH GAP / TRUST-BOUNDARY DEPENDENCY; NOT A DEMONSTRATED REMOTE OR LOCAL EXPLOIT**. The reviewed Android UI path does apply the byte quota before invoking the API. The native request accepts filesystem paths, so any other caller able to invoke this API can bypass the Android copy-layer byte quota. No evidence in this pass establishes an untrusted external caller or a practical exploit path to this request.
- Follow-up: map all callers and the API transport boundary before adding native file-size limits. If the API is reachable by other local clients, define a consistent byte policy there as well; avoid a second, conflicting threshold without checking desktop/MCP workflows.
- No production code changed in this follow-up. No tests, Android build, Rust build, or runtime reproduction were executed.

## Current PR and validation status — 2026-12-25 WIB

- PR #8 remains open and unmerged at the latest status check: https://github.com/sabathuza/Concat-Audit-Fork/pull/8
- Previously recorded checkpoint commit: `2a5d2fbe4111dd704871b6b13a6f0fc6a2912d71`.
- GitHub Actions lookup for that commit returned no associated `pull_request` workflow runs. This is not a passing CI result.
- No local build or test result is claimed. Android Gradle tests, Rust tests/fmt/clippy, and Windows runtime checks remain unexecuted.


## Scope correction — Android/native API import-size boundary (2026-12-25 WIB)

- Traced the Android bridge end to end: `NativeEngineBridge.call()` invokes the UniFFI `EditorApi.call()` directly in the app process; `concat-mobile/src/api.rs` parses the JSON request and dispatches to `concat_api::Api`. No Android socket listener or remote request path was identified in the reviewed bridge.
- The desktop JSON-RPC/MCP server is a separate transport. Its callers must authenticate with the server token; the server then dispatches typed API requests. The server's documented purpose is to let local scripts/agents operate the same editor API.
- `media.importBatch` accepts filesystem paths, which is intentional for desktop and automation workflows. The Android UI separately copies picker content into app-private storage and enforces its own 1 GiB/file and 4 GiB/batch byte budgets before calling the in-process API.
- **Correction to prior wording:** absence of a universal byte ceiling in `Api::import_batch` is not, by itself, a security vulnerability or a demonstrated defense-in-depth defect. Applying the Android 4 GiB ceiling globally could break legitimate desktop workflows and has no established threat-model basis. Treat the Android copy-layer budget as a client-specific resource policy; revisit a native/global cap only if a defined caller or threat model requires it and professional media compatibility is measured.
- The Rust API still independently enforces a non-empty batch and a maximum of 50 paths, validates the start time and open session, probes all paths before document mutation, and commits media/placement atomically.
- Android unit tests cover the streaming helper's exact byte boundary and rejection cleanup, plus failure/cancellation cleanup. They do not directly exercise the ViewModel's multi-file running-total propagation across multiple content URIs. This is a **test-coverage gap**, not evidence that the arithmetic/limit is bypassable: source review shows the remaining allowance is passed to each next stream copy.
- No patch was made. No exploit or quota bypass was reproduced. No build or test suite was executed in this pass.


## Correction — Android native API exposure and batch quota assessment (2026-12-25 WIB)

- Follow-up inspection traced the Android bridge from `NativeEngineBridge.kt` to `src/crates/concat-mobile/src/api.rs`.
- `EditorApi.call(String)` parses a JSON request and dispatches it to the shared API. The Kotlin bridge constructs this object inside the app process and stores it as a private implementation detail of `NativeEngineBridge`.
- The inspected Android manifest/bridge paths do not expose this API through an exported Android service, ContentProvider, receiver, Binder interface, or network listener. The JNI functions in `concat-mobile/src/jni.rs` are limited to initialization and native-window acquisition; they do not expose arbitrary API dispatch to other apps.
- The shared `concat-api` is also used by desktop transports. The optional authenticated JSON-RPC server can dispatch typed API requests, but it is a separate configured transport; the Android app's in-process UniFFI bridge is not that server. The MCP tool catalogue exposes `media_import`, not a dedicated `media_import_batch` tool.
- Revised assessment: the absence of a second byte ceiling in `Api::import_batch` is **NOT A CONFIRMED ANDROID SECURITY FINDING** on the reviewed call graph. The 4 GiB aggregate ceiling is enforced in the Android picker copy path before the request reaches the in-process native API. A caller able to execute arbitrary code inside the app process is outside the demonstrated external attack surface here.
- Retain a possible defense-in-depth improvement only if future transports expose batch import to less-trusted callers. Any such policy must account for desktop/MCP workflows and existing support for large media.
- This correction supersedes the prior checkpoint wording that described the native byte-ceiling omission as a trust-boundary gap without first establishing an external caller.
- No production code changed. No tests/build/runtime tests were run.


## Follow-up — JSON-RPC authentication line-cap boundary (2026-12-25 WIB)

- Reviewed `src/crates/concat-server/src/json.rs`, especially `first_line()`, `MAX_AUTH_LINE`, `MAX_PENDING`, and `AUTH_TIMEOUT`.
- Found a boundary-check ordering defect: `first_line()` searched for and returned a newline-terminated nonblank line before checking the remaining buffer length against `MAX_AUTH_LINE`. A line that crossed the cap in the same read that delivered its newline could therefore be accepted by the authentication parser.
- Important impact refinement: the read buffer is fixed at 512 bytes. If an oversized line arrives without its newline in that final chunk, the next loop checks the buffer and drops it. Thus this is a **bounded authentication-line cap bypass of at most one 512-byte read chunk**, not an unbounded-buffer or demonstrated memory-exhaustion vulnerability. No OOM or service crash was reproduced.
- The authentication line is read before the token is verified. The configured 5-second whole-handshake deadline and 32 pending-connection cap remain in force. The defect affects the optional JSON-RPC server transport, not the Android in-process UniFFI bridge.
- Patch applied in `src/crates/concat-server/src/json.rs`: check the newline position against `MAX_AUTH_LINE` before splitting/returning the completed line. Added regression test `an_auth_line_over_the_cap_is_dropped_even_when_terminated`, which sends a valid auth JSON object with padding beyond the cap and expects the connection to close.
- Patch commits:
  - `58c79a7d163614e040745bcda7251e7f78e21b6f` — initial source fix and regression test.
  - `c6e3ded3595a77d86e6516a37ff7d6e45cce6bc8` — corrected test newline to send a real line terminator.
- Verification: GitHub commit metadata/diff was fetched for both commits. The source now writes an actual newline in the test. **The Rust test has not been executed**, and no build/fmt/clippy result is claimed.
- Classification: **LOW-SEVERITY INPUT-LIMIT ENFORCEMENT BUG; FIXED IN SOURCE, NOT TEST-VERIFIED**. This is not evidence of arbitrary unauthenticated code execution or a confirmed major DoS.
