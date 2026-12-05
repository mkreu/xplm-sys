# xplm-sys changelog

## 0.6.0 - 2026-12-05

* Updated X-Plane SDK to version 4.4.0-r2. The newest APIs require X-Plane
  12.4.4 or later.
* New feature flags `xplm420`, `xplm430`, and `xplm440` gate the SDK
  surfaces introduced in those releases; each feature implies the older
  ones. The default feature set is `xplm440` (latest X-Plane). Use
  `default-features = false` plus the appropriate feature to build for
  older X-Plane releases.
* New APIs include: the panel graphics toolkit (`XPLMPanelGraphics.h`,
  83 functions), CEF browser content for windows and avionics, avionics
  bound to 3-D objects, flight initialization (`XPLMInitFlight`,
  `XPLMUpdateFlight`), weather scripting, double-precision instance
  positioning and coordinate spaces, `XPLMReloadThisPlugin`, modifier key
  access, snow levels in weather, and Pro license status reporting.
* Also fixes a pre-existing gap: `XPLM302` is now defined, so
  `xplm_Phase_Modern3D` is exposed.
* Breaking changes (only for crates enabling the feature that introduces
  them): FMOD constant renames (`FMOD_RESULT_FMOD_OK` -> `FMOD_OK`,
  `FMOD_SOUND_FORMAT_FMOD_SOUND_FORMAT_PCM16` -> `FMOD_SOUND_FORMAT_PCM16`)
  and their underlying integer types, `XPLMPlayPCMOnBus` buffer size is now
  signed, `XPLMAcquirePlanes` aircraft list is now const-correct,
  `XPLMCreateAvionics_t` device strings are now `*const`, and new fields
  were appended to `XPLMCreateWindow_t`, `XPLMCustomizeAvionics_t`,
  `XPLMCreateAvionics_t`, and `XPLMWeatherInfo_t`.
* Dropped support for 32-bit Windows targets: X-Plane 12 is 64-bit only
  and SDK 4.4.0 no longer ships 32-bit import libraries.

## 0.5.1 - 2024-11-13

* Updated X-Plane SDK to version 4.1.1

## 0.5.0 - 2024-03-11

* Updated X-Plane SDK to Version 4.0.1
* Re-added build-time dependency on bindgen.

## 0.4.0 - 2020-05-31

* Removed build-time dependency on bindgen. All definitions are now pre-generated.
* Updated to X-Plane SDK 3.0.3
