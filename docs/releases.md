# Releases and signing

## Releases

The builder has versions of its own, independent of Soulshale's. A pushed tag `v<version>`
(the `version` of `Cargo.toml`) runs `.github/workflows/release.yml`: it builds the app for
Windows (x86_64), Linux (x86_64, glibc 2.28 or newer, through `cargo zigbuild`) and macOS
(aarch64, x86_64), one zip per platform (`soulshale-builder-<os>-<arch>.zip`, a zip everywhere,
so no installer looking for the server's `.tar.gz`/`.tar.xz` archives picks it up), signs
`soulshale-builder.exe` (see [Signing](#signing)) and publishes the zips with `SHA256SUMS`
(signed with Sigstore: `SHA256SUMS.sigstore.json`) and build provenance
(`gh attestation verify <file> --repo hthoene/soulshale-builder`). A manual run of the workflow
is a dry run: it builds and packs, nothing is published.

To release: raise `version` in `Cargo.toml` (and `Cargo.lock` with `cargo check`), land it on
`main`, then tag that commit: `git tag v<version> && git push origin v<version>`.

## Signing

`soulshale-builder.exe` is signed with the Certum code signing certificate kept in Certum's cloud
(SimplySign), the same way as Soulshale's `soulshale.exe`. SimplySign has no command-line login,
so the job `sign` (only on tags, on `windows-latest`) installs SimplySign Desktop (pinned by
version and SHA-256 in the workflow), fills its login dialog with the account e-mail and a TOTP
code (`scripts/simplysign-login.ps1`, TOTP in `scripts/totp.ps1`, tested against the RFC 6238
vectors by `scripts/totp.tests.ps1`, which the job runs first), waits for the certificate and
signs the executable in the Windows zip with `scripts/sign-windows.ps1` (signtool, SHA-256,
RFC 3161 timestamp from `http://time.certum.pl`, `signtool verify /pa`).

- The secrets live in the GitHub environment `release-signing`, which only `v*` tags may use:
  `CERTUM_SIMPLYSIGN_USER` (the e-mail of the SimplySign account) and `CERTUM_TOTP_URI` (the
  whole `otpauth://totp/...` line of the SimplySign app's QR code, or only its Base32 secret).
  Optional environment variable: `CERTUM_CERT_THUMBPRINT`, the certificate's SHA-1 thumbprint,
  if more than one certificate matches "Open Source Developer".
- Without the secrets the job only notes that, and the release is published unsigned; its notes
  say so. With them, any failure (login rejected, no certificate, signing or verification
  failed) fails the job and nothing is published: re-run the failed jobs. A rejected login is
  retried at most three times in all, because repeated wrong codes can lock the Certum account.

## Verify a download

Each release has `SHA256SUMS`, a keyless Sigstore signature of it and a build provenance
attestation:

```sh
sha256sum --check --ignore-missing SHA256SUMS
cosign verify-blob --bundle SHA256SUMS.sigstore.json \
  --certificate-identity https://github.com/hthoene/soulshale-builder/.github/workflows/release.yml@refs/tags/v<version> \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com SHA256SUMS
gh attestation verify soulshale-builder-<os>-<arch>.zip --repo hthoene/soulshale-builder
```

