# SwiftDrop Android

## Prerequisites

- Android Studio Hedgehog (2023.1.1) or later
- Android SDK 34
- NDK r26+
- Rust toolchain with `aarch64-linux-android` and `x86_64-linux-android` targets

## Building the Rust Core

```bash
# From repo root
rustup target add aarch64-linux-android x86_64-linux-android

# Build for Android (requires Android NDK)
export ANDROID_NDK_HOME=$HOME/Library/Android/sdk/ndk/26.1.10909125
export PATH=$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/darwin-x86_64/bin:$PATH

cargo build --manifest-path core/Cargo.toml --target aarch64-linux-android --release
cargo build --manifest-path core/Cargo.toml --target x86_64-linux-android --release

# Copy .so to jniLibs
mkdir -p android/app/src/main/jniLibs/arm64-v8a
mkdir -p android/app/src/main/jniLibs/x86_64
cp target/aarch64-linux-android/release/libswiftdrop_core.so android/app/src/main/jniLibs/arm64-v8a/
cp target/x86_64-linux-android/release/libswiftdrop_core.so android/app/src/main/jniLibs/x86_64/
```

## Building the App

```bash
cd android
./gradlew assembleDebug
```

## Project Structure

```
android/
├── app/
│   ├── src/main/
│   │   ├── java/com/swiftdrop/app/
│   │   │   ├── MainActivity.kt          # Entry point
│   │   │   ├── core/
│   │   │   │   └── SwiftDropCore.kt     # JNI bridge
│   │   │   ├── discovery/
│   │   │   │   └── NsdDiscoveryManager.kt  # mDNS
│   │   │   ├── service/
│   │   │   │   └── TransferService.kt   # Foreground service
│   │   │   ├── ui/
│   │   │   │   └── SwiftDropApp.kt      # Compose UI
│   │   │   ├── ui/theme/
│   │   │   │   └── SwiftDropTheme.kt    # Material 3 theme
│   │   │   └── viewmodel/
│   │   │       └── MainViewModel.kt     # State management
│   │   ├── res/
│   │   │   └── values/
│   │   │       ├── strings.xml
│   │   │       └── themes.xml
│   │   └── AndroidManifest.xml
│   ├── build.gradle.kts
│   └── proguard-rules.pro
├── build.gradle.kts
├── settings.gradle.kts
└── README.md
```
