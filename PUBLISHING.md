## npm (`mts-wasm`)

Releases are automated via `.github/workflows/publish-wasm.yml`. To cut a release:

1. Bump `version` in `bindings/wasm/Cargo.toml`.
2. Commit, then tag it as `wasm-v<version>` and push the tag, e.g.:
   ```
   git tag wasm-v0.1.1
   git push origin wasm-v0.1.1
   ```
3. CI builds, smoke-tests, checks the tag matches the crate version, and publishes to npm using the `NPM_TOKEN` repository secret.

One-time setup for `NPM_TOKEN`: on npmjs.com, generate a **Granular Access Token** scoped to just the `mts-wasm` package with read/write permission and "require two-factor authentication" turned **off** (so CI can publish without an interactive OTP), then add it as a repository secret at Settings → Secrets and variables → Actions → New repository secret, named `NPM_TOKEN`.

To publish manually instead (e.g. the token isn't set up yet):

```
cd bindings/wasm
wasm-pack build --target nodejs
cd pkg
npm publish
```

## Maven / JitPack (`com.mts:mts`)

Simplest path — JitPack builds directly from a GitHub release tag, no credentials needed on your end:

1. Push a git tag, e.g. `git tag v0.1.0 && git push origin v0.1.0`.
2. Create a GitHub release from that tag.
3. Consumers add `https://jitpack.io` as a Maven repository and depend on `com.github.<you>:mts:v0.1.0`.

For a real Maven Central publish instead, follow the [Android library publishing guide](https://developer.android.com/build/publish-library) using the `maven-publish` plugin already configured in `bindings/kotlin/android/mts/build.gradle.kts` — you'll need a Sonatype account and a signing key, and to add `signing`/`credentials` blocks to that module's `publishing {}` block.
