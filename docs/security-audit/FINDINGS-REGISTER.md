# Concat Security Audit — Findings Register

Last updated: 2026-12-24 (WIB), AppImage update-path follow-up  
Repository: sabathuza/Concat-Audit-Fork  
Audit status: Ongoing. This is not a security certification.

## Scope discipline

- Findings are explicitly scoped to **upstream v0.2.14**, **current fork/main**, or both. A fix committed to the fork does not remediate an already-published upstream release.
- Upstream v0.2.14 findings were verified against the exact jub0t/Concat v0.2.14 tag. The tag does not contain the current-main account.rs or packs.rs; do not transfer HUB-HTTP-001 or current-main pack trust-chain details to that release.
- “Confirmed” means confirmed by source inspection, not necessarily reproduced at runtime.
- Targeted source patches and regression tests have since been committed for MCP write-root enforcement, empty-root fail-closed behavior, and Android partial-copy cleanup. No build, Rust/Kotlin test run, Android device test, GPU runtime test, or exploit reproduction has yet been completed.

## Findings

| ID | Status | Scope | Impact / evidence |
|---|---|---|---|
| MODEL-PARTIAL-SYMLINK-001 | **Confirmed source-level arbitrary-file overwrite; fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | models::download() previously used metadata(partial) followed by File::create/append(partial), which follows a planted symlink at the `.part` path; a multiply-linked regular file is also writable through the shared inode even with O_NOFOLLOW. A download could truncate/write a target outside the model/update folder. Current fork opens the partial once with O_NOFOLLOW on Unix and OPEN_REPARSE_POINT plus reparse-point rejection on Windows, rejects Unix/Windows link counts above one, validates a regular file, and retains that handle through streaming. Unix regression tests cover both symlink and hard-link targets remaining unchanged. Source-level local filesystem attack; requires write access to the app's private data folder; no remote exploit claim. Tests not run. |

| UPDATE-APPIMAGE-SYMLINK-001 | **Confirmed source-level arbitrary-file overwrite during AppImage replacement; fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | `replace_appimage()` used `std::fs::copy(package, target + ".new")`; a pre-existing symlink at that predictable staging path is followed and its target truncated/written during an update. Fork now reserves a unique sibling using `create_new(true)`, copies through the opened handle, syncs, sets executable permissions, and renames the reserved entry over the AppImage. Unix regression test plants the former `.new` symlink and verifies its outside victim is unchanged. Commits: `a118091de264b4609b79fd6539ec36ed6a27c63c`, `4f465ca5f4ef92a480b94682abd6d45a39949cbb`, `4457776bbe2b18a6a795412178d532e2ab572a8c`. Tests/build not run. Local same-user/writable-AppImage-directory threat boundary; not remote unauthenticated. |
| MODEL-ADOPT-SYMLINK-001 | **Confirmed source-level arbitrary-file overwrite in user-model adoption; fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | `models::adopt()` used predictable `partial.with_extension("chosen")` with `File::create()`, which follows a planted symlink and truncates/writes its target while copying a user-supplied model. Fork now reserves a unique sibling with `OpenOptions::create_new(true)` and writes through the returned handle; a Unix regression test plants the old predictable symlink and checks that the outside victim remains unchanged while adoption succeeds. Commit: `f5acf8a0627034460f941ff7bcd4b6065f07eb7d`. Tests/build not run. Local same-user/private-data-directory threat boundary; not remote unauthenticated. |
| MCP-WRITE-ROOTS-001 | **Confirmed source bypass; expanded fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | ProjectOpen and save paths previously bypassed writable(). Api::open() and Api::save() now enforce roots; close(save=true) shares the guarded save path. ProjectOpen canonicalizes and re-checks the path before adopting. API create/instantiate canonicalize and re-check the parent location. Project-local symlink write sinks in concat.lock, project.opened.concat, and template assets are separately patched. Outside-root, in-root, and Unix symlink regression tests added. No Rust test/build execution yet. |
| MCP-TCP-CLEAR-001 | **Confirmed configuration-dependent cleartext risk; default and UI warning are positive controls** | Upstream v0.2.14 + current fork/main | The window backend connects to the JSON-RPC server over plain TCP using CONCAT_API_ADDRESS + CONCAT_API_TOKEN; no TLS is present. A token authenticates but does not encrypt. Remote use over an untrusted network exposes token and traffic. |
| MCP-READ-ROOTS-001 | **Confirmed on v0.2.14; partially superseded on patched fork** | Upstream v0.2.14 + current fork/main | MediaProbe remains unrestricted. ProjectOpen is now refused outside configured roots because it creates a writable session and lock; the API no longer permits external project opens under restricted roots. |
| SHADER-LOOP-001 | **Confirmed static validation weakness; partial fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | Fork/main now excludes switch-local breaks, literal/named-constant false break-if, statically false if branches, and simple constant comparisons/logical expressions (including named constants) that evaluate false. Dynamic conditional breaks and dynamic break-if still do not prove termination. A conservative constant-expression evaluator and regression tests are committed; tests/build/GPU run pending. No test/GPU run exists; keep open. |
| PROJECT-EFFECTS-SYMLINK-001 | **Confirmed source-level write/delete outside project through effects symlink; current fork fix committed, tests pending** | Current fork/main only; carried.rs is absent from upstream v0.2.14 | Session::write_save() invokes carried::carry(); the prior implementation followed project/effects when copying library/user effect packages and pruning unused package folders. A project-local effects symlink to an outside directory could therefore cause writes and deletions outside the project on save. Fork now refuses symlink/reparse-point effects roots and uses create_dir/create_new for staging and copied files. Unix regression test covers outside write/prune. Tests not run. |
| TEMPLATE-ASSETS-SYMLINK-001 | **Confirmed source-level arbitrary-file overwrite during template instantiation; fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | ProjectInstantiate checked only the parent location; projects::create() accepted a pre-existing non-project destination folder. templates::copy_assets() used create_dir_all() and std::fs::copy(), so a pre-existing assets symlink to an outside directory caused asset copies to overwrite matching outside files. Fork now refuses any pre-existing project destination, uses create_dir for the assets folder and create_new for each asset, skips symlinked asset/poster sources, and canonicalizes/rechecks API destinations. Tests not run. Local malicious-folder scenario. |
| PROJECT-SNAPSHOT-SYMLINK-001 | **Confirmed source-level arbitrary-file overwrite during project open; fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | Session::open() used std::fs::copy(document, project.opened.concat), which follows a symlink at the destination and overwrites its outside target when opening a project. Fork now streams to a create_new sibling temporary and renames over the directory entry; Unix regression test verifies an outside symlink target remains unchanged. Test not run. Local malicious-project scenario. |
| PROJECT-LOCK-SYMLINK-001 | **Confirmed source-level arbitrary-file overwrite via project lock symlink; fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | ProjectLock::acquire() opened concat.lock following symlinks, then set_len(0)/write_all() overwrote the symlink target. Because Api::open() acquires this lock after project-root validation, a project inside an allowed root could contain a lock symlink to an outside file and bypass the configured write boundary. Fork now opens with O_NOFOLLOW on Unix and OPEN_REPARSE_POINT/reparse-point rejection on Windows, and rejects link counts greater than one before truncation (stable Win32 handle query on Windows); Unix symlink and hard-link regression tests assert outside victim bytes remain unchanged. Test not run. Local malicious-project scenario; not remote unauthenticated. |
| UPDATE-WINDOWS-PATH-001 | **Confirmed source-level path containment weakness; fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | package_from_manifest() rejected separators and dot-prefixed names but not colon. On Windows a drive-relative filename such as D:evil.exe can carry a drive prefix through PathBuf::join and place updater partial/final files outside the intended updates folder. Exploitability depends on malicious/compromised trusted release metadata; not an unauthenticated network path. Fork rejects colon and tests D:evil.exe; tests not run. |
| ANDROID-BACKUP-001 | **Confirmed default-backup exposure; policy decision required** | Upstream v0.2.14 + current fork/main | The base AndroidManifest.xml omits allowBackup, fullBackupContent and dataExtractionRules; absent a merged-manifest override, allowBackup defaults true. The merged manifest was not inspected. ConcatApplication stores projects under getExternalFilesDir(null)/Concat and picked media under filesDir/media, both included in Android Auto Backup by default when device backup is enabled. Android documents a 25 MB per-app quota; this is a privacy/retention design issue, not proof of unauthorized access. Decide whether projects should back up and whether imported media/logs should be excluded. No runtime backup was performed. |
| ANDROID-IMPORT-PARTIAL-001 | **Confirmed on v0.2.14; expanded fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | copyIn() uses a unique temp target and removes it on stream-copy, close, or cancellation failure. Replace, cover, import, overlay-import, and subtitle-import now copy on IO, preserve the file reference across the cancellable dispatcher handoff, and adopt on the caller's dispatcher; failed/cancelled adoption deletes only the new file, while successful project imports retain it because the media bin references it and successful subtitle parsing deletes its temporary copy. Cleanup failure is surfaced as a suppressed IOException. JVM tests cover partial/close/copy-cancellation failure, adoption failure/cancellation, success retention, and duplicate names. Tests not run. |
| HUB-HTTP-001 | **Current fork/main mitigated in production constructors; tests pending** | Current fork/main only; not a v0.2.14 finding | Hub::new() now accepts only HTTPS CONCAT_HUB overrides; plaintext HTTP falls back to the built-in HTTPS endpoint. Hub::at(), the only constructor used by loopback HTTP test servers, is now compiled only under cfg(test), so production code cannot construct an HTTP Hub through the public API. Pack sync's HTTP allowance is consequently unreachable from production Hub construction. Regression tests cover HTTPS acceptance and HTTP/invalid fallback. No test/build run yet. Upstream v0.2.14 has no account.rs/packs.rs and is out of scope. |
| ANDROID-IMPORT-SIZE-001 | **Open resource-boundary concern** | Upstream v0.2.14 + current fork/main | copyTo(..., 1 shl 20) sets a 1 MiB buffer, not a maximum size. No explicit byte ceiling or aggregate import budget was found in inspected copyIn paths. Large files may exhaust storage depending on free space and intended support. |
| MCP-ROOTS-TOCTOU-001 | **Hypothesis; unconfirmed** | Upstream v0.2.14 + current fork/main | writable() resolves the deepest existing ancestor and checks containment before later filesystem operations. A concurrent local actor might swap path components between check and use. No race reproduction. |
| CI-PERMISSIONS-001 | **Not substantiated as an exploitable finding; hardening observation** | Upstream v0.2.14 + current fork/main | Upstream workflows lack a uniform top-level read-only default, but inspected jobs have specific scopes in key release paths and effective token permissions depend on repository/org Actions settings. No evidence shows an exploitable excessive token grant. Current fork/main now uses top-level contents: read defaults on six workflows, with writes elevated only in publication jobs; terms.yml remains permissions: {} with job-level scopes. No workflow run/test evidence. |
| MCP-EMPTY-ROOTS-001 | **Confirmed configuration-dependent fail-open; fork fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | When HOME and USERPROFILE were absent, home_root() returned empty; server/headless MCP passed empty roots to an API where empty means unrestricted. home_root() now falls back to current directory, Server::start() rejects no-root startup, and headless MCP uses a final "." fallback. Tests not run. |
| MCP-EMPTY-PATH-ROOT-001 | **Confirmed in upstream v0.2.14; fork source fix committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | restrict_writes_to() previously retained PathBuf("") when canonicalization failed; an empty path can behave as a component prefix and is unsafe as a root. Fork now maps empty entries to current directory and resolves relative roots to absolute paths through the existing-ancestor resolver. Regression tests added, not run. |
| CI-CLA-PAGINATION-001 | **Confirmed upstream governance bypass; fork guard committed, tests pending** | Upstream v0.2.14 + current fork/main (patched fork only) | Pinned contributor-assistant/github-action SHA ca4a40a7d1004f18d9960b404b97e5f30a505a08 fetches commits(first: 100) and reads only the first page despite pageInfo. A contributor after that page can be omitted from CLA checks. Current fork terms.yml now queries totalCount and fails closed above 100 commits or if the count query fails. Signed-off/DCO step separately uses gh api --paginate. Workflow run not observed; governance enforcement gap, not product runtime vulnerability. |

## Positive controls reverified

- Android FileProvider is non-exported with URI grants and exposes only cache exports and app log directories in its path configuration; this was verified against upstream v0.2.14 manifest/file_paths blobs as well as fork/main.
- Upstream v0.2.14 Android manifest does not declare SMS, contacts, location, or camera permissions; it does declare microphone, internet, foreground service/media processing/data sync, notifications, and legacy external-storage write only through API 28.
- Effect-pack trust chain uses an Ed25519 root key to authorize working keys, then working keys sign the index. Serial rollback checks, expiry, SHA-256 checks, restricted IDs/file names, and payload size limits were observed.
- CI and mobile workflow actions are pinned to commit SHAs; Dependabot covers Cargo and GitHub Actions weekly. Mobile release signing secrets are injected only in the gated signing step.
- MCP TCP JSON transport has authentication, bounded request lines, authentication deadlines, connection limits, write timeouts, and bounded outboxes.
- Discovery file writes are atomic and set mode 0600 on Unix.

## Immediate remediation priorities

1. Run and verify MCP write-root and empty-root regression tests; inspect all project disk-write paths and transport startup wiring.
2. Keep MCP TCP on loopback or require an authenticated encrypted tunnel for remote use; document this next to remote connection instructions.
3. Replace shader syntactic-break detection with correct Naga control-flow analysis or conservative rejection; test conditional exits and switch-break semantics.
4. Run Android JVM tests for the partial-copy and adoption-cleanup patch; inspect project media-reference lifecycle before adding any broader garbage collector.
5. Run the new Hub HTTPS-only override tests and inspect every production Hub construction path; ensure no other constructor can create a plaintext endpoint.
6. Keep upstream v0.2.14 workflow permissions gap documented; current fork/main has read-only defaults. Replace/wrap the CLA action with complete paginated commit enumeration and fail closed on incomplete results.
7. Continue exact v0.2.14 tag-specific tracing separately from current fork/main.

## Evidence documents

- docs/security-audit/CHECKPOINT.md — chronological checkpoints and next-work queue.
- docs/security-audit/01-FOLLOWUP-SOURCE-REVIEW.md — detailed source review, evidence SHAs, and limitations.

## Regression coverage added (not yet executed)

Two test-only commits were added to current fork/main:

- d9b89e394060a505426817a17af34ee98b3256aa — API regression tests for outside-root project open, save, and close-with-save.
- dcaf71f6d8dfcd9c5e54c5864d9b2a1c31c5131f — shader regression tests for unreachable conditional break, constant-false break if, and switch-local break.

These tests are **not yet run** and do not resolve the findings. Production source fixes were subsequently committed for MCP root enforcement, default-root fail-closed behavior, and Android partial-copy cleanup; see the remediation sections below. Shader validation remains only partially hardened, with dynamic conditional exits unresolved. Test syntax/compatibility and all source changes still require CI execution.

## Android media-import update (2026-12-24)

The partial-copy cleanup gap in ANDROID-IMPORT-PARTIAL-001 now has a source-level remediation committed on current fork/main:

- EditorViewModel.copyIn() delegates to a helper that creates a unique target and deletes only that new target if stream copy/close fails.
- A JVM test covers injected partial-stream failure; another checks unique targets for repeated display names.
- JUnit 4.13.2 was added for the app's local unit tests.

Commits: 72e0f8fb48f31f6861d405e22baf50379b855770, 5a249d87129e481b0a54d50b8d41c7a662ca6754, 6691ae353d5802a2289e7345b57d5e0989595d94, 255a55df6cf4eb2e14d841854b883cee3e787573.

Status remains **fix committed; tests not executed**. Do not mark this finding verified/resolved until Android Gradle unit tests pass. A separate orphan possibility after a successful copy but failed later import/replace remains to be assessed with reference-aware lifecycle handling.

## MCP write-root remediation update (2026-12-24)

A source patch is committed on current fork/main: Api::open() now checks writable(path) before opening/adopting a project; Api::save() re-checks writable(path) at the disk-write boundary, also covering ProjectClose(save=true). The API docs now explain that ProjectOpen is write-capable because it acquires a project lock and creates an editable session.

Regression coverage includes outside-root open/save/close-save, valid in-root create/edit/save/close, and a Unix symlink from an allowed directory to an outside project. Commits: 59a91954c47412f2610514e7ec6e4228136a8a34, cc3cb799a6387b2682e8a1d4a376b98a7a60de98, e916227c84b451d0c7a7f33f3451445efae21774.

**Status: patch committed; tests/build not run.** Keep MCP-WRITE-ROOTS-001 open pending Rust test execution and review of transport configuration and alternate filesystem write paths.

| MCP-EMPTY-ROOTS-001 | **Confirmed configuration-dependent fail-open; patch committed, unverified** | Current fork/main | When HOME and USERPROFILE were both absent, home_root() returned empty; server and headless MCP passed empty roots to an API where empty means unrestricted writes. Remediation now falls back to current directory, rejects server startup if no root can be named, and gives headless MCP a "." fallback. Tests not run. |

### Shader validation update (2026-12-24)

Current fork/main now rejects three known false-exit patterns: switch-local breaks, breaks in statically false if branches, and literal/named-constant false break-if. This does **not** prove termination for dynamic conditional breaks; the issue remains open. No Rust or GPU tests were run. See follow-up source review section 18.

### CI permissions audit update (2026-12-24)

CI-PERMISSIONS-001 has a source-level remediation committed on current fork/main. Workflow-level `contents: read` defaults are now present in ci.yml, mobile.yml, release.yml, build-app.yml, models.yml, and nix.yml. The jobs that need publication authority explicitly elevate only their own scope: release publish and model mirror use `contents: write`. The contributing-terms workflow keeps top-level `permissions: {}` and grants its separate job-specific scopes. This is a least-privilege hardening improvement, not evidence of a previously exploitable token. GitHub Actions API currently reports **zero workflow runs** for the repository, so no execution or test outcome is available.

### MCP TCP positive-control update (2026-12-24)

The exact upstream v0.2.14 source confirms the listener is disabled by default, defaults to loopback `127.0.0.1:7420`, and the Automation UI displays an exposed-address warning with a one-click loopback reset for non-loopback hosts. This is a user-facing control only; TCP remains unencrypted. A non-loopback bind without a tunnel remains a configuration-dependent cleartext risk.
 in upstream tag | A configured empty PathBuf root could become an empty path prefix; relative non-existent roots were also not normalized to the absolute request path space. restrict_writes_to() now maps empty entries to current directory and resolves relative roots via the existing-ancestor resolver. Tests added, not run. |

### CI permissions re-audit (2026-12-24)

The prior CI-PERMISSIONS-001 wording was a false positive and is corrected. A complete pass over the seven workflow files in current fork/main found:

- ci.yml, mobile.yml, build-app.yml, models.yml, nix.yml, and release.yml default to top-level `permissions: contents: read`.
- The publishing jobs that need repository writes declare `contents: write` at job scope rather than granting it to the whole workflow.
- terms.yml sets top-level `permissions: {}`; its `confirmed` job declares only the rights it needs for the CLA/signature confirmation flow, while `signed-off` has `pull-requests: read` only.
- terms.yml uses `pull_request_target`, but its comments and workflow structure explicitly avoid checking out or executing pull-request code. The third-party contributor-assistant action is pinned to a full commit SHA.
- Mobile signing secrets are injected only in a dedicated signing step guarded by `inputs.sign && matrix.ship`; the workflow comments and conditions keep signing secrets out of ordinary PR builds.

CI-PERMISSIONS-001 should therefore be treated as **not substantiated / closed as a finding** on current fork/main, not as an open vulnerability. Residual review: audit the pinned contributor-assistant action's exact commit and confirm the permissions are still least-privilege for every API call.

**Execution state:** the GitHub Actions workflow definitions are active and include push/workflow_dispatch triggers. However, the repository Actions API returned `total_count: 0` workflow runs for branch `main` when queried in this pass. No build or test result can be inferred from that.

| CI-CLA-PAGINATION-001 | **Confirmed contributor-policy bypass in pinned workflow dependency** | Upstream v0.2.14 + current fork/main | `.github/workflows/terms.yml` invokes `contributor-assistant/github-action` pinned to `ca4a40a7d1004f18d9960b404b97e5f30a505a08`. Its executed `dist/index.js` queries PR commits with GraphQL `first: 100`, receives `pageInfo.hasNextPage` but never follows `endCursor`. Contributors appearing only after the first 100 commits are omitted from CLA checks. The separate signed-off job paginates all commits for DCO, but does not check CLA. This is a governance enforcement gap, not a Concat runtime vulnerability. |
