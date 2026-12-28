Kotlin/Android bindings for `mts`, generated with [UniFFI](https://mozilla.github.io/uniffi-rs/).

Building the AAR locally:

```
cargo install cargo-ndk --locked
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

cd bindings/kotlin
for abi in arm64-v8a armeabi-v7a x86_64; do
  cargo ndk -t $abi -o android/mts/src/main/jniLibs build --release
done

# Use a debug build here: release builds are stripped, which removes the
# metadata uniffi-bindgen needs. (On macOS the file ends in .dylib.)
cargo build
cargo run --features cli --bin uniffi-bindgen -- generate \
  --library ../../target/debug/libmts_uniffi.so \
  --language kotlin \
  --no-format \
  --out-dir android/mts/generated/uniffi/kotlin

cd android
gradle :mts:assembleRelease
```

No Gradle wrapper is committed; run `gradle wrapper` once inside `android/` if you'd rather use `./gradlew`.

The AAR is produced at `android/mts/build/outputs/aar/mts-release.aar`. See `../../PUBLISHING.md` for publishing it to a Maven repository.

Usage from a Gradle-based Android app once the AAR is published:

```kotlin
import com.mts.compress
import com.mts.decompress

val packed = compress(data)
```
