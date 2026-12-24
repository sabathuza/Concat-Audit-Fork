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

### Network and account
- `src/crates/concat-host/src/net.rs`: HTTPS/TLS with certificate validation and trust modes.
- `account.rs`: optional device-code login to Concat Hub. `CONCAT_HUB` override accepts both HTTP and HTTPS; default is `https://concatapp.com`.
- Risk: configuring an untrusted HTTP Hub can expose a Bearer token in transit.
- Android/Linux token storage uses a local file with Unix mode 0600; it is in private app storage on Android but is not Android Keystore-backed encryption.
- `updates.rs`: update manifest fetched from GitHub with shipped trust; package SHA-256 is checked. Hash validation depends on trust in manifest/source.
- `models.rs` and `concat-speech/src/transcribe.rs`: model downloads from GitHub/Hugging Face with SHA-256 checks.
- `packs.rs`: package index signature, file hashes, size/count limits, and path validation observed; loader/symlink audit remains incomplete.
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
