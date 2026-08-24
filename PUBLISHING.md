Manual release steps. CI builds and packages both bindings on every push but does not publish anywhere — run these by hand when you're ready to cut a release.

## npm (`mts-wasm`)

```
cd bindings/wasm
wasm-pack build --target nodejs
cd pkg
npm publish
```

Bump the version in `bindings/wasm/Cargo.toml` first; `wasm-pack` copies it into the generated `package.json`.

## Maven / JitPack (`com.mts:mts`)

Simplest path — JitPack builds directly from a GitHub release tag, no credentials needed on your end:

1. Push a git tag, e.g. `git tag v0.1.0 && git push origin v0.1.0`.
2. Create a GitHub release from that tag.
3. Consumers add `https://jitpack.io` as a Maven repository and depend on `com.github.<you>:mts:v0.1.0`.

For a real Maven Central publish instead, follow the [Android library publishing guide](https://developer.android.com/build/publish-library) using the `maven-publish` plugin already configured in `bindings/kotlin/android/mts/build.gradle.kts` — you'll need a Sonatype account and a signing key, and to add `signing`/`credentials` blocks to that module's `publishing {}` block.
