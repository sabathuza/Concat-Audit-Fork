# Concat Security Audit — Findings Register

Last updated: 2026-12-24 (WIB)  
Repository: sabathuza/Concat-Audit-Fork  
Audit status: Ongoing. This is not a security certification.

## Scope discipline

- Findings sourced from the fork's current default branch are labelled **current fork/main**.
- Findings for the upstream release APK v0.2.14 must be verified against the exact v0.2.14 tag tree before attribution. The tag tree is known not to contain the current-main account.rs or packs.rs; do not transfer findings from those files to that APK.
- “Confirmed” means confirmed by source inspection, not necessarily reproduced at runtime.
- No application patch, build, Android device test, GPU runtime test, or exploit reproduction was completed in the 2026-12-24 follow-up passes.

## Findings

| ID | Status | Scope | Impact / evidence |
|---|---|---|---|
| MCP-WRITE-ROOTS-001 | **Confirmed source-level bypass** | Current fork/main | Api::restrict_writes_to() guards only selected destinations. ProjectOpen can open an existing project outside configured roots; ProjectSave and ProjectClose(save=true) do not call writable(). Opening can also create a project lock outside roots. An authenticated MCP/API caller may therefore modify and save an external project, bypassing the configured write-root boundary. |
| MCP-TCP-CLEAR-001 | **Confirmed configuration-dependent risk** | Current fork/main | The window backend connects to the JSON-RPC server over plain TCP using CONCAT_API_ADDRESS + CONCAT_API_TOKEN; no TLS is present. A token authenticates but does not encrypt. Remote use over an untrusted network exposes token and traffic. |
| MCP-READ-ROOTS-001 | **Confirmed scope limitation** | Current fork/main | ProjectOpen and MediaProbe are not confined to configured write roots. API roots are not a read sandbox. |
| SHADER-LOOP-001 | **Confirmed static validation weakness** | Current fork/main | budget() runs bounded() for every function and entry point, but bounded() accepts break_if.is_some() or any syntactic Break found recursively in the body. This does not prove a reachable loop exit; conditional-only, break if false, and switch-local breaks can satisfy the check. GPU hang/DoS impact is plausible but not runtime-reproduced. |
| ANDROID-IMPORT-PARTIAL-001 | **Confirmed source-level cleanup gap** | Current fork/main | EditorViewModel.copyIn() creates a file under app-private filesDir/media, then copies to EOF. If the stream copy fails after file creation, no cleanup is performed in the helper, so a partial orphan can remain. Runtime failure injection not performed. |
| HUB-HTTP-001 | **Confirmed configuration-dependent risk** | Current fork/main | Hub::new() accepts CONCAT_HUB with http:// or https://; authenticated requests attach a Bearer token. Pack sync allows HTTP pack URLs when the configured Hub base is HTTP. Default Hub constant is HTTPS. This is the same cleartext transport family as MCP-TCP-CLEAR-001, tracked separately by component. |
| ANDROID-IMPORT-SIZE-001 | **Open resource-boundary concern** | Current fork/main | copyTo(..., 1 shl 20) sets a 1 MiB buffer, not a maximum size. No explicit byte ceiling or aggregate import budget was found in inspected copyIn paths. Large files may exhaust storage depending on free space and intended support. |
| MCP-ROOTS-TOCTOU-001 | **Hypothesis; unconfirmed** | Current fork/main | writable() resolves the deepest existing ancestor and checks containment before later filesystem operations. A concurrent local actor might swap path components between check and use. No race reproduction. |
| CI-PERMISSIONS-001 | **Hardening opportunity** | Current fork/main | Inspected CI/mobile workflows do not declare a top-level least-privilege permissions block. Effective token permissions depend on repository/organization settings. This is not proof of exploitable token access. |

## Positive controls reverified

- Android FileProvider is non-exported with URI grants and exposes only cache exports and app log directories in its path configuration.
- Reviewed Android manifest does not declare SMS, contacts, location, or camera permissions.
- Effect-pack trust chain uses an Ed25519 root key to authorize working keys, then working keys sign the index. Serial rollback checks, expiry, SHA-256 checks, restricted IDs/file names, and payload size limits were observed.
- CI and mobile workflow actions are pinned to commit SHAs; Dependabot covers Cargo and GitHub Actions weekly. Mobile release signing secrets are injected only in the gated signing step.
- MCP TCP JSON transport has authentication, bounded request lines, authentication deadlines, connection limits, write timeouts, and bounded outboxes.
- Discovery file writes are atomic and set mode 0600 on Unix.

## Immediate remediation priorities

1. Fix MCP root enforcement at project-open and every disk-mutation boundary. Decide whether separate read roots and write roots are needed.
2. Keep MCP TCP on loopback or require an authenticated encrypted tunnel for remote use; document this next to remote connection instructions.
3. Replace shader syntactic-break detection with correct Naga control-flow analysis or conservative rejection; test conditional exits and switch-break semantics.
4. Make Android import copy cleanup exception-safe and cancellation-aware; design reference-aware media cleanup before deleting stored media.
5. Make CONCAT_HUB HTTPS-only by default and require an explicit opt-in for local HTTP test servers; test that Bearer tokens cannot be sent over an untrusted HTTP endpoint.
6. Add explicit minimal GitHub Actions token permissions after reviewing every workflow operation.
7. Continue exact v0.2.14 tag-specific tracing separately from current fork/main.

## Evidence documents

- docs/security-audit/CHECKPOINT.md — chronological checkpoints and next-work queue.
- docs/security-audit/01-FOLLOWUP-SOURCE-REVIEW.md — detailed source review, evidence SHAs, and limitations.

### Remediation tracking — MCP-WRITE-ROOTS-001 (2026-12-24 WIB)

A draft remediation PR is open: https://github.com/sabathuza/Concat-Audit-Fork/pull/1 (branch `audit/mcp-write-root-guard`). It adds write-root checks in `Api::open()` and immediately before `Api::save()`; close-with-save inherits the save check. Four regression tests cover outside-root open/no-lock, an in-root symlink to an outside project, save/close-save after roots are narrowed, and a successful in-root project lifecycle.

**Status remains confirmed source-level finding / remediation pending.** The PR is unmerged. Tests have not been executed locally, and the GitHub Actions run lookup returned no run at the time checked. Do not mark fixed until CI/test evidence and review are available.

