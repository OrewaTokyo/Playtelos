# Playtelos Security

## Current protections
- Saved data is encrypted and tamper-checked with Android Keystore or Windows DPAPI.
- The app connects to Steam hosts only, without following redirects.
- Requests use HTTPS, and error messages never show the request address or your key.
- Saved keys are never filled back into the sign-in fields.
- Android blocks screenshots on sign-in screens.
- Release APKs are signed, and dependencies are audited on every build.

## Known limits
- A rooted phone or infected PC can read app data.

## Reporting a problem
Use "Report a vulnerability" on the GitHub Security tab, or open an issue without technical details and ask for a private contact. Never include an API key.
