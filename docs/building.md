# Building Tokogram

Use JDK 21, Python 3.11, and the Android SDK with the NDK and CMake specified by the project. Native builds need NASM and Rust. Install the toolchain pinned in `TMessagesProj/jni/tokogram-backend/rust-toolchain.toml` and the Rust targets for the Android ABIs you build.

```sh
(cd TMessagesProj/jni/tokogram-backend && rustup target add aarch64-linux-android x86_64-linux-android)
```

```sh
git clone --recurse-submodules --shallow-submodules https://github.com/HmnDev-Tech/tokogram.git
cd tokogram
./gradlew :TMessagesProj:assembleDebug
```

Set `CHAQUOPY_BUILD_PYTHON` to the Python 3.11 executable if needed. Set `TELEGRAM_APP_ID` and `TELEGRAM_APP_HASH` in `local.properties` for build-specific credentials from [my.telegram.org](https://my.telegram.org). The Android application ID is `io.tokogram`. For Firebase features, provide a `TMessagesProj/google-services.json` for that application ID. Set `MAPS_API_KEY` to use Google Maps with a package- and signer-restricted key.

To enable settings sync through your own Telegram bot, set `TOKOGRAM_CLOUD_BOT` (username without `@`) and `TOKOGRAM_CLOUD_BOT_ID` in `local.properties`. Configure a bot you control before enabling the service for users.

`NATIVE_TARGET=universal` builds a single 64-bit APK for ARM64 and x86-64. `arm64-v8a` or `x86_64` selects one ABI.

## Backend tests

```sh
(cd TMessagesProj/jni/tokogram-backend && cargo test --locked --release)
```

These tests cover the existing OCR model with synthetic character tiles, bitmap stride and bounds, MRZ check digits, and edge and line detection. APK Builder runs the host tests and cross-builds the Rust library for ARM64 and x86-64 before building an APK. Its timing check compares the Rust line-voting algorithm with a full-angle reference on synthetic edge maps. Measure on your target device to evaluate camera latency.

## APK Builder

Pull requests build a debug APK signed with the Android debug key. A push or a manual run on `main` builds a release APK and passes the unsigned output to a separate signing job. That job validates the signed APK and its certificate before uploading `Tokogram-APK`.

For build-specific integration settings on `main`, add the optional repository secrets `TOKOGRAM_LOCAL_PROPERTIES` and `TOKOGRAM_GOOGLE_SERVICES`. Each secret contains the base64-encoded contents of the corresponding file. The build job receives those settings. Only the separate signing job receives the signing key.

The `apk-signing` GitHub environment on `main` provides:

- `TOKOGRAM_KEYSTORE` with the base64-encoded PKCS#12 keystore for the alias `tokogram`.
- `TOKOGRAM_KEYSTORE_PASSWORD` with the keystore and key password.
- `TOKOGRAM_CERT_SHA256` as a GitHub Actions environment variable with the hexadecimal SHA-256 certificate fingerprint.

Keep an encrypted offline backup of the keystore and its password. Losing the signing key prevents normal updates to APKs signed with it. Check any APK before installing:

```sh
apksigner verify --print-certs Tokogram.apk
```

Tokogram's signing certificate SHA-256 is `d950ec114c67ba14f356b8b8ada9a7a74703376a0107eb9fe091fab51c091021`.

The previous fork uses another Android application ID. Android installs Tokogram separately, so sign in again and import any local data you need. Tokogram accepts legacy plugin backups. Restored plugins start disabled and an import skips installed plugins.
