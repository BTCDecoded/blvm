# BLVM release notes

Each section is the commits since the previous tag, the linked crate versions from `Cargo.lock`, and checksums when the tag has them. Unreleased is rewritten from commits after the latest tag. A published section is left as it was.

## [Unreleased]

Previous tag: v0.3.0-rc.10
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.52
- `blvm-consensus` 0.1.103
- `blvm-protocol` 0.1.63
- `blvm-sdk` 0.1.34
- `blvm-primitives` 0.1.49
- `blvm-secp256k1` 0.1.26

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- fix(cli): honor missing --config, AssumeUTXO byte order, and config mode ([d8adc3285567](https://github.com/BTCDecoded/blvm/commit/d8adc328556780f239fea3b511411fe1d0e9cb44))
- fix(cli): write config set to the --config path ([86ddf05e688f](https://github.com/BTCDecoded/blvm/commit/86ddf05e688f8ff6e0c72ffd30b69eda44aa6c18))

### Internal

- None in this range.

## [0.3.0-rc.10] - 2026-12-21

Previous tag: v0.3.0-rc.9
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.52
- `blvm-consensus` 0.1.103
- `blvm-protocol` 0.1.63
- `blvm-sdk` 0.1.34
- `blvm-primitives` 0.1.49
- `blvm-secp256k1` 0.1.26

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- ci(release): stop the extra test compile and keep targets off tmpfs ([0f2b6c0ec27e](https://github.com/BTCDecoded/blvm/commit/0f2b6c0ec27eacaacb03a812d57ba7e8415ed537))
- docs(release): accumulate the v0.3.0-rc.9 notes section ([fa062de82b96](https://github.com/BTCDecoded/blvm/commit/fa062de82b96eef5dad1c2ad8e0ff68f772401cf))

## [0.3.0-rc.9] - 2026-12-21

Previous tag: v0.3.0-rc.8
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.52
- `blvm-consensus` 0.1.103
- `blvm-protocol` 0.1.63
- `blvm-sdk` 0.1.34
- `blvm-primitives` 0.1.49
- `blvm-secp256k1` 0.1.26

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- fix(release): stamp the blvm tree that contains the bump script ([cf1e54876443](https://github.com/BTCDecoded/blvm/commit/cf1e54876443da59536dd45b1ff806fd45df0236))

### Internal

- docs(release): accumulate the v0.3.0-rc.8 notes section ([8a0a6d4e0ea3](https://github.com/BTCDecoded/blvm/commit/8a0a6d4e0ea32d1774f32deb3fa2e86838fac134))

## [0.3.0-rc.8] - 2026-12-21

Previous tag: v0.3.0-rc.7
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.52
- `blvm-consensus` 0.1.103
- `blvm-protocol` 0.1.63
- `blvm-sdk` 0.1.34
- `blvm-primitives` 0.1.49
- `blvm-secp256k1` 0.1.26

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- feat(pq): add Hashstone and PANIC CLI activation flags ([b923fec42322](https://github.com/BTCDecoded/blvm/commit/b923fec42322b2954a5d879dbc33e553dddb75cb))

### Fixes

- fix(release): ship installable packages and the versioned GHCR image ([b481eaf1fe86](https://github.com/BTCDecoded/blvm/commit/b481eaf1fe86a4b8a5f64fc4e6dbf614f004c33a))
- fix(ci): restore release notes and crate publish checks ([ab266e5bbe9b](https://github.com/BTCDecoded/blvm/commit/ab266e5bbe9b9e36bb0ec803f34a28c964cfdc6c))
- fix(release): write the SDK lockfile before the locked build ([3fdf05c451da](https://github.com/BTCDecoded/blvm/commit/3fdf05c451da90af65f3e2c90e9985ff8912e9d0))
- fix(release): avoid pipefail SIGPIPE in .PKGINFO check and refresh minimal direct deps ([e51d1791cfbe](https://github.com/BTCDecoded/blvm/commit/e51d1791cfbe129005fd9baad39bed74bbc24a2b))

### Internal

- docs: say the default build compiles rocksdb ([9b7e9611e518](https://github.com/BTCDecoded/blvm/commit/9b7e9611e518710c0c0719660333857aafbe4e67))
- ci: read skip tokens from the full merge range [skip_release] ([0285f34d051f](https://github.com/BTCDecoded/blvm/commit/0285f34d051f3eef4597f9fb55f5a6429ac8d229))
- ci: write the merge commit messages into the skip-token bundle [skip_release] ([22864e53aec4](https://github.com/BTCDecoded/blvm/commit/22864e53aec4732b278fd36c7fbc5bb9b5667565))
- chore(deps): lock node 0.3.50, sdk 0.1.34, and consensus 0.1.103 ([520c22432efe](https://github.com/BTCDecoded/blvm/commit/520c22432efea7f461d068e26e8775edf628911c))
- chore(deps): lock blvm-node 0.3.52 for v0.3.0-rc.8 ([134aba626ea5](https://github.com/BTCDecoded/blvm/commit/134aba626ea529c136b39323d284b44b7e642ac7))
- perf(release): eliminate redundant variant rebuilds, raise CARGO_BUILD_JOBS to 6, and use test profile ([e0d6691a5edd](https://github.com/BTCDecoded/blvm/commit/e0d6691a5edd542bc149ab149acef18128e06d89))

## [0.3.0-rc.7] - 2026-12-18

Previous tag: v0.3.0-rc.6
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.40
- `blvm-consensus` 0.1.97
- `blvm-protocol` 0.1.61
- `blvm-sdk` 0.1.33
- `blvm-primitives` 0.1.48
- `blvm-secp256k1` 0.1.25

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- chore(deps): lock blvm-node 0.3.29 and blvm-primitives 0.1.46 (#58) ([6e9e374ecfc3](https://github.com/BTCDecoded/blvm/commit/6e9e374ecfc3fbc249b5a24b54f8925a61e1c60e))
- chore(deps): lock blvm-node 0.3.40, blvm-primitives 0.1.48, and blvm-consensus 0.1.97 (#59) ([2e734c93b17e](https://github.com/BTCDecoded/blvm/commit/2e734c93b17ea511d911619f82ff9d438c29ef79))

## [0.3.0-rc.6] - 2026-12-15

Previous tag: v0.3.0-rc.5
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.22
- `blvm-consensus` 0.1.96
- `blvm-protocol` 0.1.61
- `blvm-sdk` 0.1.32
- `blvm-primitives` 0.1.45
- `blvm-secp256k1` 0.1.25

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- chore(deps): lock blvm-node 0.3.22 and blvm-primitives 0.1.45 ([e78a39b29c3e](https://github.com/BTCDecoded/blvm/commit/e78a39b29c3efdaaa26398702f4af07519be89fb))

## [0.3.0-rc.5] - 2026-12-14

Previous tag: v0.3.0-rc.4
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.14
- `blvm-consensus` 0.1.96
- `blvm-protocol` 0.1.61
- `blvm-sdk` 0.1.32
- `blvm-primitives` 0.1.43
- `blvm-secp256k1` 0.1.25

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- chore(deps): lock node 0.3.14 and fail release tests on error ([8c3bbad9fded](https://github.com/BTCDecoded/blvm/commit/8c3bbad9fded55b6a68e336b4abe2d978b621420))
- docs(release): record 0.3.0-rc.4 release notes ([890b0596ce9c](https://github.com/BTCDecoded/blvm/commit/890b0596ce9c206db4e80507f9dccde11e5b331b))

## [0.3.0-rc.4] - 2026-12-13

Previous tag: v0.3.0-rc.3
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.13
- `blvm-consensus` 0.1.96
- `blvm-protocol` 0.1.61
- `blvm-sdk` 0.1.32
- `blvm-primitives` 0.1.43
- `blvm-secp256k1` 0.1.25

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- chore(deps): lock Hashcover audit fixes for v0.3.0-rc.4 ([b439c46494eb](https://github.com/BTCDecoded/blvm/commit/b439c46494ebce5d56d57554bb054dc84327ba65))
- docs(release): record 0.3.0-rc.3 release notes ([f968cf46faf4](https://github.com/BTCDecoded/blvm/commit/f968cf46faf402cc0f16ddff169f163e89dfda3d))
- chore(deps): lock consensus 0.1.96, node 0.3.13, and update CLI help for rc.4 ([238b7d342d29](https://github.com/BTCDecoded/blvm/commit/238b7d342d29df23a67039381fbb3d2ce4024251))

## [0.3.0-rc.3] - 2026-12-12

Previous tag: v0.3.0-rc.2
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.11
- `blvm-consensus` 0.1.94
- `blvm-protocol` 0.1.60
- `blvm-sdk` 0.1.32
- `blvm-primitives` 0.1.42
- `blvm-secp256k1` 0.1.25

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- feat(release): attestation bundle, spec-lock evidence, musl static builds, Nix flake ([c07448a4859b](https://github.com/BTCDecoded/blvm/commit/c07448a4859b892632d4d38f3d1be656f5bff387))
- feat(hashcover): add Hashcover CLI flags and update crates.io lockfile (#51) ([cc07e122f6b2](https://github.com/BTCDecoded/blvm/commit/cc07e122f6b26ed0ef1827b8c3ebc017b126e3fd))

### Fixes

- fix(bin): extend graceful shutdown timeout and exit non-zero on forced kill ([e35f02a6ac45](https://github.com/BTCDecoded/blvm/commit/e35f02a6ac454e87690fcc6badb76d244288b308))
- fix(release): write the attestation bundle from relative artifact paths ([25d3aaafdea8](https://github.com/BTCDecoded/blvm/commit/25d3aaafdea89ccac763df3e890feef4ab6c1e85))

### Internal

- docs: record the 0.3.0-rc.2 release notes ([78b6e987c16a](https://github.com/BTCDecoded/blvm/commit/78b6e987c16a4e89ca10a01672b3c3725cec4467))
- ci: run musl and attestation on the official release ([e56ead88a6e0](https://github.com/BTCDecoded/blvm/commit/e56ead88a6e0f1e5dfdeb7bc1b8d99af3bb2dd5e))
- ci(release): pin artifact actions to SHAs and default spec-lock to 0.1.84 ([da0270c5d964](https://github.com/BTCDecoded/blvm/commit/da0270c5d9644908dead1bb58ea0cd9557e7c298))
- build: record the musl openssl packages in Cargo.lock ([b5283dc54762](https://github.com/BTCDecoded/blvm/commit/b5283dc547625917bc990fa345e24fde379d73d5))
- build: lock blvm-node 0.3.9 and blvm-consensus 0.1.93 ([a249bdd76593](https://github.com/BTCDecoded/blvm/commit/a249bdd765937da375ad9be348973f6edaedb927))
- ci(release): hash regular artifact files for attestation ([674fdc31a38e](https://github.com/BTCDecoded/blvm/commit/674fdc31a38ed01a41db5cd5ac2db9615d041557))

## [0.3.0-rc.2] - 2026-12-08

Previous tag: v0.3.0-rc.1
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.2
- `blvm-consensus` 0.1.92
- `blvm-protocol` 0.1.59
- `blvm-sdk` 0.1.32
- `blvm-primitives` 0.1.41
- `blvm-secp256k1` 0.1.25

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs(release): cite the differential that still applies ([8731b5ca0064](https://github.com/BTCDecoded/blvm/commit/8731b5ca00649be55d5ea1458a58dffafe1e965b))
- ci(release): keep incremental off when sccache wraps rustc ([01c73464a2ab](https://github.com/BTCDecoded/blvm/commit/01c73464a2ab49779ab79380178ef03fa2958240))
- ci(release): link aarch64 against glibc 2.31 and 16 KiB pages ([3394e3a9fbc9](https://github.com/BTCDecoded/blvm/commit/3394e3a9fbc9b458651b6a0c328647e28008e6ae))
- ci(release): require dlltool and lock the patched sdk ([a77049558b25](https://github.com/BTCDecoded/blvm/commit/a77049558b2577b551392c957d3041bc319495c9))
- ci: build prerelease candidates from crates.io ([fc7ed3916d74](https://github.com/BTCDecoded/blvm/commit/fc7ed3916d74a1a393629438c02f7ba03b791a8f))
- ci: build the prerelease with the release profile ([604d4b78941b](https://github.com/BTCDecoded/blvm/commit/604d4b78941b2f57639fa848d6ebe34a90a12f4d))
- build: keep sibling crates on the 0.1 line ([64bc65aab00b](https://github.com/BTCDecoded/blvm/commit/64bc65aab00bfa443a89d9b4bf3be31f2e5580cc))
- build: lock the binary to published node 0.3.1 ([7c8588c0122d](https://github.com/BTCDecoded/blvm/commit/7c8588c0122d6798181b50c76301587b13b651e1))
- ci: run the official release on a Zeus GPU host ([0fb84a6c5726](https://github.com/BTCDecoded/blvm/commit/0fb84a6c5726778a4961d650cea387b88dda3427))
- build: lock the binary to published node 0.3.2 ([b6ba371ab6ac](https://github.com/BTCDecoded/blvm/commit/b6ba371ab6ac0a7d6134c9db2e2f02ddc1316ccd))

## [0.3.0-rc.1] - 2026-12-03

Previous tag: v0.3.0-beta.9
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.116
- `blvm-consensus` 0.1.90
- `blvm-protocol` 0.1.57
- `blvm-sdk` 0.1.30
- `blvm-primitives` 0.1.40
- `blvm-secp256k1` 0.1.22

### Checksums

- No checksum file at this revision.

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- fix(release): publish stable notes from the accumulator as a draft ([895812e46b02](https://github.com/BTCDecoded/blvm/commit/895812e46b02c4c5183dbd001fdc5a6ac1e63d73))
- fix(blvm): bump url to 2.5.9 ([1280a7b2e317](https://github.com/BTCDecoded/blvm/commit/1280a7b2e3171555488189f2a2d3b4ea3823428f))
- fix(blvm): install modules without governance and drop unused crypto pins ([9b6bcf513f91](https://github.com/BTCDecoded/blvm/commit/9b6bcf513f913d0502510416f3590f0d3a502272))
- fix(blvm): stay on node features that crates.io already publishes ([319182af83dd](https://github.com/BTCDecoded/blvm/commit/319182af83dd007b8a786cf94e2e710cb9608b8b))
- fix(blvm): turn on Bitcoin Core import in the default build ([0ba511a1fb54](https://github.com/BTCDecoded/blvm/commit/0ba511a1fb5430d383202bd1eb997e2abad3bd2f))
- fix(blvm): allow the intentional default-feature break in semver-checks ([3f835c791527](https://github.com/BTCDecoded/blvm/commit/3f835c79152740c0c97c347237179f4fcbe9aa5e))
- fix(cli): read the RPC cookie for status, peers, sync, and chain ([38491e0e0928](https://github.com/BTCDecoded/blvm/commit/38491e0e09282d34f511422a5f3e2708b5ee1a66))
- fix(release): build the GHCR image from the release manifest ([613f877e5649](https://github.com/BTCDecoded/blvm/commit/613f877e56498714a331b097dc4323f70834c3a9))
- fix(release): write release notes from the commits in that release ([53dcd7706097](https://github.com/BTCDecoded/blvm/commit/53dcd77060978af6838ec5caa532b43d5cd1d8f0))
- fix(blvm): bump curve25519-dalek to 5.1.0 ([d04e2c2f8cb8](https://github.com/BTCDecoded/blvm/commit/d04e2c2f8cb8e74fd613742f2305aee1a073feb2))
- fix(blvm): bump rustix to 1.1.6 ([04d5dcb6306d](https://github.com/BTCDecoded/blvm/commit/04d5dcb6306d50f6379db2e46a30801f33b591c2))
- fix(release): use Unreleased notes when the tag does not exist yet ([bc10fa2d54db](https://github.com/BTCDecoded/blvm/commit/bc10fa2d54db3e60b14184ca283234fa58c9ed48))

### Internal

- docs: record the 0.3.0-beta.9 release notes ([baeac633346a](https://github.com/BTCDecoded/blvm/commit/baeac633346ad9ff55b80ab7b8a55ebe0157d18c))
- chore(blvm): lock the release candidate to the current crates ([b43e51807106](https://github.com/BTCDecoded/blvm/commit/b43e518071060c379a5bd15eebde921f53d15d29))
- Mainnet IBD example: restore incremental_prune_during_ibd = true ([de0bf73b7fd8](https://github.com/BTCDecoded/blvm/commit/de0bf73b7fd87fb0522786002eda69600984cd2d))
- test(blvm): compile the config tests without dead helpers ([af181264930a](https://github.com/BTCDecoded/blvm/commit/af181264930a50b542b73cf37852b861b1da65c8))
- chore(blvm): lock the 0.3.0-rc.1 crate set ([2b0c6c9cbb2c](https://github.com/BTCDecoded/blvm/commit/2b0c6c9cbb2ca8f9f500aea947de35048144d13b))
- docs(blvm): pin the 0.3.0-rc.1 release manifest ([973dbd6a89b3](https://github.com/BTCDecoded/blvm/commit/973dbd6a89b3eff89f7ff022b2ee7072f50b44e8))
- ci(blvm): publish the full install set on pre-releases ([2c551e53eafc](https://github.com/BTCDecoded/blvm/commit/2c551e53eafc98b3de138921c763509154632c84))
- ci(blvm): keep the release going when only the SDK rebuild differs ([ecdfd6788edd](https://github.com/BTCDecoded/blvm/commit/ecdfd6788edde83ca727f904044dfe3716250eda))
- ci(blvm): do not drop install packages when the extra test suite fails ([74670fffb502](https://github.com/BTCDecoded/blvm/commit/74670fffb5020c990c959969d5b6b7fe4941b796))

## [0.3.0-beta.9] - 2026-11-24

Previous tag: v0.3.0-beta.8
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.106
- `blvm-consensus` 0.1.86
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.28
- `blvm-primitives` 0.1.39
- `blvm-secp256k1` 0.1.19

### Checksums

```
82813df890f34d709a2f611d31d779c9f96e804b2fdc5867d855c527ce200ada  blvm-0.3.0-beta.9-linux-x86_64
180e6b34de643b0dde69762c110cb048b7d2f8026b0dcc2ddab0f5ed845650f4  blvm-0.3.0-beta.9-linux-aarch64
cc7124c25eb24cf55f0de88a227264c6a0a2345af3f5edb2966b77c3deef6b53  blvm-0.3.0-beta.9-windows-x86_64.exe
de8a1267ed4094861014ed88fb285a6094a1fe42a6c025481f07530ede8e3ba7  blvm-minimal-0.3.0-beta.9-linux-x86_64
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs: record the 0.3.0-beta.8 release notes ([c065cc0a7c7b](https://github.com/BTCDecoded/blvm/commit/c065cc0a7c7bcb2d7d7321f3a00a6b3605515f5f))
- chore: lock blvm-sdk 0.1.28 ([817ae6ff7483](https://github.com/BTCDecoded/blvm/commit/817ae6ff74831a7409376ea8c8d6acf1e8a60e68))
- docs: manifest and checksums for 0.3.0-beta.9 ([e521c718eed2](https://github.com/BTCDecoded/blvm/commit/e521c718eed2f8c06853262d3c0953e275774a99))

## [0.3.0-beta.8] - 2026-11-22

Previous tag: v0.3.0-beta.7
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.106
- `blvm-consensus` 0.1.86
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.27
- `blvm-primitives` 0.1.39
- `blvm-secp256k1` 0.1.19

### Checksums

```
82813df890f34d709a2f611d31d779c9f96e804b2fdc5867d855c527ce200ada  blvm-0.3.0-beta.8-linux-x86_64
180e6b34de643b0dde69762c110cb048b7d2f8026b0dcc2ddab0f5ed845650f4  blvm-0.3.0-beta.8-linux-aarch64
8d7c14545a353348f3b66ea679cd646a7afac6f418db306ef9fb3ade2425350b  blvm-0.3.0-beta.8-windows-x86_64.exe
de8a1267ed4094861014ed88fb285a6094a1fe42a6c025481f07530ede8e3ba7  blvm-minimal-0.3.0-beta.8-linux-x86_64
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs: record the 0.3.0-beta.7 release notes ([8cb6053fccbf](https://github.com/BTCDecoded/blvm/commit/8cb6053fccbf2eb2575d5d30cc31be8852879f38))
- docs: set the sample ZMQ config to one endpoint ([76c491b1b4d4](https://github.com/BTCDecoded/blvm/commit/76c491b1b4d49fa3fef2957adef32fd5d0c5f5d2))
- chore: lock blvm-node 0.1.106 ([b112f3a4f571](https://github.com/BTCDecoded/blvm/commit/b112f3a4f571af11e6362f74ddc462d91aa7254d))
- docs: manifest and checksums for 0.3.0-beta.8 ([e10532d499db](https://github.com/BTCDecoded/blvm/commit/e10532d499dbcf10a843ab5defb6e930c3655506))

## [0.3.0-beta.7] - 2026-11-22

Previous tag: v0.3.0-beta.6
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.105
- `blvm-consensus` 0.1.86
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.27
- `blvm-primitives` 0.1.39
- `blvm-secp256k1` 0.1.19

### Checksums

```
1c436c09589e6a5a3f9e3b76b7968787c12d3350ca47c974d7681d7a925b7ad6  blvm-0.3.0-beta.7-linux-x86_64
133b37b9f05e7b5fc40f76666919beecea564c92ad9ebb90bbe8b9da1bd6ee74  blvm-0.3.0-beta.7-linux-aarch64
4b8f4dab1ccc06b2d8178897a07e15254f6e86aa4ab3b4fd5fe5ec8b44839b5c  blvm-0.3.0-beta.7-windows-x86_64.exe
c081c32a02c9d03db23333bb47c6c5ce2c5b0ebc36dcb54204f34a263f3621d7  blvm-minimal-0.3.0-beta.7-linux-x86_64
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs: record the 0.3.0-beta.6 release notes ([ae11f324899e](https://github.com/BTCDecoded/blvm/commit/ae11f324899e7c327762c114466fe8cd99c461e3))
- chore(release): standardize GUI pinentry signing for ceremonies ([80192fc6ab5a](https://github.com/BTCDecoded/blvm/commit/80192fc6ab5ae845bc2f8492b430ec23de5352d2))
- chore: lock blvm-node 0.1.105 ([2111cec4fb1e](https://github.com/BTCDecoded/blvm/commit/2111cec4fb1ee80b1b04c61d6dd5e3ac94efb13f))
- docs: manifest and checksums for 0.3.0-beta.7 ([2337448a471c](https://github.com/BTCDecoded/blvm/commit/2337448a471c57caadda4bbd1e08ac0364b8c1ee))

## [0.3.0-beta.6] - 2026-11-21

Previous tag: v0.3.0-beta.5
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.104
- `blvm-consensus` 0.1.86
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.27
- `blvm-primitives` 0.1.39
- `blvm-secp256k1` 0.1.19

### Checksums

```
bacd3ccd4fd5f8f4bb86c00decd10fddee668f7124ca5dd17a46c73a08e5c5cf  blvm-0.3.0-beta.6-linux-x86_64
c608e8b62984d31d27cb38300fd12eac6c71133e1e85eb0c8bf512ff9c4cf580  blvm-0.3.0-beta.6-linux-aarch64
166ee503433be67adef25c1c0083e66ac0f708f45b349701e9bf8a015b5291e8  blvm-0.3.0-beta.6-windows-x86_64.exe
884ff90d42bc54311cd1dc549949e34449ff1d697f043ccdd5b68c7f0ae2d02a  blvm-minimal-0.3.0-beta.6-linux-x86_64
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs: record the 0.3.0-beta.5 release notes ([2222b6f930f1](https://github.com/BTCDecoded/blvm/commit/2222b6f930f1fd50656d79c1e4b5dd31c1aee61f))
- chore: lock blvm-node 0.1.104 and blvm-primitives 0.1.39 ([87790ed51726](https://github.com/BTCDecoded/blvm/commit/87790ed51726295a8daad4b5371174d4916dddfe))
- docs: manifest and checksums for 0.3.0-beta.6 ([992c3437b465](https://github.com/BTCDecoded/blvm/commit/992c3437b465626e7c27fe638a381358caa2ed9e))

## [0.3.0-beta.5] - 2026-11-20

Previous tag: v0.3.0-beta.4
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.103
- `blvm-consensus` 0.1.86
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.27
- `blvm-primitives` 0.1.38
- `blvm-secp256k1` 0.1.19

### Checksums

```
7012c3cd9d45e7f64a3840222d0e2c8f071a26736af411e1d5c893ab273b9180  blvm-0.3.0-beta.5-linux-x86_64
569adb3f43f7fe31b6aae51b52601d4867959c84bd5d2fece2981ff1f50f5cb2  blvm-0.3.0-beta.5-linux-aarch64
6484e50a6f1865e9f4c60b6ee1df28ade5f9888c32ecbd1d4c339adf4c4e55c9  blvm-0.3.0-beta.5-windows-x86_64.exe
3732b689366599abae050fb23d586e20493b5fc14c9e43d65d795ef2017bdfc1  blvm-minimal-0.3.0-beta.5-linux-x86_64
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs: record the 0.3.0-beta.4 release notes ([28def0c1294b](https://github.com/BTCDecoded/blvm/commit/28def0c1294b485bd1efaee17a91a8cfe95b759e))
- chore: lock blvm-consensus 0.1.86 and blvm-node 0.1.103 ([f043b00560da](https://github.com/BTCDecoded/blvm/commit/f043b00560dad4b56f5fbe3c1c0e307150510a63))
- docs: manifest and checksums for 0.3.0-beta.5 ([6d3368be3952](https://github.com/BTCDecoded/blvm/commit/6d3368be3952440fd718ef55ec6844b95025ccce))

## [0.3.0-beta.4] - 2026-11-19

Previous tag: v0.3.0-beta.3
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.102
- `blvm-consensus` 0.1.85
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.27
- `blvm-primitives` 0.1.38
- `blvm-secp256k1` 0.1.19

### Checksums

```
3ee81cf4d2da687fc898249423579e81c022c318f5fc753330b40f9cf80ce55f  blvm-0.3.0-beta.4-linux-x86_64
60ab4f6bdd996d6214295ffeb13d8f92ed017143e1be3074ee9b3a079f848a58  blvm-0.3.0-beta.4-linux-aarch64
5030bbd2aa3bb34dabede157d1c81d00fea665fb77ce96e5b37ab9d7c0dfd361  blvm-0.3.0-beta.4-windows-x86_64.exe
ac65445f713ea28173d15e5434e2c5ded48b7e87a9b02281992c3477fa8edd19  blvm-minimal-0.3.0-beta.4-linux-x86_64
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs: record the 0.3.0-beta.3 release notes ([7e721ea9778e](https://github.com/BTCDecoded/blvm/commit/7e721ea9778e77e47ddaacf8af9842e8449d8c7c))
- ci: pin cargo-deny and cargo-semver-checks to Rust 1.91 ([5648313932b2](https://github.com/BTCDecoded/blvm/commit/5648313932b2a78dfcca95d5b46e810f5302c5d8))
- ci: run the pinned supply-chain check ([b6c2727f5971](https://github.com/BTCDecoded/blvm/commit/b6c2727f59716cec6c634b045c86cadfe3e23e02))
- ci: exercise the pinned supply-chain workflow ([f32a5b72a469](https://github.com/BTCDecoded/blvm/commit/f32a5b72a4698bbdca2b76ad01798f65aba37a57))
- chore: lock blvm-consensus 0.1.85 ([66cb5b7c6611](https://github.com/BTCDecoded/blvm/commit/66cb5b7c66116610e53e158982f1decf16497669))
- docs: manifest and checksums for 0.3.0-beta.4 ([90f484994186](https://github.com/BTCDecoded/blvm/commit/90f4849941861ccd9fb1bb6a89f7e364d4dc3a39))

## [0.3.0-beta.3] - 2026-11-19

Previous tag: v0.3.0-beta.2
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.102
- `blvm-consensus` 0.1.84
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.27
- `blvm-primitives` 0.1.38
- `blvm-secp256k1` 0.1.19

### Checksums

```
303e0d1d2a546d58939d919881a9420d87c6b52fb218b0a484cf6c5eaef767b6  blvm-0.3.0-beta.3-linux-x86_64
c448e7a8f9cd8f26493e66496af956a815fc2a67a906c641faccc1a4f537b9a9  blvm-0.3.0-beta.3-linux-aarch64
d77024c2e8ec539b623995cd9e7ec26348a0e49a39107bc10a028676e00e746c  blvm-0.3.0-beta.3-windows-x86_64.exe
5fec9c3a98fdea999d25f812eec757f4e0d1c53f228023a88154ece89bae8751  blvm-minimal-0.3.0-beta.3-linux-x86_64
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs: record the 0.3.0-beta.2 release notes ([4c5ae8892f7c](https://github.com/BTCDecoded/blvm/commit/4c5ae8892f7c47aa9d7bdf8c111667c202845801))
- chore: lock blvm-node 0.1.102 and blvm-sdk 0.1.27 ([8975c19cc14d](https://github.com/BTCDecoded/blvm/commit/8975c19cc14dbb640fa0b992e03ad38d243aff7e))
- docs: manifest and checksums for 0.3.0-beta.3 ([39971abda5e8](https://github.com/BTCDecoded/blvm/commit/39971abda5e89169e24ddb4025582be5069b22c9))

## [0.3.0-beta.2] - 2026-11-19

Previous tag: v0.3.0-beta.1
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.101
- `blvm-consensus` 0.1.84
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.26
- `blvm-primitives` 0.1.38
- `blvm-secp256k1` 0.1.19

### Checksums

```
50701d3ecbb5d68a59805f45cd2074587dff4bb2f8f9091d638e8f1b56ceffc2  blvm-0.3.0-beta.2-linux-x86_64
b481beec669556b0e388afd345fc6ee9fc4e3b22bf5cd5fb2fe0b89b294d0d2e  blvm-0.3.0-beta.2-linux-aarch64
5d7233067a746fe0c73340a7106e2823cf078af5720edfae1cac1f4ca11d17d4  blvm-0.3.0-beta.2-windows-x86_64.exe
53ef31b178efe40939bd1d3aaacbf129c4d1612da8a28869a77fa6d39adf85be  blvm-minimal-0.3.0-beta.2-linux-x86_64
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- None in this range.

### Internal

- docs: record the 0.3.0-beta.1 release notes ([4e3fe5746c8d](https://github.com/BTCDecoded/blvm/commit/4e3fe5746c8d2e20eb305e95f42566f54428e963))
- chore: lock blvm-node 0.1.101 ([003e217f326c](https://github.com/BTCDecoded/blvm/commit/003e217f326cea6e81e36717a784d341cb10ac05))
- docs: manifest and checksums for 0.3.0-beta.2 ([aafe5b594670](https://github.com/BTCDecoded/blvm/commit/aafe5b594670bb3f26f84447f5fd39ec2cd28f77))

## [0.3.0-beta.1] - 2026-11-18

Previous tag: v0.2.0-beta.2
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.100
- `blvm-consensus` 0.1.84
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.26
- `blvm-primitives` 0.1.38
- `blvm-secp256k1` 0.1.19

### Checksums

```
b0036e89fb3438cd58d9ff85a26a264426ead46b780c6f5e6b931d48e6754f3d  blvm-minimal
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- fix(blvm): ship a disabled systemd unit with the packages ([9b3aa4fe322f](https://github.com/BTCDecoded/blvm/commit/9b3aa4fe322fff70a21e7c2f71ada13d1744fd3b))
- fix(blvm): document the single prune window and accept transport aliases ([9be7c4086cbd](https://github.com/BTCDecoded/blvm/commit/9be7c4086cbdee5d94db401fe72a4239941875ee))
- fix(blvm): notify from the release lock and pack the unit everywhere ([d817cf12c527](https://github.com/BTCDecoded/blvm/commit/d817cf12c52744b9eea8e493fb22bcfdd1618cda))

### Internal

- docs: record the 0.2.0-beta.2 release notes ([af7898b40fd6](https://github.com/BTCDecoded/blvm/commit/af7898b40fd6d3f4ce20751c88d82f8da497df2b))
- docs(registry): describe blvm-governance as an optional webhook ([6f8a8abd1187](https://github.com/BTCDecoded/blvm/commit/6f8a8abd11876951034836599079a543d76d87ba))
- docs(blvm): describe the disabled unit and the image data directory ([2e60767877b8](https://github.com/BTCDecoded/blvm/commit/2e60767877b8c07ec47b6d579bb5603415799a2f))
- style(blvm): drop the blank lines rustfmt rejects ([564219603485](https://github.com/BTCDecoded/blvm/commit/564219603485e971633fed89f86a59e2fa3ccdfc))
- docs(blvm): say the arm64 deb is the binary only ([2879b667a551](https://github.com/BTCDecoded/blvm/commit/2879b667a551a1de9b096306f3b0208e126b56da))
- chore(blvm): lock blvm-node 0.1.100 ([bf06ac407f88](https://github.com/BTCDecoded/blvm/commit/bf06ac407f88d90c2359e6aaafb298c238ca0d8f))
- docs: record the 0.3.0-beta.1 manifest and minimal checksum ([65f5d39bdd56](https://github.com/BTCDecoded/blvm/commit/65f5d39bdd5692aaa2ffa7d250347dea3cd3eeec))

## [0.2.0-beta.2] - 2026-11-17

Previous tag: v0.2.0-beta.1
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.98
- `blvm-consensus` 0.1.84
- `blvm-protocol` 0.1.55
- `blvm-sdk` 0.1.26
- `blvm-primitives` 0.1.38
- `blvm-secp256k1` 0.1.19

### Checksums

```
b7e406e5518763923d1619c581bd8f3ee769a828636786666126f352f81cb6cf  blvm-minimal
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- fix(blvm): pin quinn-proto 0.11.19 on main ([9b93aad6b612](https://github.com/BTCDecoded/blvm/commit/9b93aad6b61268df771ef9390bcf6a2efbd81b39))
- fix(blvm): clear the main clippy, config, and libz-sys failures ([2e4b35e4a92d](https://github.com/BTCDecoded/blvm/commit/2e4b35e4a92dc53e17244b2424c84514adac8e8e))

### Internal

- docs: name the supported beta line ([296d0a8b003f](https://github.com/BTCDecoded/blvm/commit/296d0a8b003f266406f6d2c7a8d39dc82c1a782f))
- docs: accumulate release notes from the previous tag ([0961e6133227](https://github.com/BTCDecoded/blvm/commit/0961e6133227232805417be44e2bc19fa010b326))
- ci: check published release notes and refuse a crate tag ([c9bb0d9cc210](https://github.com/BTCDecoded/blvm/commit/c9bb0d9cc210ff2e15bbd4408536e1b95c21cb09))
- chore(blvm): lock the published crate stack [skip_release] [skip_docker] ([01058e519f34](https://github.com/BTCDecoded/blvm/commit/01058e519f342ef53d0e605a68a8e291dd8d95e9))
- docs: sign the 0.2.0-beta.2 minimal binary ([929bef3a72bb](https://github.com/BTCDecoded/blvm/commit/929bef3a72bba3c83329ec0ec562dab595f6664c))

## [0.2.0-beta.1] - 2026-11-15

Previous tag: v0.1.81
DIFFERENTIAL_RECORD_ID: pending

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.1.96
- `blvm-consensus` 0.1.83
- `blvm-protocol` 0.1.54
- `blvm-sdk` 0.1.25
- `blvm-primitives` 0.1.37
- `blvm-secp256k1` 0.1.19

### Checksums

```
ad08cc94670ea42013612f1133d4a0e42c894930281a082a7243a70fa5e06fa1  blvm-minimal
```

### Consensus

- None in this range.

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- feat(blvm): keep assume-valid off the minimal profile ([a690958711eb](https://github.com/BTCDecoded/blvm/commit/a690958711eb07c9b48a627dabb13684bb57ea2a))
- feat(blvm): ship blvm-minimal in the release ([4755275919d3](https://github.com/BTCDecoded/blvm/commit/4755275919d30256836b09d9e5c96437237d1327))

### Fixes

- fix(blvm): do not report artifact parity before the RPC comparison ([d97e18f6295b](https://github.com/BTCDecoded/blvm/commit/d97e18f6295b0f27721904cc4295c0bb6a12f3f0))
- fix(blvm): compare getblockcount across the three release artifacts ([98d2ed5d8f3c](https://github.com/BTCDecoded/blvm/commit/98d2ed5d8f3c9aa320b36361bd763b5e7a5b853c))
- fix(blvm): copy advisory ids into the beta release notes ([790dd7dc6d2d](https://github.com/BTCDecoded/blvm/commit/790dd7dc6d2d2301b27d03315795c6e3153ae2a8))
- fix(blvm): keep the release checks with the published release ([f4c35587bf2f](https://github.com/BTCDecoded/blvm/commit/f4c35587bf2f2f0a7d5f023345cf1cba078a0a7d))
- fix(blvm): start from the local profile and list the catalog ([d5f19145b2df](https://github.com/BTCDecoded/blvm/commit/d5f19145b2df4379e06eaad5436c46b6c8c766b3))
- fix(blvm): lock the node that publishes minimal ([5a4498bae220](https://github.com/BTCDecoded/blvm/commit/5a4498bae2209d2de32c99d274c5c07e1340d3ad))

### Internal

- build(blvm): add the minimal feature set ([cc95e06fa89a](https://github.com/BTCDecoded/blvm/commit/cc95e06fa89a8cb5095c96b2272278202beb2b8e))
- ci(blvm): check commits, advisories, and the release dry run ([bee45213d6a7](https://github.com/BTCDecoded/blvm/commit/bee45213d6a77ce46e8c870358657f73a02cd19b))
- chore(blvm): bring the release scripts up to the beta tools ([37d5ea39c661](https://github.com/BTCDecoded/blvm/commit/37d5ea39c661c8ff3f4385c602cf86fa6311d34b))
- docs(blvm): add the reporting policy and the 0.2.0-beta.1 dry run ([9b323797a3e1](https://github.com/BTCDecoded/blvm/commit/9b323797a3e14a5c482b34db8618d80aed30d923))
- docs(blvm): record the minimal-build audit surface ([2818a21d71b0](https://github.com/BTCDecoded/blvm/commit/2818a21d71b051d7bfc377cba1b8b0a02297d3bd))
- docs(blvm): list the compact-filter crash in the dry-run notes ([5119d920715e](https://github.com/BTCDecoded/blvm/commit/5119d920715e63cfd90ef3d9a89eee7f96fb4a89))
- docs(blvm): list the module-boundary advisories in the dry-run notes ([d273e06d3aff](https://github.com/BTCDecoded/blvm/commit/d273e06d3aff8dd5dfa830179a0789348eaa389b))
- ci(blvm): pack one minimal archive per platform ([5f5b400d308f](https://github.com/BTCDecoded/blvm/commit/5f5b400d308f1768fa7d832b06030aa4f3739e31))
- ci(blvm): build the minimal archives only for the final release ([3664c3877599](https://github.com/BTCDecoded/blvm/commit/3664c38775990548282d3b36cc4fa225db02994f))
- chore: drop the retired script-history module from the registry ([dd014d62ee8b](https://github.com/BTCDecoded/blvm/commit/dd014d62ee8bc71f8331f5d5f973136fec8e5921))
- ci(blvm): accept cargo-deny 0.20 advisory fields ([c3ece33a179d](https://github.com/BTCDecoded/blvm/commit/c3ece33a179d6f6fa102e2e272647d0a91c62338))
- docs: publish the signed advisory record ([e065d801988b](https://github.com/BTCDecoded/blvm/commit/e065d801988b17420603c7970bf2bdb594622631))
- docs: sign the 0.2.0-beta.1 checksums ([274beb3919ad](https://github.com/BTCDecoded/blvm/commit/274beb3919addab5d0b79215ccc1ec578bc98036))
- docs: keep the beta checksum file with its signature ([14bf908e0892](https://github.com/BTCDecoded/blvm/commit/14bf908e08921aeafd256510e9f63235062bc814))
