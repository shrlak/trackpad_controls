# Making a release

1. Change `version` in `Cargo.toml`. That's the only place that counts.
2. Merge to `main`.

The Release workflow sees a version that isn't out yet, builds a DMG for Apple
silicon and Intel, checks it, and publishes it on GitHub.

## Signing and notarizing

Without an Apple Developer account, the app is ad-hoc signed. It works, but

- people have to click **Open Anyway** the first time, and
- macOS treats each version as a new app, so the permission has to be given again
  after an update.

Both go away with a paid
[Apple Developer Program](https://developer.apple.com/programs/) membership.
Create a *Developer ID Application* certificate, export it as a `.p12`, and add
these secrets under Settings › Secrets and variables › Actions. The next release
picks them up.

| Secret | Value |
| --- | --- |
| `APPLE_CERTIFICATE` | The `.p12` file, base64-encoded |
| `APPLE_CERTIFICATE_PASSWORD` | The password you exported it with |
| `APPLE_SIGNING_IDENTITY` | `Developer ID Application: Your Name (TEAMID)` |
| `APPLE_ID` | Your Apple Account email |
| `APPLE_PASSWORD` | An app-specific password for it |
| `APPLE_TEAM_ID` | Your team ID |
