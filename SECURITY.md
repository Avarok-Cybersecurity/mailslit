# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/mailslit/security/advisories/new>.

Include the version or commit, the call, and a small file that shows the problem. Do not send a mail
that somebody wrote: `docs/spec/tools/mkmsg.py` builds one from a description. Expect an
acknowledgement within a few days. Fixes are developed privately and disclosed with the patched
release, crediting the reporter unless you prefer otherwise.

## Threat model

mailslit reads files that strangers send. Nothing in them is trusted.

**In scope**, for any file:

- memory unsafety of any kind (none should be possible without `unsafe`; report anything that
  suggests otherwise, including a soundness bug in a dependency);
- a panic, a hang, or memory use out of proportion to the file. `Limits` in the Rust crate names the
  bounds; the Python package uses the default ones;
- an exception that is neither one of `mailslit.exceptions` nor described in `docs/COMPAT.md`.

**Out of scope, and worth knowing:**

- **Names of attachments come from the sender.** `../../etc/passwd` is handed out as it stands.
  mailslit never uses a name as a path, and neither should you.
- **HTML bodies come from the sender** and are not cleaned. They can hold scripts and links to
  pictures that tell the sender that somebody looked. Clean them before you show them.
- **Nothing is verified.** The sender, the headers and the signature of a signed mail are what the
  file says. The signature is not checked.
