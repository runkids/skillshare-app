# Changelog

## [0.11.0](https://github.com/runkids/skillshare-app/compare/v0.10.4...v0.11.0) (2027-01-02)


### Features

* add a setting to hide the Dock icon on macOS ([#166](https://github.com/runkids/skillshare-app/issues/166)) ([dc28751](https://github.com/runkids/skillshare-app/commit/dc287519f816f4e9405fae6a972d23ce5d5bf76b))
* **icon:** add dark and tinted variants of the macOS app icon ([#167](https://github.com/runkids/skillshare-app/issues/167)) ([e477267](https://github.com/runkids/skillshare-app/commit/e47726769324003c4424c544565b2e6530e88cf2))

## [0.10.4](https://github.com/runkids/skillshare-app/compare/v0.10.3...v0.10.4) (2027-01-01)


### Bug Fixes

* check and update the CLI without GitHub's API limit ([#161](https://github.com/runkids/skillshare-app/issues/161)) ([1a11708](https://github.com/runkids/skillshare-app/commit/1a11708d6c978f1a41aaa18ef927381eaadf3dc9))

## [0.10.3](https://github.com/runkids/skillshare-app/compare/v0.10.2...v0.10.3) (2026-12-03)


### Bug Fixes

* offer push --pull in the tray when local changes block a pull ([#158](https://github.com/runkids/skillshare-app/issues/158)) ([599c426](https://github.com/runkids/skillshare-app/commit/599c4262362c487b90381f2c17d2faa216846f19))

## [0.10.2](https://github.com/runkids/skillshare-app/compare/v0.10.1...v0.10.2) (2026-11-30)


### Bug Fixes

* recover a stalled server's dashboard and stop the server when the app dies ([#156](https://github.com/runkids/skillshare-app/issues/156)) ([af1963c](https://github.com/runkids/skillshare-app/commit/af1963c6fcba76367d58417c2af0a36ff5b23853))

## [0.10.1](https://github.com/runkids/skillshare-app/compare/v0.10.0...v0.10.1) (2026-11-26)


### Bug Fixes

* offer Custom in Appearance before a theme is made ([#153](https://github.com/runkids/skillshare-app/issues/153)) ([e72530a](https://github.com/runkids/skillshare-app/commit/e72530a564f48c18b61075f7dac90938f9934bc0))

## [0.10.0](https://github.com/runkids/skillshare-app/compare/v0.9.7...v0.10.0) (2026-11-26)


### Features

* follow the dashboard's custom theme and retuned styles ([#151](https://github.com/runkids/skillshare-app/issues/151)) ([7c9a57c](https://github.com/runkids/skillshare-app/commit/7c9a57cfd54f52b5d48065ff22edf414cbf494fa))

## [0.9.7](https://github.com/runkids/skillshare-app/compare/v0.9.6...v0.9.7) (2026-11-23)


### Bug Fixes

* keep the CLI UI language across launches ([#149](https://github.com/runkids/skillshare-app/issues/149)) ([43b98e7](https://github.com/runkids/skillshare-app/commit/43b98e74d84cdba66c3ba53edbafb1b9e3b373bc))

## [0.9.6](https://github.com/runkids/skillshare-app/compare/v0.9.5...v0.9.6) (2026-11-16)


### Bug Fixes

* **scripts:** do not merge when a check was cancelled ([#146](https://github.com/runkids/skillshare-app/issues/146)) ([b7c8abe](https://github.com/runkids/skillshare-app/commit/b7c8abeb6032fd9da20c02264c185d1ac5653909))
* **updates:** match the web UI's calmer update progress ([#148](https://github.com/runkids/skillshare-app/issues/148)) ([67403d6](https://github.com/runkids/skillshare-app/commit/67403d64904eeebd363ea766987ffad7ed778fdb))

## [0.9.5](https://github.com/runkids/skillshare-app/compare/v0.9.4...v0.9.5) (2026-11-16)


### Bug Fixes

* **server:** probe the local server without a proxy ([#142](https://github.com/runkids/skillshare-app/issues/142)) ([416d376](https://github.com/runkids/skillshare-app/commit/416d376c88bc0c55142ea7cff7ab16b16f36ebf2)), closes [#141](https://github.com/runkids/skillshare-app/issues/141)

## [0.9.4](https://github.com/runkids/skillshare-app/compare/v0.9.3...v0.9.4) (2026-11-15)


### Bug Fixes

* **cli:** verify the downloaded CLI against the release checksums ([#138](https://github.com/runkids/skillshare-app/issues/138)) ([9cc1794](https://github.com/runkids/skillshare-app/commit/9cc179460e0d43fa715ccbacfae8f81df7ba6adf))
* **deps:** update zip, openssl, rustls-webpki and react-router past their advisories ([#137](https://github.com/runkids/skillshare-app/issues/137)) ([e3d1327](https://github.com/runkids/skillshare-app/commit/e3d13279b4bc7d2859bf07ab59c573449e028e08))
* **security:** give the webview a Content Security Policy ([#139](https://github.com/runkids/skillshare-app/issues/139)) ([2513346](https://github.com/runkids/skillshare-app/commit/25133464d9f1b78131dc4bbb39caf37531ac519b))

## [0.9.3](https://github.com/runkids/skillshare-app/compare/v0.9.2...v0.9.3) (2026-11-14)


### Bug Fixes

* **ui:** show the CLI version with one v on the starting card ([#134](https://github.com/runkids/skillshare-app/issues/134)) ([7a840e3](https://github.com/runkids/skillshare-app/commit/7a840e34ff0bb4d21eb605ee4db4bff5e5c09abc))

## [0.9.2](https://github.com/runkids/skillshare-app/compare/v0.9.1...v0.9.2) (2026-11-14)


### Bug Fixes

* **theme:** ask the CLI UI for both theme axes and honor its page-start signal ([#132](https://github.com/runkids/skillshare-app/issues/132)) ([76396b7](https://github.com/runkids/skillshare-app/commit/76396b7e1d9f7c99252ef5d27d39826985dae562))

## [0.9.1](https://github.com/runkids/skillshare-app/compare/v0.9.0...v0.9.1) (2026-11-14)


### Bug Fixes

* **theme:** keep the saved appearance when the CLI UI starts with another one ([#130](https://github.com/runkids/skillshare-app/issues/130)) ([5df14b0](https://github.com/runkids/skillshare-app/commit/5df14b0ae4a84aed64b89c6a7b812a07bcb7fca8)), closes [#128](https://github.com/runkids/skillshare-app/issues/128)

## [0.9.0](https://github.com/runkids/skillshare-app/compare/v0.8.2...v0.9.0) (2026-11-11)


### Features

* **updates:** honor the shared automatic check preference ([#126](https://github.com/runkids/skillshare-app/issues/126)) ([e6232e1](https://github.com/runkids/skillshare-app/commit/e6232e168d43765062aefdf7f6d6af71faa70e04))

## [0.8.2](https://github.com/runkids/skillshare-app/compare/v0.8.1...v0.8.2) (2026-11-09)


### Bug Fixes

* **homebrew:** remove unsupported Catalina dependency ([#122](https://github.com/runkids/skillshare-app/issues/122)) ([3906486](https://github.com/runkids/skillshare-app/commit/3906486a358e35c75a7fa0c4a981b0ff8afab3b8))
* **macos:** relaunch into the pinned Dock icon after an update ([#124](https://github.com/runkids/skillshare-app/issues/124)) ([fb45c69](https://github.com/runkids/skillshare-app/commit/fb45c69b6304c9809544d80f2db3ff9048b5f65d))
* **updates:** say when the skills check could not reach every source ([#120](https://github.com/runkids/skillshare-app/issues/120)) ([ab7dfee](https://github.com/runkids/skillshare-app/commit/ab7dfeed801e47a9e4e6b7979e9fc4365c9e9eff))

## [0.8.1](https://github.com/runkids/skillshare-app/compare/v0.8.0...v0.8.1) (2026-11-09)


### Bug Fixes

* **updates:** clear the progress card when leaving the Updates tab ([#119](https://github.com/runkids/skillshare-app/issues/119)) ([cdfebe8](https://github.com/runkids/skillshare-app/commit/cdfebe87c237ea3358454b86455b993533c5ed09))
* **updates:** keep Update both from flashing between the CLI and the app ([#117](https://github.com/runkids/skillshare-app/issues/117)) ([df8ab83](https://github.com/runkids/skillshare-app/commit/df8ab833cb5d8bcbb3503bf6917b8210c9382d78))

## [0.8.0](https://github.com/runkids/skillshare-app/compare/v0.7.10...v0.8.0) (2026-11-09)


### Features

* **updates:** redesign the Updates tab around one progress card ([#112](https://github.com/runkids/skillshare-app/issues/112)) ([dce7a0c](https://github.com/runkids/skillshare-app/commit/dce7a0c1a52d21f698ac43d1804f7762ea1939d8))


### Bug Fixes

* **macos:** bring the app to the front after the update restart ([#115](https://github.com/runkids/skillshare-app/issues/115)) ([45248bb](https://github.com/runkids/skillshare-app/commit/45248bb5298d0b88e597e7704b8e3345a8b0b546))
* **updates:** keep the Restart to finish card whole when checking ([#114](https://github.com/runkids/skillshare-app/issues/114)) ([f21955b](https://github.com/runkids/skillshare-app/commit/f21955bf7aef0e4fdd55192fbdc7217a112fee74))

## [0.7.10](https://github.com/runkids/skillshare-app/compare/v0.7.9...v0.7.10) (2026-11-06)


### Bug Fixes

* **updates:** check versions on entry and split resource checks from Check now ([#110](https://github.com/runkids/skillshare-app/issues/110)) ([6592681](https://github.com/runkids/skillshare-app/commit/659268136305e634201ecc1fa1e90cb29ed06dab))

## [0.7.9](https://github.com/runkids/skillshare-app/compare/v0.7.8...v0.7.9) (2026-11-04)


### Bug Fixes

* **windows:** fail git credential prompts instead of hanging on the hidden console ([#109](https://github.com/runkids/skillshare-app/issues/109)) ([0993bd4](https://github.com/runkids/skillshare-app/commit/0993bd4020d55a204e7ab925e3a99cf20d1c18c0))
* **windows:** stop child processes from opening console windows ([#107](https://github.com/runkids/skillshare-app/issues/107)) ([e6a3c1d](https://github.com/runkids/skillshare-app/commit/e6a3c1dfd0ece107cf28f73c98dcaa63f9e83e77)), closes [#106](https://github.com/runkids/skillshare-app/issues/106)

## [0.7.8](https://github.com/runkids/skillshare-app/compare/v0.7.7...v0.7.8) (2026-11-02)


### Bug Fixes

* **meta:** stop the update check from undoing CLI metadata saved meanwhile ([#104](https://github.com/runkids/skillshare-app/issues/104)) ([0f06b4c](https://github.com/runkids/skillshare-app/commit/0f06b4c4d0c853e0dc9ebf034bcca4d4d56d46ee))
* resolve global config independently of skills source ([#103](https://github.com/runkids/skillshare-app/issues/103)) ([ea69277](https://github.com/runkids/skillshare-app/commit/ea69277a2b2b81e7118fb845c41705e35190ee40))

## [0.7.7](https://github.com/runkids/skillshare-app/compare/v0.7.6...v0.7.7) (2026-10-31)


### Features

* **settings:** title-only headers and flowing progress bars for updates ([#97](https://github.com/runkids/skillshare-app/issues/97)) ([1f57569](https://github.com/runkids/skillshare-app/commit/1f575697a73d451f0fd576ffac0f94df48dc4805))
* **ui:** flatten activity, status panel, onboarding and launch screens ([#92](https://github.com/runkids/skillshare-app/issues/92)) ([84629e1](https://github.com/runkids/skillshare-app/commit/84629e1d79b4c559b07cda3ee5e156ed21ebb120))
* **updates:** one Updates tab for the app, the CLI and resources ([#91](https://github.com/runkids/skillshare-app/issues/91)) ([5ad7898](https://github.com/runkids/skillshare-app/commit/5ad7898178568404332071138f8d0fb4d745af59))


### Bug Fixes

* **about:** show the square app icon instead of the wide logo ([#95](https://github.com/runkids/skillshare-app/issues/95)) ([8ed90ab](https://github.com/runkids/skillshare-app/commit/8ed90ab9ab1f02b8c5c53a7e6ffe7beb95522bd0))
* **activity:** keep the header in place while the list scrolls ([#94](https://github.com/runkids/skillshare-app/issues/94)) ([46a8ad6](https://github.com/runkids/skillshare-app/commit/46a8ad690e6ffc1fb23ccd7d9d9157d150e95d2f))
* **projects:** say where the folder is when it cannot be opened ([#96](https://github.com/runkids/skillshare-app/issues/96)) ([f42744b](https://github.com/runkids/skillshare-app/commit/f42744b03b95038bc6d671c6d7d871d0ee4a6a92))
* **server:** stop killing our own server after a Web UI update ([#98](https://github.com/runkids/skillshare-app/issues/98)) ([a678a84](https://github.com/runkids/skillshare-app/commit/a678a846715047d190eacf486c80ab1cdbd6638a))


### Miscellaneous Chores

* **release:** release 0.7.7 ([#99](https://github.com/runkids/skillshare-app/issues/99)) ([ad59b45](https://github.com/runkids/skillshare-app/commit/ad59b45fe466b72270c2dbf8c2fe9be4f4f5d85b))

## [0.7.6](https://github.com/runkids/skillshare-app/compare/v0.7.5...v0.7.6) (2026-10-27)


### Bug Fixes

* **webview:** reload the CLI page that was open, not the dashboard ([#89](https://github.com/runkids/skillshare-app/issues/89)) ([291d40a](https://github.com/runkids/skillshare-app/commit/291d40a8c240dd64a62cde52d3b5bb2e20815444))

## [0.7.5](https://github.com/runkids/skillshare-app/compare/v0.7.4...v0.7.5) (2026-10-25)


### Bug Fixes

* **linux:** isolate child processes from AppImage libraries ([#86](https://github.com/runkids/skillshare-app/issues/86)) ([7c7af8e](https://github.com/runkids/skillshare-app/commit/7c7af8e1f449291dec6fca7a02272bd8a86d080c))

## [0.7.4](https://github.com/runkids/skillshare-app/compare/v0.7.3...v0.7.4) (2026-10-22)


### Bug Fixes

* **oplog:** catch an upgrade logged before the log directory was watched ([#83](https://github.com/runkids/skillshare-app/issues/83)) ([31b0754](https://github.com/runkids/skillshare-app/commit/31b0754e28f86603fd322d4141b417322de2d272))

## [0.7.3](https://github.com/runkids/skillshare-app/compare/v0.7.2...v0.7.3) (2026-10-14)


### Bug Fixes

* **server:** restart the server after a CLI upgrade made outside the app ([#80](https://github.com/runkids/skillshare-app/issues/80)) ([5d56b3a](https://github.com/runkids/skillshare-app/commit/5d56b3a127b2d1ab0aa3553b2b46b1764320d3f9))

## [0.7.2](https://github.com/runkids/skillshare-app/compare/v0.7.1...v0.7.2) (2026-10-04)


### Bug Fixes

* **status:** split update rows by kind and clear the title bar ([#78](https://github.com/runkids/skillshare-app/issues/78)) ([1382399](https://github.com/runkids/skillshare-app/commit/138239957530e537a3a892df142613cb42ddb32d))

## [0.7.1](https://github.com/runkids/skillshare-app/compare/v0.7.0...v0.7.1) (2026-10-04)


### Bug Fixes

* **projects:** open the dashboard after every project switch ([#76](https://github.com/runkids/skillshare-app/issues/76)) ([14cba86](https://github.com/runkids/skillshare-app/commit/14cba86c45229f78f4e9ddf30e821121b78b1a32))

## [0.7.0](https://github.com/runkids/skillshare-app/compare/v0.6.0...v0.7.0) (2026-10-04)


### Features

* **cli:** show the step a CLI upgrade is on ([#75](https://github.com/runkids/skillshare-app/issues/75)) ([adbba8a](https://github.com/runkids/skillshare-app/commit/adbba8a987eb88866b1154f854d1b33357f28f5a))


### Bug Fixes

* **server:** wait up to 60s for the server to become ready ([#73](https://github.com/runkids/skillshare-app/issues/73)) ([fa21e8e](https://github.com/runkids/skillshare-app/commit/fa21e8e253401cb15bd9be167c2f31d433dc6a8c))

## [0.6.0](https://github.com/runkids/skillshare-app/compare/v0.5.0...v0.6.0) (2026-10-03)


### Features

* **status:** show new app and CLI versions in the status panel ([#72](https://github.com/runkids/skillshare-app/issues/72)) ([9d4cbb4](https://github.com/runkids/skillshare-app/commit/9d4cbb4bceba05dbf8b965da8b3e2b4ab1c3e6f0))


### Bug Fixes

* **cli:** keep one server on its port across CLI upgrades ([#70](https://github.com/runkids/skillshare-app/issues/70)) ([1d9a404](https://github.com/runkids/skillshare-app/commit/1d9a4047b3b34fa340c43ca4646f7dfb069e2f91))

## [0.5.0](https://github.com/runkids/skillshare-app/compare/v0.4.0...v0.5.0) (2026-10-03)


### Features

* drop Quick Actions, the Collect finding and the server dot; new logo ([#66](https://github.com/runkids/skillshare-app/issues/66)) ([189fcf0](https://github.com/runkids/skillshare-app/commit/189fcf01b6c27b41447116952e859c5efebfbdb6))


### Bug Fixes

* **icon:** center the new logo on the icon body ([#68](https://github.com/runkids/skillshare-app/issues/68)) ([6d0bca8](https://github.com/runkids/skillshare-app/commit/6d0bca849f1c737f43cffc5ee02b4d2a2e68e9c3))

## [0.4.0](https://github.com/runkids/skillshare-app/compare/v0.3.2...v0.4.0) (2026-10-01)


### Features

* **quick-actions:** install from a pasted source instead of New skill ([#65](https://github.com/runkids/skillshare-app/issues/65)) ([f7c53b1](https://github.com/runkids/skillshare-app/commit/f7c53b1348ecb69ed27261e8bbdf2dcf09cf1f9e))
* **titlebar:** add Quick Sync, Quick Actions and config files shortcuts ([#64](https://github.com/runkids/skillshare-app/issues/64)) ([a429baf](https://github.com/runkids/skillshare-app/commit/a429baf3104eb11615a750bbf362f9062c0bd9f7))
* **tray:** open the menu on left-click ([#62](https://github.com/runkids/skillshare-app/issues/62)) ([12328fa](https://github.com/runkids/skillshare-app/commit/12328fa2025f515a500bbf454a1e904be2026ba6))

## [0.3.2](https://github.com/runkids/skillshare-app/compare/v0.3.1...v0.3.2) (2026-10-01)


### Bug Fixes

* **linux:** bundle the AppImage with Tauri CLI 2.12 ([#60](https://github.com/runkids/skillshare-app/issues/60)) ([9102124](https://github.com/runkids/skillshare-app/commit/910212444b3608241dcd5b5707b0c6ae1e1945ab))

## [0.3.1](https://github.com/runkids/skillshare-app/compare/v0.3.0...v0.3.1) (2026-10-01)


### Bug Fixes

* **server:** ignore servers the app did not start ([#58](https://github.com/runkids/skillshare-app/issues/58)) ([57259df](https://github.com/runkids/skillshare-app/commit/57259df0b1a97a5a84f8c9bbb69b2c55b1140269))

## [0.3.0](https://github.com/runkids/skillshare-app/compare/v0.2.0...v0.3.0) (2026-10-01)


### Features

* **status:** open the Web UI page instead of running panel actions ([#56](https://github.com/runkids/skillshare-app/issues/56)) ([55a3010](https://github.com/runkids/skillshare-app/commit/55a3010301bf27ff1fb79cc60d0483958a2bca41))

## [0.2.0](https://github.com/runkids/skillshare-app/compare/v0.1.0...v0.2.0) (2026-10-01)


### Features

* **tray:** group status, actions, projects and settings ([#53](https://github.com/runkids/skillshare-app/issues/53)) ([550754f](https://github.com/runkids/skillshare-app/commit/550754f6691be09847e0933a840a0c22efb4965f))


### Bug Fixes

* **settings:** center the settings content on wide windows ([#54](https://github.com/runkids/skillshare-app/issues/54)) ([76278ce](https://github.com/runkids/skillshare-app/commit/76278ce682677106f27b41764d0cc8b241eb3485))

## [0.1.0](https://github.com/runkids/skillshare-app/compare/v0.0.17...v0.1.0) (2026-10-01)


### Features

* **activity:** add a day-grouped Activity timeline from skillshare log ([#41](https://github.com/runkids/skillshare-app/issues/41)) ([7c4c0ad](https://github.com/runkids/skillshare-app/commit/7c4c0ad9618ec040a78edbad104c78d79e8876c0))
* **audit:** audit skills after changes that bring in third-party content ([#48](https://github.com/runkids/skillshare-app/issues/48)) ([f8f94e2](https://github.com/runkids/skillshare-app/commit/f8f94e2de204a40b72923c0fc318628d8a4f4805))
* **badges:** refresh update and source-health badges from the CLI operation log ([#46](https://github.com/runkids/skillshare-app/issues/46)) ([03ac84b](https://github.com/runkids/skillshare-app/commit/03ac84b8a3ae818c6e841ba7079e3957c5721285))
* **desktop:** add global quick actions palette ([#45](https://github.com/runkids/skillshare-app/issues/45)) ([b3a4930](https://github.com/runkids/skillshare-app/commit/b3a4930275bb365e222b187d827e3c096a7dd989))
* **desktop:** show server status as a dot and surface a stopped server ([#47](https://github.com/runkids/skillshare-app/issues/47)) ([8df97dd](https://github.com/runkids/skillshare-app/commit/8df97dd2041f90c8ee6e20d17cb1b69f6f6917f8))
* **desktop:** unify title bar status into one button and panel ([#52](https://github.com/runkids/skillshare-app/issues/52)) ([98178ec](https://github.com/runkids/skillshare-app/commit/98178ec93b9cf612d8341b08f7fbd4c174061be6))
* **source-health:** surface target drift and source git state ([#42](https://github.com/runkids/skillshare-app/issues/42)) ([528b199](https://github.com/runkids/skillshare-app/commit/528b199c53b0884c03719becff95d90bc5606c38))
* unify managed resource updates and add tray Update All ([#43](https://github.com/runkids/skillshare-app/issues/43)) ([6939e3b](https://github.com/runkids/skillshare-app/commit/6939e3bcce973fa9f0e22501b9c3638e93c30518))


### Bug Fixes

* **desktop:** drop the traffic-light gap in macOS full screen ([#51](https://github.com/runkids/skillshare-app/issues/51)) ([cc25503](https://github.com/runkids/skillshare-app/commit/cc25503639f64b12ea848e686664805c408d40f3))
* **updates:** re-check the CLI version after an upgrade outside the app ([#50](https://github.com/runkids/skillshare-app/issues/50)) ([d62b89d](https://github.com/runkids/skillshare-app/commit/d62b89d683307d80ef2a994db82e20912d89a614))

## [0.0.17](https://github.com/runkids/skillshare-app/compare/v0.0.16...v0.0.17) (2026-10-01)


### Bug Fixes

* **icon:** give the app icon a rounded-square body that fills the grid ([#38](https://github.com/runkids/skillshare-app/issues/38)) ([ec39182](https://github.com/runkids/skillshare-app/commit/ec39182c347dadee533057121366706d62340c50))

## [0.0.16](https://github.com/runkids/skillshare-app/compare/v0.0.15...v0.0.16) (2026-10-01)


### Bug Fixes

* **update:** clear the skill updates badge once skills are updated ([#32](https://github.com/runkids/skillshare-app/issues/32)) ([35b5946](https://github.com/runkids/skillshare-app/commit/35b594628a0389c068ccd49692dd2ab6b7d8a6d2))

## [0.0.15](https://github.com/runkids/skillshare-app/compare/v0.0.14...v0.0.15) (2026-10-01)


### Bug Fixes

* **about:** report a saved diagnostics file even when it cannot be revealed ([#29](https://github.com/runkids/skillshare-app/issues/29)) ([da7bf07](https://github.com/runkids/skillshare-app/commit/da7bf078f89c2abb2d5c7a1ada8854e623cb3ea5))
* **server:** make stop wait for a restart in progress; drop unused theme preference ([#31](https://github.com/runkids/skillshare-app/issues/31)) ([2c2f108](https://github.com/runkids/skillshare-app/commit/2c2f10851d3fb651c9753a5ff0a9038ac95709f3))

## [0.0.14](https://github.com/runkids/skillshare-app/compare/v0.0.13...v0.0.14) (2026-10-01)


### Features

* **about:** link the app repo and release notes, and export diagnostics ([#22](https://github.com/runkids/skillshare-app/issues/22)) ([a105b4e](https://github.com/runkids/skillshare-app/commit/a105b4e7a654a7c30eb21de6652f00c32b08ee83))
* **server:** supervise the UI server and only clean up our own orphan ([#28](https://github.com/runkids/skillshare-app/issues/28)) ([1776959](https://github.com/runkids/skillshare-app/commit/17769593974262d13dd4b75fda8f413dc8243cb0)), closes [#16](https://github.com/runkids/skillshare-app/issues/16)
* **sync:** auto-sync when skill source files change ([#24](https://github.com/runkids/skillshare-app/issues/24)) ([f61afc2](https://github.com/runkids/skillshare-app/commit/f61afc23b17be6c84fb8cbc9a920016466d030f6)), closes [#10](https://github.com/runkids/skillshare-app/issues/10)
* **update:** check installed skills for updates in the background ([#25](https://github.com/runkids/skillshare-app/issues/25)) ([0d1e57b](https://github.com/runkids/skillshare-app/commit/0d1e57b43c6fda629302cfd23f6c64ca8cf169fd))


### Bug Fixes

* platform PATH separator, dead code removal, and stricter CI ([#26](https://github.com/runkids/skillshare-app/issues/26)) ([c027f6a](https://github.com/runkids/skillshare-app/commit/c027f6a4397eea7fda0edccf2ff09cdc7171798a))
* **webview:** open CLI UI links in the browser and save its downloads ([#23](https://github.com/runkids/skillshare-app/issues/23)) ([a88b492](https://github.com/runkids/skillshare-app/commit/a88b49246d7e2c4c26e0e5706f060f5979dd766f))

## [0.0.13](https://github.com/runkids/skillshare-app/compare/v0.0.12...v0.0.13) (2026-10-01)


### Features

* report what tray Quick Sync did and keep the tray label current ([#18](https://github.com/runkids/skillshare-app/issues/18)) ([03b22a0](https://github.com/runkids/skillshare-app/commit/03b22a0029af21d12271aa9bc1b39d09e9ec515c))
* **update:** restart the app automatically after installing an update ([#19](https://github.com/runkids/skillshare-app/issues/19)) ([6dccee6](https://github.com/runkids/skillshare-app/commit/6dccee622dc6025ba1bb0596088a98af06953fc9))


### Bug Fixes

* **cli:** restart the UI server when upgrading the CLI from Settings ([#17](https://github.com/runkids/skillshare-app/issues/17)) ([389eb1d](https://github.com/runkids/skillshare-app/commit/389eb1d7e563629315762e70d4a3b6fe5c6458e5))
* **projects:** never lose projects.json to a bad read or partial write ([#16](https://github.com/runkids/skillshare-app/issues/16)) ([0098ff8](https://github.com/runkids/skillshare-app/commit/0098ff883961c5dcfdcfe57b85348e191c1ddb8a))
* **tray:** use a monochrome template icon in the macOS menu bar ([#20](https://github.com/runkids/skillshare-app/issues/20)) ([5915c19](https://github.com/runkids/skillshare-app/commit/5915c1902d75acc4aec7bd99eef66e6111373c88))

## [0.0.12](https://github.com/runkids/skillshare-app/compare/v0.0.11...v0.0.12) (2026-10-01)


### Bug Fixes

* keep logs and give the CLI server the user's PATH ([#13](https://github.com/runkids/skillshare-app/issues/13)) ([d5766ad](https://github.com/runkids/skillshare-app/commit/d5766adaa7be8d5c74bbc6fa9e7032959f813b88))

## [0.0.11](https://github.com/runkids/skillshare-app/compare/v0.0.10...v0.0.11) (2026-10-01)


### Features

* check for app and CLI updates and make the app's CLI usable in terminals ([#10](https://github.com/runkids/skillshare-app/issues/10)) ([574c676](https://github.com/runkids/skillshare-app/commit/574c676ea4de75b7690a039f468268626c2f0fea))


### Bug Fixes

* **server:** only kill orphaned skillshare servers listening on our ports ([#12](https://github.com/runkids/skillshare-app/issues/12)) ([e0a4e3a](https://github.com/runkids/skillshare-app/commit/e0a4e3a9440c696e391675955499e0167071f027))

## [0.0.10](https://github.com/runkids/skillshare-app/compare/v0.0.9...v0.0.10) (2026-09-30)


### Features

* **onboarding:** show how to add the CLI to PATH after setup ([#8](https://github.com/runkids/skillshare-app/issues/8)) ([3ff34e1](https://github.com/runkids/skillshare-app/commit/3ff34e10ed53f68d832122de02cb6daebd95ff64))

## [0.0.9](https://github.com/runkids/skillshare-app/compare/v0.0.8...v0.0.9) (2026-09-30)


### Bug Fixes

* unbreak release build and make typecheck real ([#6](https://github.com/runkids/skillshare-app/issues/6)) ([b32b9ab](https://github.com/runkids/skillshare-app/commit/b32b9ab94e829f9e1ffea91083c3c6c68cad879a))

## [0.0.8](https://github.com/runkids/skillshare-app/compare/v0.0.7...v0.0.8) (2026-09-30)


### Features

* refresh shell UI and first-run onboarding ([#4](https://github.com/runkids/skillshare-app/issues/4)) ([e23b66f](https://github.com/runkids/skillshare-app/commit/e23b66f08274df12e614f6610e17fe85f6a57b54))

## [0.0.7](https://github.com/runkids/skillshare-app/compare/v0.0.6...v0.0.7) (2026-09-30)


### Bug Fixes

* find draft releases before preparing release builds ([b0c2995](https://github.com/runkids/skillshare-app/commit/b0c29958f0850ace4c265e4d58ccb6b6f1f56166))

## [0.0.6](https://github.com/runkids/skillshare-app/compare/v0.0.5...v0.0.6) (2026-09-30)


### Features

* run desktop development in Docker and align app integration ([16394aa](https://github.com/runkids/skillshare-app/commit/16394aabae826e7cabf8863e5a7e6ef7484e770c))
