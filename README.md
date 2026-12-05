# xplm-sys: Rust bindings for the X-Plane plugin SDK #

This library provides Rust bindings to the X-Plane plugin SDK.

## SDK versions ##

This crate supports X-Plane SDK version 4.4.0-r2. The full API surface
requires X-Plane 12.4.4 or later; use the feature flags below to target
older X-Plane releases.

Some features in earlier versions of the SDK have been removed. This library currently does not provide a way to access them.

## Feature flags ##

The SDK surfaces introduced in recent SDK releases are gated behind Cargo
features that correspond to the X-Plane SDK version macros. Each feature
implies all features before it, so enabling a feature exposes that release's
API and everything older:

- `xplm420` — X-Plane SDK 4.2.0 APIs (requires X-Plane 12.3.0 or later)
- `xplm430` — X-Plane SDK 4.3.0 APIs (requires X-Plane 12.4.0 or later)
- `xplm440` — X-Plane SDK 4.4.0 APIs (requires X-Plane 12.4.4 or later)

The default feature set is `xplm440`, which targets the latest X-Plane
release. To build a plugin for an older X-Plane release, disable default
features and enable the highest feature your target supports, e.g. for
X-Plane 12.3.0:

```toml
[dependencies]
xplm-sys = { version = "0.6", default-features = false, features = ["xplm420"] }
```

Note: a few functions (`XPLMReturnString`, `XPLMGetTexture`) are not
version-gated in the SDK headers and are therefore exposed under every
feature combination. Do not call `XPLMReturnString` in plugins targeting
X-Plane releases older than 4.4.0.

## Documentation ##

The types and functions are documented on [the X-Plane plugin API website](http://developer.x-plane.com/sdk/).

## Compiling and linking ##

This library currently can be compiled on Mac OS, Linux, and Windows.

On Mac OS and Windows, plugins must be dynamically linked with libraries that
provide stub implementations of the SDK functions. This crate includes those
libraries and tells Cargo to link them. Only 64-bit Windows targets are
supported: X-Plane 12 is 64-bit only, and SDK 4.4.0 no longer ships 32-bit
import libraries.

On Linux, the SDK ships no import libraries; SDK symbols are left undefined
and are discovered at runtime.

## License

Licensed under either of

 * Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

Files in the SDK folder are provided under a separate license, provided in
[SDK/license.txt](SDK/license.txt).

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you shall be dual licensed as above, without any
additional terms or conditions.
