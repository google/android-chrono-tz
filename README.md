# android-chrono-localtime

[![crates.io page](https://img.shields.io/crates/v/android-chrono-localtime.svg)](https://crates.io/crates/android-chrono-localtime)
[![docs.rs page](https://docs.rs/android-chrono-localtime/badge.svg)](https://docs.rs/android-chrono-localtime)

This crates provides a chrono `TimeZone` implementation to correctly fetch the local timezone on
Android, using the `localtime_rz` and `mktime_z` functions from Bionic.

Unlike `localtime` and `mktime` these functions are fully thread-safe. They were added in Android
15 (API level 35) so won't work in earlier Android versions. If you're using this crate in an
Android app then ensure your `minSdk` is set to 35 or higher.

This is not an officially supported Google product. This project is not eligible for the
[Google Open Source Software Vulnerability Rewards Program](https://bughunters.google.com/open-source-security).

## License

Licensed under either of

- Apache License, Version 2.0
  ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license
  ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contributing

If you want to contribute to the project, see details of
[how we accept contributions](CONTRIBUTING.md).
