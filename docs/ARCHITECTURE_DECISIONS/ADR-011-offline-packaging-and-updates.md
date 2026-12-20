# ADR-011: Offline Packaging & Manual Signed Updates
- **Status:** Proposed
- **Context:** FR-52 needs double-click desktop installers; KSC-3 forbids **any** outbound network connection.
- **Decision:** Ship native signed Tauri 2 installers (`.dmg`, `.msi`/`.exe`, `.AppImage`/`.deb`) with **no built-in auto-updater** polling the network. Updates are downloaded manually by the user, verified by OS signing/SHA-256, and run safe versioned SQLCipher migrations after taking an automatic encrypted pre-migration backup.
