# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability affecting this project, please
report it privately rather than opening a public issue:

- Use GitHub's [private vulnerability reporting](https://github.com/rcampbellbassac/cardputer-pda/security/advisories/new)
  for this repository.
- If that isn't available to you, please contact the maintainer through
  GitHub directly rather than filing a public issue.

Please include as much detail as you can (steps to reproduce, potential
impact, affected crate or firmware component) so we can investigate
quickly. We'll acknowledge reports as soon as possible and keep you
updated as we work on a fix.

## Scope

This is a Rust firmware/notebook project for the M5Stack Cardputer
(`crates/`, `firmware/`). Relevant reports are most likely to concern
memory-safety issues, third-party crate dependencies (`Cargo.lock`), or
firmware behavior that could be triggered by untrusted input (e.g. a
malicious file loaded on-device). This isn't a networked service, so
remote-exploitation scenarios are less likely than local/physical ones —
still worth reporting either way.

## Supported Version

Security fixes are applied to the current version on the default branch.
Older builds are not maintained.
