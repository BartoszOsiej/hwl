# Security policy

HWL OS ships an operating system, a signed package repository and the
installer that builds systems from it. Reports about any of those are welcome.

## Supported versions

| Version | Security fixes |
|---|---|
| 0.1.x | yes |
| anything older | no |

## Reporting a vulnerability

Write to **dev@hartwell-labs.pl**. Do not open a public issue for a
vulnerability.

Please include:

- the affected component (ISO, installer, package, repository, site),
- the version or commit,
- steps to reproduce, and the impact you expect,
- whether the report may be published, and under what name.

## What you can expect

| Stage | Commitment |
|---|---|
| Acknowledgement | within 48 hours |
| Triage and initial assessment | within 5 working days |
| Fix or mitigation | depends on severity; we tell you the plan and the date |
| Credit | in the release notes, unless you ask otherwise |

## Scope

In scope: the ISO image and its boot path, `hwl-installer`, packages built from
`hwl-pkgs/`, the signed repository and its key handling, and this site.

Out of scope: vulnerabilities in upstream Arch packages (report them to Arch),
OnlyOffice (report to OnlyOffice), and anything requiring physical access to an
already compromised machine.

## Known advisories

| Package | Severity | Path | Status |
|---|---|---|---|
| `lru` 0.12.5 | low | transitive through `ratatui` in `hwl-installer` | fixed only in `lru` 0.16.3, which needs a `ratatui` major upgrade; tracked, no network input reaches the affected API |

Dependabot alerts and automated security fixes are enabled on the repository.

## Repository signing

Package databases are signed with key
`913F 6098 D9F6 C0FA 1869 0440 2379 EFF1 3B2A 5F41`. A signature that does not
verify, or a database that reaches you over an unverified channel, is a
security bug: report it the same way.
