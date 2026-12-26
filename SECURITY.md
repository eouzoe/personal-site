# Security Policy

## Supported versions

Only the latest `main` and the newest tagged release are supported. There is no support window for older tags; this is a single-maintainer personal site.

## Reporting a vulnerability

Use GitHub Private Vulnerability Reporting on this repository (Security tab → "Report a vulnerability"). Do not open a public issue for security reports.

Best effort, no SLA beyond this: acknowledgment within 7 days, fix or mitigation in the next commit on `main`, and a public note in the changelog of the fixing release.

## Scope

In scope, in priority order:

1. The signature chain: `SHA256SUMS` forgery, signature verification bypass, `allowed-signers` misuse.
2. The generator/checker: any input that makes `check` accept output it should reject (injected tags, handlers, comments, path escape, dead links), or crashes the checker.
3. The publishing pipeline: a build that produces output not matching its signed manifest.

Out of scope: the host OS, the browser, TLS infrastructure, and anything requiring physical access or a compromised signing key (key compromise response is key rotation via a new `allowed-signers` line; see `docs/threat-model.md`).

## Hardening references

Threat model and residual risks: `docs/threat-model.md`. Claim registry (id, evidence job, residual risk): `claims.toml`.

## Adversarial challenge

The checker in `main.rs` (`scan_html`, `check_inner`) is the highest-risk parser in this repository. If you can produce an input that passes `./site check` but violates the stated policy (injected tags/handlers/comments, path escape, dead links, oversized or unlisted files), report it privately as above. Verified reproductions are fixed, added to the mutation ledger tests in `main.rs`, and recorded by name in the fixing commit. The maintainer attacks the checker on the same terms and records each finding the same way.
