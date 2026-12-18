# Changelog

## [0.48.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.47.0...v0.48.0) (2026-12-17)


### Features

* **daemon:** run local hooks on daemon events ([#356](https://github.com/PuppetMaster2k/apeirogon/issues/356)) ([a1c6a44](https://github.com/PuppetMaster2k/apeirogon/commit/a1c6a44aa1402f46ed9a830885254f9b119a99d8))

## [0.47.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.46.0...v0.47.0) (2026-12-17)


### Features

* **cli:** add a7n events ([#354](https://github.com/PuppetMaster2k/apeirogon/issues/354)) ([556bc0d](https://github.com/PuppetMaster2k/apeirogon/commit/556bc0dbd0de91b5989d8f8826ad9ff16acadfcd))

## [0.46.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.45.0...v0.46.0) (2026-12-17)


### Features

* **daemon:** add local event bus and IPC subscribe ([#353](https://github.com/PuppetMaster2k/apeirogon/issues/353)) ([911f223](https://github.com/PuppetMaster2k/apeirogon/commit/911f223840ba94414ed2414ad6ea38a9f9a4505c))

## [0.45.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.44.6...v0.45.0) (2026-12-16)


### Features

* **cli:** add a7n status --json ([#351](https://github.com/PuppetMaster2k/apeirogon/issues/351)) ([61d1394](https://github.com/PuppetMaster2k/apeirogon/commit/61d139448291e1e6d24556ac8c86f822aedeb778))

## [0.44.6](https://github.com/PuppetMaster2k/apeirogon/compare/v0.44.5...v0.44.6) (2026-11-26)


### Bug Fixes

* **platform:** release wayland capture started while driven ([#340](https://github.com/PuppetMaster2k/apeirogon/issues/340)) ([c712397](https://github.com/PuppetMaster2k/apeirogon/commit/c7123974f0316511af452bf358f9dd2dc466ac5c))

## [0.44.5](https://github.com/PuppetMaster2k/apeirogon/compare/v0.44.4...v0.44.5) (2026-11-25)


### Bug Fixes

* **ci:** build linux release for baseline x86-64 ([#337](https://github.com/PuppetMaster2k/apeirogon/issues/337)) ([8278d70](https://github.com/PuppetMaster2k/apeirogon/commit/8278d70e754207f637d5d0ee1e7c2c25876a5937))

## [0.44.4](https://github.com/PuppetMaster2k/apeirogon/compare/v0.44.3...v0.44.4) (2026-11-19)


### Bug Fixes

* **ci:** fail ci-ok when a check matrix job is cancelled ([#318](https://github.com/PuppetMaster2k/apeirogon/issues/318)) ([c120b43](https://github.com/PuppetMaster2k/apeirogon/commit/c120b43f38f511c3f992b8247c4e8480424655e0))

## [0.44.3](https://github.com/PuppetMaster2k/apeirogon/compare/v0.44.2...v0.44.3) (2026-11-18)


### Bug Fixes

* **platform:** start the daemon when enabling autostart on windows ([#298](https://github.com/PuppetMaster2k/apeirogon/issues/298)) ([85abdd7](https://github.com/PuppetMaster2k/apeirogon/commit/85abdd7a339a4fe4a978fb81203852314c76c4cc))

## [0.44.2](https://github.com/PuppetMaster2k/apeirogon/compare/v0.44.1...v0.44.2) (2026-11-16)


### Bug Fixes

* **gui:** say the daemon is not running instead of the raw os error ([#288](https://github.com/PuppetMaster2k/apeirogon/issues/288)) ([bed0f54](https://github.com/PuppetMaster2k/apeirogon/commit/bed0f544bc1d921fb8a0500c8c1e76dd5cf72cfc))

## [0.44.1](https://github.com/PuppetMaster2k/apeirogon/compare/v0.44.0...v0.44.1) (2026-11-16)


### Bug Fixes

* **platform:** stop trusting pointers in windows feedback thread messages ([#283](https://github.com/PuppetMaster2k/apeirogon/issues/283)) ([70acc9f](https://github.com/PuppetMaster2k/apeirogon/commit/70acc9f2e9c8ff3ca041a2fd13eecb5a0ed9d54f))

## [0.44.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.43.3...v0.44.0) (2026-11-13)


### Features

* use the designed app and tray icons ([#270](https://github.com/PuppetMaster2k/apeirogon/issues/270)) ([398ffe3](https://github.com/PuppetMaster2k/apeirogon/commit/398ffe3cb9ab2a5a76bcc0c13d687cff34a5b4f6))

## [0.43.3](https://github.com/PuppetMaster2k/apeirogon/compare/v0.43.2...v0.43.3) (2026-11-13)


### Bug Fixes

* **gui:** jump to the update result after a manual check ([#267](https://github.com/PuppetMaster2k/apeirogon/issues/267)) ([f0da0e3](https://github.com/PuppetMaster2k/apeirogon/commit/f0da0e3e556c3918d059ea5a4bfb4b67e68a06cf))

## [0.43.2](https://github.com/PuppetMaster2k/apeirogon/compare/v0.43.1...v0.43.2) (2026-11-13)


### Bug Fixes

* **gui:** correct german texts and drop the done status message ([#266](https://github.com/PuppetMaster2k/apeirogon/issues/266)) ([e3bb5f5](https://github.com/PuppetMaster2k/apeirogon/commit/e3bb5f5d3104b25da499b0a8848cae979e2d68ba))

## [0.43.1](https://github.com/PuppetMaster2k/apeirogon/compare/v0.43.0...v0.43.1) (2026-11-13)


### Bug Fixes

* **gui:** time out daemon requests and reconnect ([#263](https://github.com/PuppetMaster2k/apeirogon/issues/263)) ([0b04c27](https://github.com/PuppetMaster2k/apeirogon/commit/0b04c276604d780936a83a11827b2a9e21c1685e))

## [0.43.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.42.0...v0.43.0) (2026-11-13)


### Features

* gradient colours and aperture, sparks and ripple animations ([#261](https://github.com/PuppetMaster2k/apeirogon/issues/261)) ([c2f2624](https://github.com/PuppetMaster2k/apeirogon/commit/c2f26241f115b56be1421043251719acb2fc8fd9))

## [0.42.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.41.0...v0.42.0) (2026-11-12)


### Features

* **gui:** clean up the UI, add Feedback & theming, show monitors in the layout ([#259](https://github.com/PuppetMaster2k/apeirogon/issues/259)) ([85848c1](https://github.com/PuppetMaster2k/apeirogon/commit/85848c1ec636470851aaa053d31505d27395408e))

## [0.41.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.40.0...v0.41.0) (2026-11-12)


### Features

* **gui:** translate the GUI, starting with German ([#255](https://github.com/PuppetMaster2k/apeirogon/issues/255)) ([fd8f4e2](https://github.com/PuppetMaster2k/apeirogon/commit/fd8f4e21e872572d0ab27c5a9704dd940d939793))

## [0.40.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.39.1...v0.40.0) (2026-11-12)


### Features

* sync the feedback design across the desk ([#252](https://github.com/PuppetMaster2k/apeirogon/issues/252)) ([bb16989](https://github.com/PuppetMaster2k/apeirogon/commit/bb16989a574bff958b38a704a48ad4acccbc59c6))

## [0.39.1](https://github.com/PuppetMaster2k/apeirogon/compare/v0.39.0...v0.39.1) (2026-11-12)


### Bug Fixes

* play the landing animation on every arrival ([#251](https://github.com/PuppetMaster2k/apeirogon/issues/251)) ([642bf81](https://github.com/PuppetMaster2k/apeirogon/commit/642bf81c67df01201c85d94a32958639912a4637))

## [0.39.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.38.0...v0.39.0) (2026-11-12)


### Features

* choose the landing animation ([#249](https://github.com/PuppetMaster2k/apeirogon/issues/249)) ([1a5baee](https://github.com/PuppetMaster2k/apeirogon/commit/1a5baee079e03af6950102cc1133ea5d1549e6cd))

## [0.38.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.37.0...v0.38.0) (2026-11-12)


### Features

* choose the edge feedback style, colour and size ([#247](https://github.com/PuppetMaster2k/apeirogon/issues/247)) ([46dfa09](https://github.com/PuppetMaster2k/apeirogon/commit/46dfa09e73d25f7e14b267bee4c14f778224316e))

## [0.37.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.36.0...v0.37.0) (2026-11-12)


### Features

* cross through the MacBook notch only ([#244](https://github.com/PuppetMaster2k/apeirogon/issues/244)) ([b05f19b](https://github.com/PuppetMaster2k/apeirogon/commit/b05f19bdd2423c18803d54788b6eb829cc401a02))

## [0.36.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.35.0...v0.36.0) (2026-11-12)


### Features

* show why a paired machine is not connected ([#242](https://github.com/PuppetMaster2k/apeirogon/issues/242)) ([fadd615](https://github.com/PuppetMaster2k/apeirogon/commit/fadd615b4d748dc5ef1baafa790e46ec4cc9ebee))

## [0.35.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.34.0...v0.35.0) (2026-11-12)


### Features

* **gui:** opt-in check for new releases ([#240](https://github.com/PuppetMaster2k/apeirogon/issues/240)) ([2b13353](https://github.com/PuppetMaster2k/apeirogon/commit/2b133533effc5e7fa2b0daefe6ec3fefba9eda76))

## [0.34.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.33.0...v0.34.0) (2026-11-11)


### Features

* per-peer switch to stop this machine driving a peer ([#238](https://github.com/PuppetMaster2k/apeirogon/issues/238)) ([2440a04](https://github.com/PuppetMaster2k/apeirogon/commit/2440a04691ce2799608242de2ab54bdb22b5c642))

## [0.33.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.32.1...v0.33.0) (2026-11-11)


### Features

* **gui:** hide addresses for screenshots and streaming ([#235](https://github.com/PuppetMaster2k/apeirogon/issues/235)) ([e657d14](https://github.com/PuppetMaster2k/apeirogon/commit/e657d14656ef173917e943214970873c8041e202))

## [0.32.1](https://github.com/PuppetMaster2k/apeirogon/compare/v0.32.0...v0.32.1) (2026-11-11)


### Bug Fixes

* **daemon:** glow only on edges that lead to a machine ([#232](https://github.com/PuppetMaster2k/apeirogon/issues/232)) ([cc7c2d8](https://github.com/PuppetMaster2k/apeirogon/commit/cc7c2d86fab0db483de373ee6309299bbe965b04))

## [0.32.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.31.0...v0.32.0) (2026-11-11)


### Features

* **gui:** choose System, Light or Dark appearance ([#230](https://github.com/PuppetMaster2k/apeirogon/issues/230)) ([2ed77d2](https://github.com/PuppetMaster2k/apeirogon/commit/2ed77d205aa416664bd2d1aea437a42da7953480))

## [0.31.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.30.1...v0.31.0) (2026-11-11)


### Features

* hide the cursor of the machine that is driving a peer ([#228](https://github.com/PuppetMaster2k/apeirogon/issues/228)) ([cd25e32](https://github.com/PuppetMaster2k/apeirogon/commit/cd25e32d2c08d4f44f39677016abd1d23f43a859))

## [0.30.1](https://github.com/PuppetMaster2k/apeirogon/compare/v0.30.0...v0.30.1) (2026-11-11)


### Bug Fixes

* **daemon:** keep a re-paired host's pin across restarts ([#226](https://github.com/PuppetMaster2k/apeirogon/issues/226)) ([d5dc724](https://github.com/PuppetMaster2k/apeirogon/commit/d5dc7241fdc25f9f172286f2fe715f59c1c34b2d))

## [0.30.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.29.0...v0.30.0) (2026-11-11)


### Features

* per-peer pointer speed, scroll speed and reverse scrolling ([#224](https://github.com/PuppetMaster2k/apeirogon/issues/224)) ([a06145f](https://github.com/PuppetMaster2k/apeirogon/commit/a06145f7fb20ac5029380b95584f23ffc3c7f010))

## [0.29.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.28.0...v0.29.0) (2026-11-11)


### Features

* keep listed keys and buttons on the local machine while driving ([#218](https://github.com/PuppetMaster2k/apeirogon/issues/218)) ([35acda8](https://github.com/PuppetMaster2k/apeirogon/commit/35acda84032e64b4712ae26ddb0749a2d34f8ca5))

## [0.28.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.27.0...v0.28.0) (2026-11-11)


### Features

* hide the cursor on a machine when input leaves it ([#217](https://github.com/PuppetMaster2k/apeirogon/issues/217)) ([3e57a05](https://github.com/PuppetMaster2k/apeirogon/commit/3e57a05164e5331532abf1aa82205030a2f7ce12))

## [0.27.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.26.3...v0.27.0) (2026-11-11)


### Features

* **core:** let edge pressure decay instead of resetting ([#216](https://github.com/PuppetMaster2k/apeirogon/issues/216)) ([48ab580](https://github.com/PuppetMaster2k/apeirogon/commit/48ab580c36bf490639cb377dd73575303605b4ba))

## [0.26.3](https://github.com/PuppetMaster2k/apeirogon/compare/v0.26.2...v0.26.3) (2026-11-11)


### Bug Fixes

* cross and land on each monitor's outer edge ([#215](https://github.com/PuppetMaster2k/apeirogon/issues/215)) ([d7d6162](https://github.com/PuppetMaster2k/apeirogon/commit/d7d6162a0cf5feb85130012a18b38857c4d7ef63))

## [0.26.2](https://github.com/PuppetMaster2k/apeirogon/compare/v0.26.1...v0.26.2) (2026-11-11)


### Bug Fixes

* stuck modifiers after hotkeys, keycap wrapping and press-to-record ([#198](https://github.com/PuppetMaster2k/apeirogon/issues/198)) ([12311fa](https://github.com/PuppetMaster2k/apeirogon/commit/12311fa7c41de9cc7834095f036220a685c1e89e))

## [0.26.1](https://github.com/PuppetMaster2k/apeirogon/compare/v0.26.0...v0.26.1) (2026-11-11)


### Bug Fixes

* Windows edge crossing and dropped IPC clients ([#196](https://github.com/PuppetMaster2k/apeirogon/issues/196)) ([ac877bf](https://github.com/PuppetMaster2k/apeirogon/commit/ac877bfb008e92949175f14a9fab21ed3440789e))

## [0.26.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.25.0...v0.26.0) (2026-11-10)


### Features

* **platform:** macOS edge glow, landing indicator and haptics ([#192](https://github.com/PuppetMaster2k/apeirogon/issues/192)) ([ac85be4](https://github.com/PuppetMaster2k/apeirogon/commit/ac85be418b1bc47148c94d38d63af0aa104eabea))

## [0.25.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.24.0...v0.25.0) (2026-11-10)


### Features

* **platform:** Windows edge glow and landing indicator ([#191](https://github.com/PuppetMaster2k/apeirogon/issues/191)) ([b9ef7ad](https://github.com/PuppetMaster2k/apeirogon/commit/b9ef7ad3f7f12dcb5f9ea5f9b9b3a5fc7e167c07))

## [0.24.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.23.0...v0.24.0) (2026-11-10)


### Features

* **platform:** X11 edge glow and landing indicator ([#190](https://github.com/PuppetMaster2k/apeirogon/issues/190)) ([86dae45](https://github.com/PuppetMaster2k/apeirogon/commit/86dae45faa064bc9ab3acaa5808f5c81d83747ae))

## [0.23.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.22.0...v0.23.0) (2026-11-10)


### Features

* edge push progress and landing feedback interface ([#188](https://github.com/PuppetMaster2k/apeirogon/issues/188)) ([4a48df2](https://github.com/PuppetMaster2k/apeirogon/commit/4a48df26a288889abf317376a33551e0d8244bc6))

## [0.22.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.21.1...v0.22.0) (2026-11-10)


### Features

* keep the pointer in full-screen apps ([#180](https://github.com/PuppetMaster2k/apeirogon/issues/180)) ([c9524f7](https://github.com/PuppetMaster2k/apeirogon/commit/c9524f7008cb8ceb3767d62ff5d1983485750119))

## [0.21.1](https://github.com/PuppetMaster2k/apeirogon/compare/v0.21.0...v0.21.1) (2026-11-10)


### Bug Fixes

* **daemon:** never store a pin for this machine ([#181](https://github.com/PuppetMaster2k/apeirogon/issues/181)) ([43fe388](https://github.com/PuppetMaster2k/apeirogon/commit/43fe3889d47d01831e8f850bbf66cb6a49a5b900))

## [0.21.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.20.0...v0.21.0) (2026-11-09)


### Features

* drive Windows shortcuts with Mac trackpad swipes ([#178](https://github.com/PuppetMaster2k/apeirogon/issues/178)) ([9c336e8](https://github.com/PuppetMaster2k/apeirogon/commit/9c336e87325e3ccf2c23ee2f8def24e310cd3919))

## [0.20.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.19.0...v0.20.0) (2026-11-09)


### Features

* warn when the Windows firewall blocks links ([#176](https://github.com/PuppetMaster2k/apeirogon/issues/176)) ([c636152](https://github.com/PuppetMaster2k/apeirogon/commit/c636152fcffc1c4daf1c3f8ec58307bd5b9769f2))

## [0.19.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.18.0...v0.19.0) (2026-11-06)


### Features

* shake the mouse to return home ([#174](https://github.com/PuppetMaster2k/apeirogon/issues/174)) ([8de36df](https://github.com/PuppetMaster2k/apeirogon/commit/8de36df5c34a20f10dddd67b5411d33d83932c14))

## [0.18.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.17.0...v0.18.0) (2026-11-06)


### Features

* hold the trigger key to switch ([#172](https://github.com/PuppetMaster2k/apeirogon/issues/172)) ([ab4c3e1](https://github.com/PuppetMaster2k/apeirogon/commit/ab4c3e19c97f50256ff5d5f1d0985b31b03664a5))

## [0.17.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.16.0...v0.17.0) (2026-11-06)


### Features

* corner crossings and disabled edge thirds ([#170](https://github.com/PuppetMaster2k/apeirogon/issues/170)) ([eed9518](https://github.com/PuppetMaster2k/apeirogon/commit/eed951813782f35c72647db0ece7ab165d0ccb3b))

## [0.16.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.15.7...v0.16.0) (2026-11-06)


### Features

* show machines at their real screen size on the layout canvas ([#167](https://github.com/PuppetMaster2k/apeirogon/issues/167)) ([7f04f27](https://github.com/PuppetMaster2k/apeirogon/commit/7f04f277293c62b03cf583bcacda74a609edc3bb))

## [0.15.7](https://github.com/PuppetMaster2k/apeirogon/compare/v0.15.6...v0.15.7) (2026-11-05)


### Bug Fixes

* update workspace lockfile to 0.15.6 ([#165](https://github.com/PuppetMaster2k/apeirogon/issues/165)) ([9edde9a](https://github.com/PuppetMaster2k/apeirogon/commit/9edde9a865ce734d67e5791a20cd99e210870d25))

## [0.15.6](https://github.com/PuppetMaster2k/apeirogon/compare/v0.15.5...v0.15.6) (2026-11-05)


### Bug Fixes

* **gui:** keep pages inside the window and draw the layout smaller ([#163](https://github.com/PuppetMaster2k/apeirogon/issues/163)) ([f226501](https://github.com/PuppetMaster2k/apeirogon/commit/f226501944f20fc8000e1391baa3de6ffdea6b57))

## [0.15.5](https://github.com/PuppetMaster2k/apeirogon/compare/v0.15.4...v0.15.5) (2026-11-05)


### Bug Fixes

* **daemon:** rate-limit what a peer can trigger ([#157](https://github.com/PuppetMaster2k/apeirogon/issues/157)) ([720b655](https://github.com/PuppetMaster2k/apeirogon/commit/720b65590bbe852632602c58a3a99c8a729415cc))

## [0.15.4](https://github.com/PuppetMaster2k/apeirogon/compare/v0.15.3...v0.15.4) (2026-11-04)


### Bug Fixes

* **ipc:** accept confirms the held offer the user saw ([#154](https://github.com/PuppetMaster2k/apeirogon/issues/154)) ([d9cc847](https://github.com/PuppetMaster2k/apeirogon/commit/d9cc84737a0fe09319d22fdeae4f1afaea930662))

## [0.15.3](https://github.com/PuppetMaster2k/apeirogon/compare/v0.15.2...v0.15.3) (2026-11-04)


### Bug Fixes

* bound peer-supplied version counters ([#153](https://github.com/PuppetMaster2k/apeirogon/issues/153)) ([9b3d0de](https://github.com/PuppetMaster2k/apeirogon/commit/9b3d0de110a100dc248311bc59b9c5e3fc0bc73e))

## [0.15.2](https://github.com/PuppetMaster2k/apeirogon/compare/v0.15.1...v0.15.2) (2026-11-04)


### Bug Fixes

* **daemon:** harden peer input and simplify the daemon ([#147](https://github.com/PuppetMaster2k/apeirogon/issues/147)) ([eeb7312](https://github.com/PuppetMaster2k/apeirogon/commit/eeb731286bc0126ce4d12acd4d27380ab86ba34e))

## [0.15.1](https://github.com/PuppetMaster2k/apeirogon/compare/v0.15.0...v0.15.1) (2026-11-04)


### Bug Fixes

* update workspace lockfile to 0.15.0 ([#145](https://github.com/PuppetMaster2k/apeirogon/issues/145)) ([406a03e](https://github.com/PuppetMaster2k/apeirogon/commit/406a03e2e34b07ce9e2ac07438912ab88774c613))

## [0.15.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.14.0...v0.15.0) (2026-11-04)


### Features

* add clipboard ask policy ([#99](https://github.com/PuppetMaster2k/apeirogon/issues/99)) ([7641347](https://github.com/PuppetMaster2k/apeirogon/commit/7641347ff53e672d7347de852b0d135eb791f069))
* add daemon logs, autostart and a7n switch, daemon and logs commands ([#59](https://github.com/PuppetMaster2k/apeirogon/issues/59)) ([20ce5ce](https://github.com/PuppetMaster2k/apeirogon/commit/20ce5ce4fc153e19384f43c6cdf817cb9a3b3f94))
* add desk-wide layout with sync and a7n layout editor ([#51](https://github.com/PuppetMaster2k/apeirogon/issues/51)) ([dd294a6](https://github.com/PuppetMaster2k/apeirogon/commit/dd294a6b2130b9c1b3670df8e2c25d336bdcbed2))
* add image clipboard ([#78](https://github.com/PuppetMaster2k/apeirogon/issues/78)) ([99c21ca](https://github.com/PuppetMaster2k/apeirogon/commit/99c21ca4fc16efc06421b14f14fe13b116774ab2))
* add per-peer file policy and receive directory settings ([#131](https://github.com/PuppetMaster2k/apeirogon/issues/131)) ([5e6c92c](https://github.com/PuppetMaster2k/apeirogon/commit/5e6c92c1c32edd3de7635be740cc970524b1bb58))
* add safety hotkeys for return home, lock and jump ([#55](https://github.com/PuppetMaster2k/apeirogon/issues/55)) ([96cda41](https://github.com/PuppetMaster2k/apeirogon/commit/96cda41ad9a0fb845a153ed04b43492afb647f71))
* add text clipboard generations, exclusion and per-peer policy ([#58](https://github.com/PuppetMaster2k/apeirogon/issues/58)) ([9701c1d](https://github.com/PuppetMaster2k/apeirogon/commit/9701c1d9bebd1783a02adbf1d225dad7f6c180c9))
* add toml config with a7n init and a7n config ([#54](https://github.com/PuppetMaster2k/apeirogon/issues/54)) ([4e0f54d](https://github.com/PuppetMaster2k/apeirogon/commit/4e0f54dbdb44e00e8eea3bcefd83cca6f55211e3))
* **cli:** add a7n clip status command ([#62](https://github.com/PuppetMaster2k/apeirogon/issues/62)) ([497f745](https://github.com/PuppetMaster2k/apeirogon/commit/497f745a9920c97b59abfaea102ddfe0bdd11c50))
* **cli:** add status, pair, unpair and connect over the daemon socket ([#48](https://github.com/PuppetMaster2k/apeirogon/issues/48)) ([3530eec](https://github.com/PuppetMaster2k/apeirogon/commit/3530eec6bcf75b70546e2ffbf7ec9c18750a972d))
* **core:** add focus ownership and routing state machine ([#50](https://github.com/PuppetMaster2k/apeirogon/issues/50)) ([a6213c0](https://github.com/PuppetMaster2k/apeirogon/commit/a6213c06adbdee5c93627f20cde788f9a037322c))
* **core:** add link liveness with ping, rtt and drop rules ([#43](https://github.com/PuppetMaster2k/apeirogon/issues/43)) ([ce4f02f](https://github.com/PuppetMaster2k/apeirogon/commit/ce4f02ff0a13b0bcfe10cd5861427fb934775368))
* **core:** add signed desk membership and revocation ([#45](https://github.com/PuppetMaster2k/apeirogon/issues/45)) ([0fbbc37](https://github.com/PuppetMaster2k/apeirogon/commit/0fbbc376ec317f4f725e7e410951beb11db1ebce)), closes [#8](https://github.com/PuppetMaster2k/apeirogon/issues/8)
* **core:** add spake2 pairing with a 6-digit code ([#44](https://github.com/PuppetMaster2k/apeirogon/issues/44)) ([fe9d05b](https://github.com/PuppetMaster2k/apeirogon/commit/fe9d05b5007d2604d6b9e2cf276c34e5f724038a))
* **core:** validate file manifests and plan resumed transfers ([#130](https://github.com/PuppetMaster2k/apeirogon/issues/130)) ([fda0413](https://github.com/PuppetMaster2k/apeirogon/commit/fda04138a214c260de896887743b162088d9b7ac))
* **daemon:** add device identity and pin store ([#41](https://github.com/PuppetMaster2k/apeirogon/issues/41)) ([85de928](https://github.com/PuppetMaster2k/apeirogon/commit/85de9283cfbb94d9c9de6629703fcc29e6899d84))
* **daemon:** add pinned quic link and handshake ([#42](https://github.com/PuppetMaster2k/apeirogon/issues/42)) ([f096b11](https://github.com/PuppetMaster2k/apeirogon/commit/f096b116ea352392ddd4ccb1e1c1680d35ff337b))
* **daemon:** add state-owning daemon loop ([#46](https://github.com/PuppetMaster2k/apeirogon/issues/46)) ([9eac651](https://github.com/PuppetMaster2k/apeirogon/commit/9eac651d0e759038f3328f20a1e919cb9e3af134))
* **daemon:** discover and dial desk members over mdns ([#49](https://github.com/PuppetMaster2k/apeirogon/issues/49)) ([1128d6a](https://github.com/PuppetMaster2k/apeirogon/commit/1128d6afed61036a4338d1477de4f832e31411bb))
* **daemon:** fetch lazy clipboard text on paste ([#60](https://github.com/PuppetMaster2k/apeirogon/issues/60)) ([c108b52](https://github.com/PuppetMaster2k/apeirogon/commit/c108b5231541e2a5b14fc9314fcd8323294b1d7d))
* **daemon:** no edge crossing while a mouse button is held ([#120](https://github.com/PuppetMaster2k/apeirogon/issues/120)) ([7cdc20a](https://github.com/PuppetMaster2k/apeirogon/commit/7cdc20a9a669fc707e97be6601b3a3f66fe5a117))
* **daemon:** notify about large incoming transfers and held file offers ([#140](https://github.com/PuppetMaster2k/apeirogon/issues/140)) ([e46f477](https://github.com/PuppetMaster2k/apeirogon/commit/e46f477e2ce1a5d19f93781fb35829e7059acdbf))
* file clipboard and transfer ([#134](https://github.com/PuppetMaster2k/apeirogon/issues/134)) ([f8d0d07](https://github.com/PuppetMaster2k/apeirogon/commit/f8d0d075560d5d51b31f4165265127fcb0e18b8e))
* **gui:** add design theme, fonts, icons and sidebar shell ([#103](https://github.com/PuppetMaster2k/apeirogon/issues/103)) ([da33aac](https://github.com/PuppetMaster2k/apeirogon/commit/da33aacce21ebbbb69e26dc9be80c38be83b93ba))
* **gui:** add egui settings window and tray with pause ([#79](https://github.com/PuppetMaster2k/apeirogon/issues/79)) ([76e696a](https://github.com/PuppetMaster2k/apeirogon/commit/76e696a1970f285a3ceeaf3870b3dfc69ea30ac7))
* guide macOS permission onboarding ([#106](https://github.com/PuppetMaster2k/apeirogon/issues/106)) ([4c99cfa](https://github.com/PuppetMaster2k/apeirogon/commit/4c99cfa950f7bb59dd4cc2ae090f44b5deacf381))
* **gui:** rebuild screens to the new design ([#104](https://github.com/PuppetMaster2k/apeirogon/issues/104)) ([9251d79](https://github.com/PuppetMaster2k/apeirogon/commit/9251d795cddceddd77ab5b44d4374a5ef3616566))
* **gui:** snap machines to each other and prevent overlap on the layout canvas ([#119](https://github.com/PuppetMaster2k/apeirogon/issues/119)) ([0a77ca9](https://github.com/PuppetMaster2k/apeirogon/commit/0a77ca95f4485347e7d7ff604fd9b0e6e263c902))
* **ipc:** add user-only local socket api ([#47](https://github.com/PuppetMaster2k/apeirogon/issues/47)) ([0c2debe](https://github.com/PuppetMaster2k/apeirogon/commit/0c2debe40ec3d0d3024dd5afe03212212ad45fde))
* **platform:** add macos clipboard backend ([#64](https://github.com/PuppetMaster2k/apeirogon/issues/64)) ([26110b8](https://github.com/PuppetMaster2k/apeirogon/commit/26110b878f19761b5893a8089d6c69ff378faf10))
* **platform:** add macos input capture and injection ([#65](https://github.com/PuppetMaster2k/apeirogon/issues/65)) ([0c381b2](https://github.com/PuppetMaster2k/apeirogon/commit/0c381b2d158a3f4ddba33b6680acd65c3d03563e))
* **platform:** add wayland clipboard backend ([#68](https://github.com/PuppetMaster2k/apeirogon/issues/68)) ([34ced10](https://github.com/PuppetMaster2k/apeirogon/commit/34ced1071752b77273dbf4ab4c1e29c8d6e55791))
* **platform:** add wayland input capture and injection ([#67](https://github.com/PuppetMaster2k/apeirogon/issues/67)) ([10eca16](https://github.com/PuppetMaster2k/apeirogon/commit/10eca16b1b83047e45e36cd6742f01d7fdc09f83))
* **platform:** add windows clipboard backend ([#63](https://github.com/PuppetMaster2k/apeirogon/issues/63)) ([bc7e19e](https://github.com/PuppetMaster2k/apeirogon/commit/bc7e19e5b8cb67ee5b2c2f8de9d9045230ecea5b))
* **platform:** add windows input capture and injection ([#57](https://github.com/PuppetMaster2k/apeirogon/issues/57)) ([450b57d](https://github.com/PuppetMaster2k/apeirogon/commit/450b57d7644ddfca13e2cfb8fcdef7fda0fc0ab4))
* **platform:** add x11 clipboard backend ([#61](https://github.com/PuppetMaster2k/apeirogon/issues/61)) ([b22a30e](https://github.com/PuppetMaster2k/apeirogon/commit/b22a30ecdd97feeb40357e6e5ea7b348c2dae91d))
* **platform:** add x11 input capture and injection ([#53](https://github.com/PuppetMaster2k/apeirogon/issues/53)) ([b8176ad](https://github.com/PuppetMaster2k/apeirogon/commit/b8176ade92ab62700c550bf749ca235812e301ee))
* **platform:** capture unaccelerated Windows pointer deltas via Raw Input ([#86](https://github.com/PuppetMaster2k/apeirogon/issues/86)) ([b40e8c0](https://github.com/PuppetMaster2k/apeirogon/commit/b40e8c0ab6a3aa916917edf4f07e2c231459b18f))
* **proto:** add wire format, framing and limits ([#39](https://github.com/PuppetMaster2k/apeirogon/issues/39)) ([538d00f](https://github.com/PuppetMaster2k/apeirogon/commit/538d00f7e4f187ec14a78b5a8504b9297e64e065))
* refuse file receives without free space, document files ([#138](https://github.com/PuppetMaster2k/apeirogon/issues/138)) ([b7f690f](https://github.com/PuppetMaster2k/apeirogon/commit/b7f690ff22cf4b74ca5bfcaf91689765bbecbe5e))
* route captured input through focus to the driven machine ([#52](https://github.com/PuppetMaster2k/apeirogon/issues/52)) ([9d4c831](https://github.com/PuppetMaster2k/apeirogon/commit/9d4c83178bdcb61b07087ebc0dacbdfc6263cd6e))
* swap Cmd and Ctrl between macOS and other systems by default ([#121](https://github.com/PuppetMaster2k/apeirogon/issues/121)) ([69062b3](https://github.com/PuppetMaster2k/apeirogon/commit/69062b3f39e860bcd93ccb66c75fa6759c286bdd))
* sync convenience settings across the desk ([#56](https://github.com/PuppetMaster2k/apeirogon/issues/56)) ([396f230](https://github.com/PuppetMaster2k/apeirogon/commit/396f2308bbb3422603e1f5f0faacd3508a7dbfa5))
* wake sleeping desk members with wake-on-LAN ([#142](https://github.com/PuppetMaster2k/apeirogon/issues/142)) ([9dca267](https://github.com/PuppetMaster2k/apeirogon/commit/9dca26792293c62948bdbfba0508739aa707fdd2))


### Bug Fixes

* bind the control socket before input start and clean up wayland review findings ([#70](https://github.com/PuppetMaster2k/apeirogon/issues/70)) ([895a76f](https://github.com/PuppetMaster2k/apeirogon/commit/895a76f414aa91c6c2fefa19e41ef3ecfdfbf8fb))
* correct daemon crate name, licenses and msrv ([#37](https://github.com/PuppetMaster2k/apeirogon/issues/37)) ([b1b0a4c](https://github.com/PuppetMaster2k/apeirogon/commit/b1b0a4c722181ad31c61ca2081c1cfc02ae21deb))
* **platform:** stop macOS input freezing when Accessibility is revoked ([#122](https://github.com/PuppetMaster2k/apeirogon/issues/122)) ([da829dc](https://github.com/PuppetMaster2k/apeirogon/commit/da829dc10b3f6531566c0be3b89b5fb78066db99))

## [0.14.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.13.0...v0.14.0) (2026-11-04)


### Features

* wake sleeping desk members with wake-on-LAN ([#142](https://github.com/PuppetMaster2k/apeirogon/issues/142)) ([9dca267](https://github.com/PuppetMaster2k/apeirogon/commit/9dca26792293c62948bdbfba0508739aa707fdd2))

## [0.13.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.12.0...v0.13.0) (2026-11-04)


### Features

* **daemon:** notify about large incoming transfers and held file offers ([#140](https://github.com/PuppetMaster2k/apeirogon/issues/140)) ([e46f477](https://github.com/PuppetMaster2k/apeirogon/commit/e46f477e2ce1a5d19f93781fb35829e7059acdbf))

## [0.12.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.11.0...v0.12.0) (2026-11-04)


### Features

* refuse file receives without free space, document files ([#138](https://github.com/PuppetMaster2k/apeirogon/issues/138)) ([b7f690f](https://github.com/PuppetMaster2k/apeirogon/commit/b7f690ff22cf4b74ca5bfcaf91689765bbecbe5e))

## [0.11.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.10.0...v0.11.0) (2026-11-03)


### Features

* file clipboard and transfer ([#134](https://github.com/PuppetMaster2k/apeirogon/issues/134)) ([f8d0d07](https://github.com/PuppetMaster2k/apeirogon/commit/f8d0d075560d5d51b31f4165265127fcb0e18b8e))

## [0.10.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.9.0...v0.10.0) (2026-11-03)


### Features

* add per-peer file policy and receive directory settings ([#131](https://github.com/PuppetMaster2k/apeirogon/issues/131)) ([5e6c92c](https://github.com/PuppetMaster2k/apeirogon/commit/5e6c92c1c32edd3de7635be740cc970524b1bb58))

## [0.9.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.8.0...v0.9.0) (2026-11-03)


### Features

* **core:** validate file manifests and plan resumed transfers ([#130](https://github.com/PuppetMaster2k/apeirogon/issues/130)) ([fda0413](https://github.com/PuppetMaster2k/apeirogon/commit/fda04138a214c260de896887743b162088d9b7ac))

## [0.8.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.7.0...v0.8.0) (2026-11-03)


### Features

* **daemon:** no edge crossing while a mouse button is held ([#120](https://github.com/PuppetMaster2k/apeirogon/issues/120)) ([7cdc20a](https://github.com/PuppetMaster2k/apeirogon/commit/7cdc20a9a669fc707e97be6601b3a3f66fe5a117))
* **gui:** snap machines to each other and prevent overlap on the layout canvas ([#119](https://github.com/PuppetMaster2k/apeirogon/issues/119)) ([0a77ca9](https://github.com/PuppetMaster2k/apeirogon/commit/0a77ca95f4485347e7d7ff604fd9b0e6e263c902))
* swap Cmd and Ctrl between macOS and other systems by default ([#121](https://github.com/PuppetMaster2k/apeirogon/issues/121)) ([69062b3](https://github.com/PuppetMaster2k/apeirogon/commit/69062b3f39e860bcd93ccb66c75fa6759c286bdd))


### Bug Fixes

* **platform:** stop macOS input freezing when Accessibility is revoked ([#122](https://github.com/PuppetMaster2k/apeirogon/issues/122)) ([da829dc](https://github.com/PuppetMaster2k/apeirogon/commit/da829dc10b3f6531566c0be3b89b5fb78066db99))

## [0.7.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.6.0...v0.7.0) (2026-10-30)


### Features

* guide macOS permission onboarding ([#106](https://github.com/PuppetMaster2k/apeirogon/issues/106)) ([4c99cfa](https://github.com/PuppetMaster2k/apeirogon/commit/4c99cfa950f7bb59dd4cc2ae090f44b5deacf381))

## [0.6.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.5.0...v0.6.0) (2026-10-30)


### Features

* **gui:** add design theme, fonts, icons and sidebar shell ([#103](https://github.com/PuppetMaster2k/apeirogon/issues/103)) ([da33aac](https://github.com/PuppetMaster2k/apeirogon/commit/da33aacce21ebbbb69e26dc9be80c38be83b93ba))
* **gui:** rebuild screens to the new design ([#104](https://github.com/PuppetMaster2k/apeirogon/issues/104)) ([9251d79](https://github.com/PuppetMaster2k/apeirogon/commit/9251d795cddceddd77ab5b44d4374a5ef3616566))

## [0.5.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.4.0...v0.5.0) (2026-10-30)


### Features

* add clipboard ask policy ([#99](https://github.com/PuppetMaster2k/apeirogon/issues/99)) ([7641347](https://github.com/PuppetMaster2k/apeirogon/commit/7641347ff53e672d7347de852b0d135eb791f069))

## [0.4.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.3.0...v0.4.0) (2026-10-26)


### Features

* **platform:** capture unaccelerated Windows pointer deltas via Raw Input ([#86](https://github.com/PuppetMaster2k/apeirogon/issues/86)) ([b40e8c0](https://github.com/PuppetMaster2k/apeirogon/commit/b40e8c0ab6a3aa916917edf4f07e2c231459b18f))

## [0.3.0](https://github.com/PuppetMaster2k/apeirogon/compare/v0.2.0...v0.3.0) (2026-10-24)


### Features

* add image clipboard ([#78](https://github.com/PuppetMaster2k/apeirogon/issues/78)) ([99c21ca](https://github.com/PuppetMaster2k/apeirogon/commit/99c21ca4fc16efc06421b14f14fe13b116774ab2))
* **gui:** add egui settings window and tray with pause ([#79](https://github.com/PuppetMaster2k/apeirogon/issues/79)) ([76e696a](https://github.com/PuppetMaster2k/apeirogon/commit/76e696a1970f285a3ceeaf3870b3dfc69ea30ac7))

## 0.2.0 - 2026-10-24

### Features

- feat(platform): add wayland clipboard backend (#68)
- feat(platform): add wayland input capture and injection (#67)
- feat(platform): add macos input capture and injection (#65)
- feat(platform): add macos clipboard backend (#64)
- feat(platform): add windows clipboard backend (#63)
- feat(cli): add a7n clip status command (#62)
- feat(platform): add x11 clipboard backend (#61)
- feat(daemon): fetch lazy clipboard text on paste (#60)
- feat: add daemon logs, autostart and a7n switch, daemon and logs commands (#59)
- feat: add text clipboard generations, exclusion and per-peer policy (#58)
- feat(platform): add windows input capture and injection (#57)
- feat: sync convenience settings across the desk (#56)
- feat: add safety hotkeys for return home, lock and jump (#55)
- feat: add toml config with a7n init and a7n config (#54)
- feat(platform): add x11 input capture and injection (#53)
- feat: route captured input through focus to the driven machine (#52)
- feat: add desk-wide layout with sync and a7n layout editor (#51)
- feat(core): add focus ownership and routing state machine (#50)
- feat(daemon): discover and dial desk members over mdns (#49)
- feat(cli): add status, pair, unpair and connect over the daemon socket (#48)
- feat(ipc): add user-only local socket api (#47)
- feat(daemon): add state-owning daemon loop (#46)
- feat(core): add signed desk membership and revocation (#45)
- feat(core): add spake2 pairing with a 6-digit code (#44)
- feat(core): add link liveness with ping, rtt and drop rules (#43)
- feat(daemon): add pinned quic link and handshake (#42)
- feat(daemon): add device identity and pin store (#41)
- feat(proto): add wire format, framing and limits (#39)

### Fixes

- fix: bind the control socket before input start and clean up wayland review findings (#70)
- fix: correct daemon crate name, licenses and msrv (#37)
