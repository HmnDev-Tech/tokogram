# Contributing to Tokogram

Use the [issue forms](https://github.com/HmnDev-Tech/tokogram/issues/new/choose) for bugs and feature requests. Follow the [security policy](SECURITY.md) for vulnerability reports and the [code of conduct](CODE_OF_CONDUCT.md) when participating.

1. Create a branch from `main` in your fork and keep the change focused.
2. Follow the existing patterns in the Java, Kotlin, and Python code. Add default strings in English and update the Russian resources when practical.
3. Verify the affected behavior and record the device, Android version, commands, and results in your pull request. For UI changes, include light and dark screenshots. For plugin changes, check behavior with the relevant permission granted and denied.
4. Open a pull request against `main`. APK Builder provides a debug artifact for code changes. Keep tokens, signing material, account details, and unredacted logs out of commits and reports.

See the [build guide](docs/building.md) for prerequisites and APK signing.
