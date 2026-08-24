Kotlin/Android bindings for `mts`, generated with [UniFFI](https://mozilla.github.io/uniffi-rs/).

Building the AAR locally:

```
cargo install cargo-ndk uniffi-bindgen-cli
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

cd bindings/kotlin
for abi in arm64-v8a armeabi-v7a x86_64; do
  cargo ndk -t $abi -o android/mts/src/main/jniLibs build --release
done

uniffi-bindgen generate --library ../../target/release/libmts_uniffi.so \
  --language kotlin \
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
