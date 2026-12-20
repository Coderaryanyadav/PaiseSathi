# Mobile Architecture Decision (Phase 16)

## Decision: **Flutter + Shared Pure-Rust Core (`ps-mobile-bridge` C-ABI / `flutter_rust_bridge`)**

| Criterion | Tauri 2 Mobile | **Flutter + Rust Core** | Separate Native (Kotlin + Swift) |
| --- | --- | --- | --- |
| Reuse of `ps-*` Rust engine | 100% | **100%** (zero rewritten math) | 100% (via JNI + XCFramework) |
| Senior accessibility (`TalkBack`/`VoiceOver`, text scaling) | WebView-bound | **Native canvas, smooth scaling** | Best, 2× UI cost |
| Tooling installed on this dev machine | Node/Rust present | **Flutter/Dart + Xcode + Android SDK all present** | Xcode + Android SDK present |
| Offline & security posture | Strong | **Strong (no WebView attack surface)** | Strong |
| Maintenance cost | Low | **Low (1 mobile UI codebase)** | High (2 UI codebases) |

**Conclusion:** Flutter UI + `ps-mobile-bridge` C-ABI FFI gives the strongest combination of native accessibility, single mobile codebase, and 100% reuse of the verified Rust financial engine.
