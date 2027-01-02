<p align="center"><img src="assets/logo.png" alt="Playtelos logo" width="220"></p>

# Playtelos

A Steam companion for Android and Windows that puts your library in orbit: achievements, playtime and a personal museum. Built with Rust and Slint.

## Features

- **Library** with cover art, search and an orbit ring showing how many of your games you've launched
- **Achievements** with badge images, rarity tiers and filters
- **Sky view** that draws your unlocked achievements as a constellation
- **Next star**, an easy locked achievement to chase from your most-played games
- **Hall of Legends** museum with share cards
- **Flight log** of new playtime found between syncs
- **Settings** with search, screenshot blocking (Android) and update checks

## Getting started

1. Download the latest build from [Releases](https://github.com/OrewaTokyo/Playtelos/releases).
2. Get a [Steam Web API key](https://steamcommunity.com/dev/apikey).
3. Find your 17-digit Steam ID on your [account page](https://store.steampowered.com/account).
4. Enter both in Playtelos and tap **Save and sync**.

If games or achievements are missing, check your Steam profile's privacy settings.

**Never commit your API key or signing key to this repo.**

## Building

GitHub Actions builds both platforms. Add these repository secrets first:

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | Your signing keystore, base64 encoded |
| `ANDROID_KEYSTORE_PASSWORD` | The keystore password |

Then run **Build Playtelos** from the Actions tab. Run **Release** to publish a successful build.

For a local desktop build, install Rust and run `cargo run --release`.

## Project layout

| Folder | Contents |
| --- | --- |
| `src/app` | Screen logic |
| `src/steam` | Steam Web API client |
| `src/data`, `src/domain` | Storage and data types |
| `src/platform`, `src/update` | Android features and update check |
| `ui` | Slint pages and components |

## Roadmap

- Encrypted API key storage
- PC performance telemetry and a phone second screen
- Friends, wishlist and news
- 3D museum and in-game telemetry

## Privacy, terms and security

See [PRIVACY.md](PRIVACY.md), [TERMS.md](TERMS.md) and [SECURITY.md](SECURITY.md). The API key is currently stored without encryption.

## Disclaimer

Playtelos is not affiliated with or endorsed by Valve. Steam is a trademark of Valve Corporation.
