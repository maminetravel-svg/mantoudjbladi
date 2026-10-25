# 16 — iOS (coming soon) — what to prepare now, what to do later

## Prepare now (cheap, avoids rework)
- Keep all native integrations behind JS interfaces in `src/lib/native/` (push, google sign-in, otp autofill, installer, haptics) with a `platform` switch; iOS impls throw `NotSupported` for now.
- Use only Tauri plugins that list iOS support where possible (sql, geolocation, opener, deep-link, haptics, store — verify each).
- Safe-area insets via `env(safe-area-inset-*)` in layouts from day one.
- Bundle identifier reserved: `dz.mantoudjbladi.app`.

## Later (needs a Mac + Apple Developer account, $99/yr)
1. `pnpm tauri ios init`, set team ID, signing.
2. Push: APNs key in Firebase (if using FCM on iOS) or direct APNs; enable Push capability.
3. Sign in with Apple is **mandatory** if Google sign-in is offered on iOS (App Store guideline 4.8) → add `AppleIdTokenVerifier` server-side + `POST /v1/auth/apple`.
4. OTP autofill works natively with `textContentType=oneTimeCode` (`autocomplete="one-time-code"`).
5. No sideloaded updates on iOS → disable the updater (15.5); TestFlight for beta.
6. Universal Links: `/.well-known/apple-app-site-association` on the website.
7. App Store privacy labels mirror the privacy policy.
