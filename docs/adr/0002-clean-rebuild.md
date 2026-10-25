# Clean rebuild instead of incremental migration

The app has no users or production data, so we rebuild from scratch on the new stack rather than migrating the React/Capacitor/Express/MongoDB code in place. The old code lives in `legacy/` as read-only reference and is deleted once v1 ships.
