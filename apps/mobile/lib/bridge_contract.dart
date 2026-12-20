/// Contract matching `crates/ps-mobile-bridge/src/lib.rs` (Phase 2 limits & offline guarantees).
/// Financial math is NEVER duplicated in Dart — it delegates to the shared Rust core via FFI.
class MobileLimits {
  static const int maxProfiles = 6;
  static const int maxDocsPerProfile = 300;
  static const int maxStorageMbPerProfile = 150;
  static const int maxFilesPerBatch = 20;
  static const int maxBatchMb = 50;
  static const int maxFileMb = 25;
  static const int maxPagesPerFile = 300;
  static const int maxTxnsPerProfile = 100000;
}

class OfflinePrivacyPolicy {
  static const bool allowsCloudSync = false;
  static const bool allowsTelemetry = false;
  static const bool allowsExternalAi = false;
  static const String badgeTextEn = 'Your data stays on this device';
  static const String badgeTextHi = 'आपका डेटा इसी डिवाइस पर रहता है';
}
