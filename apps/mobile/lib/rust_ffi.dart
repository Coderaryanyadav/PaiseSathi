/// Platform-neutral FFI contract matching `crates/ps-mobile-bridge/src/ffi.rs`.
/// Zero financial calculations live in Dart.
abstract class PaisaSaathiRustBridge {
  int getSchemaVersion();
  int getMaxProfiles();
  int getMaxStorageMb();
  int getMaxBatchFiles();

  /// Verify PIN against Argon2id envelope keystore on native side.
  Future<bool> unlockWithPin(String pin);

  /// Drop active SQLCipher handle and zeroize DEK.
  Future<void> lockSession();
}
