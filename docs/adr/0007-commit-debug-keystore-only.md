# Only the debug keystore is committed

The Android debug keystore is committed so every machine and CI produce the same debug SHA-1 for Google sign-in. Release keystores live only in CI secrets and an offline backup. A release keystore previously committed under `playstore-package/` was removed from tracking and must be treated as compromised for any future Play Store app.
