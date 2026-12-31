# BLVM release notes

Each section is the commits since the previous tag, the linked crate commits between the versions locked at those tags, the linked crate versions from `Cargo.lock`, and checksums when the tag has them. Unreleased is rewritten from commits after the latest tag. A published section is left as it was.

## [Unreleased]

Previous tag: v0.3.0-rc.17
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.4.15
- `blvm-consensus` 0.1.118
- `blvm-protocol` 0.1.77
- `blvm-sdk` 0.1.39
- `blvm-primitives` 0.1.54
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

- None in this range.

## [0.3.0-rc.17] - 2027-01-01

Previous tag: v0.3.0-rc.16
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.4.15
- `blvm-consensus` 0.1.118
- `blvm-protocol` 0.1.77
- `blvm-sdk` 0.1.39
- `blvm-primitives` 0.1.54
- `blvm-secp256k1` 0.1.26

### Checksums

- No checksum file at this revision.

### Consensus

- blvm-consensus: Bump version to 0.1.111 for release [skip ci] ([9727b686b5d5](https://github.com/BTCDecoded/blvm-consensus/commit/9727b686b5d58f7a33ded7c871a1c93645f458de))
- blvm-consensus: Bump version to 0.1.112 for release [skip ci] ([3b015c5b269f](https://github.com/BTCDecoded/blvm-consensus/commit/3b015c5b269f153d8a263a5a149ce809e3bd0268))
- blvm-consensus: feat(block): add strict connect context and BIP30 lookup ([a2d31c37beed](https://github.com/BTCDecoded/blvm-consensus/commit/a2d31c37beed2835468bbee2cb243b8adf425571))
- blvm-consensus: feat(block): report strict lookup misses as ContextUnavailable ([b72031a1e7a6](https://github.com/BTCDecoded/blvm-consensus/commit/b72031a1e7a6d022421e7d20ac9a2b53efc0f622))
- blvm-consensus: Bump version to 0.1.113 for release [skip ci] ([19c8c486bd92](https://github.com/BTCDecoded/blvm-consensus/commit/19c8c486bd925b33eaceb3bfaac5cb1cc7e2cba0))
- blvm-consensus: fix(script): charge Hashstone leaf 0xc2 SHRINCS at 250 and 1000 ([da64425b1702](https://github.com/BTCDecoded/blvm-consensus/commit/da64425b17022d0a6f75b1cafea4dc0bb4976ffd))
- blvm-consensus: Bump version to 0.1.114 for release [skip ci] ([c5042d2d76ec](https://github.com/BTCDecoded/blvm-consensus/commit/c5042d2d76eca423b602717d95d58c97026dbf54))
- blvm-consensus: feat(bip119): add exact bare CTV script helpers ([9ff78784ef7c](https://github.com/BTCDecoded/blvm-consensus/commit/9ff78784ef7c91f7262cf1a82dcd94416a6bb47a))
- blvm-consensus: Bump version to 0.1.115 for release [skip ci] ([233c64343137](https://github.com/BTCDecoded/blvm-consensus/commit/233c64343137d0aa9fde655e0922c818799d8837))
- blvm-consensus: perf(script): share large stack elements and memoize hashes ([321b851fe2ca](https://github.com/BTCDecoded/blvm-consensus/commit/321b851fe2caabfd68c0f78f053561b551e354ea))
- blvm-consensus: Bump version to 0.1.116 for release [skip ci] ([6f8d33c9969e](https://github.com/BTCDecoded/blvm-consensus/commit/6f8d33c9969e4161c046f9320ff671f6e4f80581))
- blvm-consensus: feat(block): export validate_block_header ([91943944aa53](https://github.com/BTCDecoded/blvm-consensus/commit/91943944aa53b698806223a6618679829366b9af))
- blvm-consensus: Bump version to 0.1.117 for release [skip ci] ([d09b11d144f9](https://github.com/BTCDecoded/blvm-consensus/commit/d09b11d144f957677f53a5deecd1a20af9c60b3b))
- blvm-consensus: fix(audit): drop stale cargo-audit ignores ([56810e0e884e](https://github.com/BTCDecoded/blvm-consensus/commit/56810e0e884e9d7ce472f00e8dbec2343053b915))
- blvm-consensus: Bump version to 0.1.118 for release [skip ci] ([23c938fb2e77](https://github.com/BTCDecoded/blvm-consensus/commit/23c938fb2e771f03abff9074620384f1e3a68d8d))

### Breaking changes

- None in this range.

### Security

- None in this range.

### Features

- blvm-node: feat(module): expose CTV payment context and bare CTV relay ([c79b7a31506e](https://github.com/BTCDecoded/blvm-node/commit/c79b7a31506e2de3526dc912f406013d047b34e8))
- blvm-protocol: feat(protocol): add strict validate and connect method ([3f7c7ca262c0](https://github.com/BTCDecoded/blvm-protocol/commit/3f7c7ca262c065df6efe71ddc94d94b5701ab0bb))
- blvm-protocol: feat(payment): append funding outpoint to PaymentProofMessage ([8dc65c8f1a9a](https://github.com/BTCDecoded/blvm-protocol/commit/8dc65c8f1a9a3a5234ab3d4f4ba05a07dee8f69c))
- blvm-protocol: feat(protocol): add strict connect helper that returns undo ([1f37f410c62e](https://github.com/BTCDecoded/blvm-protocol/commit/1f37f410c62e9ff6699b4680b743f871892e99d2))
- blvm-protocol: feat(connect): add undo helper that carries bip34_hash_matches ([055cb13da44c](https://github.com/BTCDecoded/blvm-protocol/commit/055cb13da44c7b7a53231d886b1ed209b0f36304))
- blvm-primitives: feat(error): add ContextUnavailable variant ([5f2ef660753f](https://github.com/BTCDecoded/blvm-primitives/commit/5f2ef660753fb9180905a1aa423b35667dd026cf))

### Fixes

- fix(blvm): close config write races and record advisory corrections ([0b0d0fca0be7](https://github.com/BTCDecoded/blvm/commit/0b0d0fca0be76854a193707538ddbf5208692fe7))
- fix(release): drop unused tracing-subscriber from the minimal allowlist ([30ce53275d21](https://github.com/BTCDecoded/blvm/commit/30ce53275d21aa29682763affa40b5962f9af168))
- blvm-node: fix(ibd): keep the mutable UTXO tip out of age merges ([cd71fedb7e0d](https://github.com/BTCDecoded/blvm-node/commit/cd71fedb7e0d21bb61d6992251e11085f5b8473e))
- blvm-node: fix(node): persist BIP157 filters in the coverage suite ([27fb7a98da50](https://github.com/BTCDecoded/blvm-node/commit/27fb7a98da50ca5a602ac97a5b77da932acf63c8))
- blvm-node: fix(node): enforce BIP30 on disk reorgs ([2ff70f29becc](https://github.com/BTCDecoded/blvm-node/commit/2ff70f29becc563b60d467c492dbdf2e583d59d8))
- blvm-node: fix(node): gate pre-handshake P2P and isolate AssumeUTXO background IBD ([c4bf40acf36e](https://github.com/BTCDecoded/blvm-node/commit/c4bf40acf36e7b873142954f765c248120bd64f8))
- blvm-node: fix(node): bound UTXO serving, header clocks, and getdata ([aecafe42e036](https://github.com/BTCDecoded/blvm-node/commit/aecafe42e036eeb6e26185ceb387ff92434cb688))
- blvm-node: fix(node): serve UTXO proofs without new NetworkMessage variants ([bdca0c595237](https://github.com/BTCDecoded/blvm-node/commit/bdca0c5952377ea7faab08b37f68cf0f2c61f3b8))
- blvm-node: fix(node): resume the IBD MuHash fold from the sealed commit ([580ac1a7eefa](https://github.com/BTCDecoded/blvm-node/commit/580ac1a7eefa34dae80efa59f28537f4a84e8e24))
- blvm-node: fix(node): bound serve-path work for inv, getdata, and getblocks ([f6ff01907f3b](https://github.com/BTCDecoded/blvm-node/commit/f6ff01907f3b5de797de3f56ced7f6bc135a489a))
- blvm-node: fix(node): persist compact filter index, wire invalidateblock, and harden package/mining RPCs ([2b1684ba03ec](https://github.com/BTCDecoded/blvm-node/commit/2b1684ba03ecb0d056af5fe0bec1368930423aa5))
- blvm-node: fix(node): unindex invalidated blocks, enforce bans, and align mempool RPCs ([e7865589abd4](https://github.com/BTCDecoded/blvm-node/commit/e7865589abd4112325c9d8fab1d608d5302fb75a))
- blvm-node: fix(node): close disconnected peers, verify undo repair, and enable compact relay ([0587b3b9735b](https://github.com/BTCDecoded/blvm-node/commit/0587b3b9735b69cd7bce563fac86c1f798cabe9c))
- blvm-node: fix(node): close gaps in disconnect, undo repair, and compact relay ([8cbfc3123dcf](https://github.com/BTCDecoded/blvm-node/commit/8cbfc3123dcfaa401466731a4c47fc77ce519c77))
- blvm-node: fix(node): speed up compact recovery, free Iroh slots, and fix export sharding ([9d4e81ae739a](https://github.com/BTCDecoded/blvm-node/commit/9d4e81ae739a5c451515da64ef451aa0452285a5))
- blvm-node: fix(node): supply relative-lock times in validate_block_with_context ([b833a3d653f7](https://github.com/BTCDecoded/blvm-node/commit/b833a3d653f767d3a4d7d7a15785fa0ea18d5287))
- blvm-node: fix(node): repair module RPC forwarding and speed up reconsiderblock ([211e9c87cd4b](https://github.com/BTCDecoded/blvm-node/commit/211e9c87cd4b90e303ba3503f75166a543486340))
- blvm-node: fix(node): handle unavailable validation context as a local failure ([a6579e6e0bc2](https://github.com/BTCDecoded/blvm-node/commit/a6579e6e0bc20a593600aac3729524be31c820b3))
- blvm-node: fix(node): close gaps in module RPC, reconsiderblock, and package relay ([4bcfe55cc23d](https://github.com/BTCDecoded/blvm-node/commit/4bcfe55cc23d0beb2490df78b5e583544117a8b1))
- blvm-node: fix(node): close remaining hunt 16 implementation gaps ([8fb92f082914](https://github.com/BTCDecoded/blvm-node/commit/8fb92f08291420e2a0a755f3a9240dde50e771d1))
- blvm-node: fix(node): close hunt 17 module, mempool, RPC, and serve-path gaps ([ee4440eb2441](https://github.com/BTCDecoded/blvm-node/commit/ee4440eb2441c02ccd4a26d5c973fbb3197103dd))
- blvm-node: fix(node): keep the message-id table cap off the public ReplayError enum ([654463bba1d5](https://github.com/BTCDecoded/blvm-node/commit/654463bba1d506bd9a16c643b856ba63bd21c339))
- blvm-node: fix(mempool): drop the pool lock before prevout weight lookup ([622291a7cdd1](https://github.com/BTCDecoded/blvm-node/commit/622291a7cdd162706c2e480ea9919f5d46362b93))
- blvm-node: fix(module): keep CTV payment reads on the published 0.4 IPC surface ([7feb8e856193](https://github.com/BTCDecoded/blvm-node/commit/7feb8e856193578a7a917e8a3523db7cd273c6c3))
- blvm-node: fix(node): bound hosted streams and close the QA serve-path gaps ([2bd8a47f6e8c](https://github.com/BTCDecoded/blvm-node/commit/2bd8a47f6e8cab8ae33155d2792bfd9f702fba14))
- blvm-protocol: fix(protocol): reject malformed P2P, payment, and UTXO-sync inputs ([90afe3b41b23](https://github.com/BTCDecoded/blvm-protocol/commit/90afe3b41b236b5532682cf0b90c7d690da9d0f6))
- blvm-sdk: fix(sdk): drop unused mut after node IPC start takes &self ([e68d478307b7](https://github.com/BTCDecoded/blvm-sdk/commit/e68d478307b72143138d9e9b0025d7ffad504146))
- blvm-sdk: fix(sdk): close install, wasm, psbt, and CLI correctness bugs ([2ab6a50b85df](https://github.com/BTCDecoded/blvm-sdk/commit/2ab6a50b85df9f2312a1e73fe6ca56c0de892dba))
- blvm-sdk: fix(sdk): keep one-argument event dispatch and clear stale audit ignores ([59ad1715b81d](https://github.com/BTCDecoded/blvm-sdk/commit/59ad1715b81d6a0093c0df3beff7b2cdba8f9aaf))
- blvm-primitives: fix(serialization): reject trailing bytes after a wire block ([2cb9b86e858e](https://github.com/BTCDecoded/blvm-primitives/commit/2cb9b86e858eb14e237db7a51633a3ba15715ab9))
- blvm-primitives: fix(crypto): drop leftover SHA debug prints ([679f85cc63f4](https://github.com/BTCDecoded/blvm-primitives/commit/679f85cc63f418e80a1aa3c4aa415add5175af85))

### Internal

- ci(release): pin Cargo.lock to node 0.4.15, sdk 0.1.39, and current linked crates ([a62fe7f7544e](https://github.com/BTCDecoded/blvm/commit/a62fe7f7544e30ad254717951d7cb9030f75548d))
- docs(release): record the rc.16 tag section and refresh unreleased notes ([5f0db27c40f9](https://github.com/BTCDecoded/blvm/commit/5f0db27c40f9e16817bbd1b11be23bc5038439d4))
- blvm-node: Bump version to 0.4.1 for release [skip ci] ([6114e2260922](https://github.com/BTCDecoded/blvm-node/commit/6114e2260922174497dd1bc29663dd6321f07ec1))
- blvm-node: Bump version to 0.4.2 for release [skip ci] ([83372c5aa02a](https://github.com/BTCDecoded/blvm-node/commit/83372c5aa02a04a2c59b80c1dbd9ae6b8256281d))
- blvm-node: Bump version to 0.4.3 for release [skip ci] ([9cf1c5bc4996](https://github.com/BTCDecoded/blvm-node/commit/9cf1c5bc4996b020c03c6ebf18301b7687bd5fbd))
- blvm-node: style(test): rustfmt IBD interrupt/resume tests ([26bb3a8fbc3d](https://github.com/BTCDecoded/blvm-node/commit/26bb3a8fbc3d52cb499a3c86fdf8912a6fcb5201))
- blvm-node: Bump version to 0.4.4 for release [skip ci] ([e9a132d74696](https://github.com/BTCDecoded/blvm-node/commit/e9a132d74696fca6efbdcdd87248b0997a359572))
- blvm-node: Bump version to 0.4.5 for release [skip ci] ([553260e7ed0f](https://github.com/BTCDecoded/blvm-node/commit/553260e7ed0f6b9ce6f054c3e2bf91e6688e1e5e))
- blvm-node: Bump version to 0.4.6 for release [skip ci] ([1fc15b637768](https://github.com/BTCDecoded/blvm-node/commit/1fc15b637768445e89e331aa51ccea2cac094b96))
- blvm-node: Bump version to 0.4.7 for release [skip ci] ([51134936904e](https://github.com/BTCDecoded/blvm-node/commit/51134936904edc90fd4b65eec00daf5a88408377))
- blvm-node: chore(deps): drop local unused patch entries from Cargo.lock ([6a73be2a6955](https://github.com/BTCDecoded/blvm-node/commit/6a73be2a69559ef37d2a4647cc1adb6839823d1b))
- blvm-node: Bump version to 0.4.8 for release [skip ci] ([798ce5bed143](https://github.com/BTCDecoded/blvm-node/commit/798ce5bed143c61b2edbe3c40dbd1d87c1aafae7))
- blvm-node: test(node): fix chain view deadlock and network magic race in lib tests ([b9fa62b89ff0](https://github.com/BTCDecoded/blvm-node/commit/b9fa62b89ff0318f98af349126c772025dfe18b7))
- blvm-node: Bump version to 0.4.9 for release [skip ci] ([3eab30aef3f2](https://github.com/BTCDecoded/blvm-node/commit/3eab30aef3f2afff7c2ff4f1b972efae55b5595b))
- blvm-node: Bump version to 0.4.10 for release [skip ci] ([ba0fcca85e88](https://github.com/BTCDecoded/blvm-node/commit/ba0fcca85e881e01f8439de684e6ac26def4333b))
- blvm-node: test(node): cover module RPC batches and IPv6 redirects end to end ([0900db6ab325](https://github.com/BTCDecoded/blvm-node/commit/0900db6ab3259947b9fb36cbd5b6751bef2fb2b7))
- blvm-node: test(node): cover remaining hunt 16 branches ([f1a3bc774656](https://github.com/BTCDecoded/blvm-node/commit/f1a3bc77465652d47ce50b08c6312da862a017c9))
- blvm-node: build(deps): update to published strict context crates ([38e8b2adf18b](https://github.com/BTCDecoded/blvm-node/commit/38e8b2adf18b005890bfe6a362f597b99c471928))
- blvm-node: Bump version to 0.4.11 for release [skip ci] ([3afa29b22024](https://github.com/BTCDecoded/blvm-node/commit/3afa29b220240a71714474ab5532171efa102dc9))
- blvm-node: ci: test optional ctv without enabling it by default ([681dadec5596](https://github.com/BTCDecoded/blvm-node/commit/681dadec55968fd62b9a351ba39c91be2c4a08dc))
- blvm-node: Bump version to 0.4.14 for release [skip ci] ([88151cc10ef0](https://github.com/BTCDecoded/blvm-node/commit/88151cc10ef0eb42ed546c98d7fe48f750cd7b5c))
- blvm-node: Bump version to 0.4.15 for release [skip ci] ([0cfc35be47bc](https://github.com/BTCDecoded/blvm-node/commit/0cfc35be47bccae0d326f196664815fd800a90bc))
- blvm-consensus: docs: record comment decisions and link the comments ([e2e236ef49b4](https://github.com/BTCDecoded/blvm-consensus/commit/e2e236ef49b44154ce7426373242065efc98725a))
- blvm-protocol: Bump version to 0.1.71 for release [skip ci] ([ef633cec4c74](https://github.com/BTCDecoded/blvm-protocol/commit/ef633cec4c74b39e5f9ef411476e85ee68cf137f))
- blvm-protocol: Bump version to 0.1.72 for release [skip ci] ([9ef1ab70ee15](https://github.com/BTCDecoded/blvm-protocol/commit/9ef1ab70ee15a0321f227de927337061b67e064b))
- blvm-protocol: Bump version to 0.1.73 for release [skip ci] ([c2480b62e425](https://github.com/BTCDecoded/blvm-protocol/commit/c2480b62e425c32b726910c5b2e73d47bc218695))
- blvm-protocol: Bump version to 0.1.74 for release [skip ci] ([a47044f85067](https://github.com/BTCDecoded/blvm-protocol/commit/a47044f85067cd10e04beedb54b237a5af1acf64))
- blvm-protocol: Bump version to 0.1.75 for release [skip ci] ([ecfe414cf08d](https://github.com/BTCDecoded/blvm-protocol/commit/ecfe414cf08dbe5b61a63d1b4a1563e1b61a9cc7))
- blvm-protocol: Bump version to 0.1.76 for release [skip ci] ([312f9d09fcb4](https://github.com/BTCDecoded/blvm-protocol/commit/312f9d09fcb44a35268269016aead50bbb03ccf5))
- blvm-protocol: docs: drop the stale iroh 0.95 serde comment ([ff69822b3405](https://github.com/BTCDecoded/blvm-protocol/commit/ff69822b3405b7cdf0ca78be9613135451d77590))
- blvm-protocol: Bump version to 0.1.77 for release [skip ci] ([00afd218e3b4](https://github.com/BTCDecoded/blvm-protocol/commit/00afd218e3b40acb08cbb199be5f54702bef2186))
- blvm-sdk: Bump version to 0.1.35 for release [skip ci] ([dee1ae6e22ea](https://github.com/BTCDecoded/blvm-sdk/commit/dee1ae6e22ea42fd065539d924ef932f1e9f54b0))
- blvm-sdk: docs: record comment decisions and link the comments ([93d80beeca9c](https://github.com/BTCDecoded/blvm-sdk/commit/93d80beeca9cdb8e40d07dff3d00bad5af0a0473))
- blvm-sdk: Bump version to 0.1.36 for release [skip ci] ([c63ec63da57e](https://github.com/BTCDecoded/blvm-sdk/commit/c63ec63da57efdab3f8a7e189bba2dddff008ddc))
- blvm-sdk: Bump version to 0.1.37 for release [skip ci] ([63591f393d08](https://github.com/BTCDecoded/blvm-sdk/commit/63591f393d0809c9fdb7c7ed1781736f3bc9f65b))
- blvm-sdk: Bump version to 0.1.39 for release [skip ci] ([cf73e9ea6bae](https://github.com/BTCDecoded/blvm-sdk/commit/cf73e9ea6baef89ba0360ef3cede183401762198))
- blvm-primitives: Bump version to 0.1.50 for release [skip ci] ([eba39258ae39](https://github.com/BTCDecoded/blvm-primitives/commit/eba39258ae39de49f1a9df35070fc9308c3d4576))
- blvm-primitives: docs: record comment decisions and link the comments ([7b12b7e77f9d](https://github.com/BTCDecoded/blvm-primitives/commit/7b12b7e77f9d6c1556d10c589a1fe248a1ae9a7c))
- blvm-primitives: Bump version to 0.1.51 for release [skip ci] ([90521fd2b1ee](https://github.com/BTCDecoded/blvm-primitives/commit/90521fd2b1ee3d97c9c48f4c3f6fc108c5f5aeef))
- blvm-primitives: Bump version to 0.1.52 for release [skip ci] ([047c09175bbe](https://github.com/BTCDecoded/blvm-primitives/commit/047c09175bbe30f70f137cc8bd8057423d4eb349))
- blvm-primitives: Bump version to 0.1.53 for release [skip ci] ([37e83a0f0ed0](https://github.com/BTCDecoded/blvm-primitives/commit/37e83a0f0ed08d9b8d59473828dc5c00de484576))
- blvm-primitives: Bump version to 0.1.54 for release [skip ci] ([adcaa245eeab](https://github.com/BTCDecoded/blvm-primitives/commit/adcaa245eeab182f56990145485c4a4d42a5cf01))

## [0.3.0-rc.16] - 2026-12-27

Previous tag: v0.3.0-rc.15
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.4.1
- `blvm-consensus` 0.1.111
- `blvm-protocol` 0.1.71
- `blvm-sdk` 0.1.35
- `blvm-primitives` 0.1.50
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

- fix(release): record linked crate notes and publish one rc asset set ([840e078a0ec8](https://github.com/BTCDecoded/blvm/commit/840e078a0ec8c6be342b5160c89fa474fb0d6383))

### Internal

- None in this range.

## [0.3.0-rc.15] - 2026-12-26

Previous tag: v0.3.0-rc.14
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.4.1
- `blvm-consensus` 0.1.111
- `blvm-protocol` 0.1.71
- `blvm-sdk` 0.1.35
- `blvm-primitives` 0.1.50
- `blvm-secp256k1` 0.1.26

### Checksums

- No checksum file at this revision.

### Consensus

- blvm-consensus: Bump version to 0.1.108 for release [skip ci] ([54e4c93db00a](https://github.com/BTCDecoded/blvm-consensus/commit/54e4c93db00a8cc68188e383e127e8b8cfa57b0d))
- blvm-consensus: fix(consensus): rebuild reorg MTP windows and reject truncated tapscript pushes ([9e42e94b7b4a](https://github.com/BTCDecoded/blvm-consensus/commit/9e42e94b7b4ab6c5b4d411e610441902751be512))
- blvm-consensus: Bump version to 0.1.109 for release [skip ci] ([d35c38d37c0f](https://github.com/BTCDecoded/blvm-consensus/commit/d35c38d37c0f8596d0c938c84308211a29cb3b31))
- blvm-consensus: fix(consensus): reject disabled opcodes on the config mempool path ([7066765045c7](https://github.com/BTCDecoded/blvm-consensus/commit/7066765045c7626002ea5c356a3ec5091a2556be))
- blvm-consensus: Bump version to 0.1.110 for release [skip ci] ([283dfda9f958](https://github.com/BTCDecoded/blvm-consensus/commit/283dfda9f9582b5f3956c6c79e239d93c28ac81d))
- blvm-consensus: fix(consensus): reject payouts outside the money range ([aa340c998a0b](https://github.com/BTCDecoded/blvm-consensus/commit/aa340c998a0b6cc4de9f3c5c3e2df8c72ffba6e7))
- blvm-consensus: Bump version to 0.1.111 for release [skip ci] ([3c2dd9eb1811](https://github.com/BTCDecoded/blvm-consensus/commit/3c2dd9eb18117dc6f23ece1feddc171e6e5e3542))

### Breaking changes

- blvm-node: feat(node)!: publish 0.4.0 for PackageError::Conflict ([4bb0fc7a16dc](https://github.com/BTCDecoded/blvm-node/commit/4bb0fc7a16dc7db602d5243777103b545966cb24))

### Security

- None in this range.

### Features

- None in this range.

### Fixes

- blvm-node: fix(node): close reorg, mempool, module, and RPC hunt gaps ([e5f0dc0050f4](https://github.com/BTCDecoded/blvm-node/commit/e5f0dc0050f4f8bc656f05baad7966c59f1328e1))
- blvm-node: fix(node): close hunt4 P2P, UTXO serving, and mempool gaps ([2ba9db2c5ead](https://github.com/BTCDecoded/blvm-node/commit/2ba9db2c5ead7de6c77903f52b6ff0d2d8746912))
- blvm-node: fix(node): keep hunt4 checks on the 0.3.62 public API ([8af7475f48d6](https://github.com/BTCDecoded/blvm-node/commit/8af7475f48d68453369218c6622d32d19c203381))
- blvm-node: fix(node): close hunt5 module IPC identity and RPC ownership gaps ([a7a869565460](https://github.com/BTCDecoded/blvm-node/commit/a7a8695654603df68fa0ca0dad918c1f36e4e721))
- blvm-node: fix(node): keep hunt5 checks on the 0.3.63 public API ([6231dc6053dc](https://github.com/BTCDecoded/blvm-node/commit/6231dc6053dc3f39551197fadfd976da6d07019f))
- blvm-node: fix(node): fix miner trim coinbase, side-chain MTP context, and service host timeouts ([135c0b3e0228](https://github.com/BTCDecoded/blvm-node/commit/135c0b3e0228370ca06e05354b36d3d8e871ed1b))
- blvm-node: fix(node): close hunt7 module, RPC, storage, and sandbox gaps ([87a1a6e1e7bb](https://github.com/BTCDecoded/blvm-node/commit/87a1a6e1e7bb00f2b67923b4b3130f40c92c1c26))
- blvm-node: fix(node): close hunt8 package, RPC, and storage gaps ([f46cf7911bcd](https://github.com/BTCDecoded/blvm-node/commit/f46cf7911bcdb47c40ae3dd2607eb5512dd91e92))
- blvm-protocol: fix(protocol): reject incomplete blocks and fit P2P command names ([518a9eae9143](https://github.com/BTCDecoded/blvm-protocol/commit/518a9eae9143e82409221751592e4aad0d4a1d76))
- blvm-protocol: fix(protocol): reject duplicate payment spends and fail fuzz crashes ([476b3cea9802](https://github.com/BTCDecoded/blvm-protocol/commit/476b3cea980278e3dcd466d6daf31c4d571f49b0))
- blvm-protocol: fix(protocol): bound BIP158 decode, bind payment refunds, and fail closed UTXO replay ([62d41d7d5954](https://github.com/BTCDecoded/blvm-protocol/commit/62d41d7d5954a2499f65fd18b4c3ddccbf538678))
- blvm-sdk: fix(sdk): record the spawned module pid before handshake ([ad3a83b10197](https://github.com/BTCDecoded/blvm-sdk/commit/ad3a83b10197e96fa014b49fdad98a60a02b9a62))
- blvm-primitives: fix(types): decode production tx sequences through Vec ([11b838355bf6](https://github.com/BTCDecoded/blvm-primitives/commit/11b838355bf67517a3cd0a977827e060284f623a))

### Internal

- chore(deps): lock blvm-node 0.4.1 ([3368713887e2](https://github.com/BTCDecoded/blvm/commit/3368713887e25bfd4bf7a72d2ebe237d7b821fe9))
- blvm-node: Bump version to 0.3.61 for release [skip ci] ([8edc19171732](https://github.com/BTCDecoded/blvm-node/commit/8edc19171732093a74d0c7fb89cd0ea4ff5b3df6))
- blvm-node: Bump version to 0.3.62 for release [skip ci] ([20be54a2784a](https://github.com/BTCDecoded/blvm-node/commit/20be54a2784add9572a48b0a268915139b6e254c))
- blvm-node: chore(deps): lock blvm-primitives 0.1.50 ([7d7117db466e](https://github.com/BTCDecoded/blvm-node/commit/7d7117db466e2a871e40e4cb2062d697400e5b0a))
- blvm-node: chore(deps): lock blvm-protocol 0.1.70 ([200f7edceb4b](https://github.com/BTCDecoded/blvm-node/commit/200f7edceb4ba412e9cca128e1a7a756975bf1d9))
- blvm-node: Bump version to 0.3.63 for release [skip ci] ([2867406ff8e2](https://github.com/BTCDecoded/blvm-node/commit/2867406ff8e2cafe7f9f3c824d4755b3c149ced2))
- blvm-node: Bump version to 0.3.64 for release [skip ci] ([84e567578751](https://github.com/BTCDecoded/blvm-node/commit/84e56757875143c4aac286a6df1b936257976ca0))
- blvm-node: Bump version to 0.3.65 for release [skip ci] ([91cf9d93f747](https://github.com/BTCDecoded/blvm-node/commit/91cf9d93f747df3dd939022eb0c0957a16626320))
- blvm-node: chore(deps): lock blvm-protocol 0.1.71 and blvm-consensus 0.1.110 ([5a8d3376a4a4](https://github.com/BTCDecoded/blvm-node/commit/5a8d3376a4a469b83df9115ecaff68fa1a66d6f9))
- blvm-node: Bump version to 0.3.66 for release [skip ci] ([3edff757011e](https://github.com/BTCDecoded/blvm-node/commit/3edff757011e1d32dee7a7680cefe90a7468800f))
- blvm-node: Bump version to 0.4.1 for release [skip ci] ([ebd9f94df318](https://github.com/BTCDecoded/blvm-node/commit/ebd9f94df318f9b26bef746bb8107d6ca832663e))
- blvm-protocol: Bump version to 0.1.68 for release [skip ci] ([d029e49a2188](https://github.com/BTCDecoded/blvm-protocol/commit/d029e49a218879e5a567ae46304b8646bcd27e42))
- blvm-protocol: Bump version to 0.1.69 for release [skip ci] ([7d5f1c4ae7f8](https://github.com/BTCDecoded/blvm-protocol/commit/7d5f1c4ae7f898cea5d0d7f47328f8e36b4a85a5))
- blvm-protocol: Bump version to 0.1.70 for release [skip ci] ([06f32698f1b1](https://github.com/BTCDecoded/blvm-protocol/commit/06f32698f1b1dd03b6f4c6e3360c2ff57b22148c))
- blvm-protocol: Bump version to 0.1.71 for release [skip ci] ([6baf36106b1a](https://github.com/BTCDecoded/blvm-protocol/commit/6baf36106b1a68e8818a7d966970d6bf806dbc13))
- blvm-sdk: Bump version to 0.1.34 for release [skip ci] ([17c9d2369d90](https://github.com/BTCDecoded/blvm-sdk/commit/17c9d2369d90db2cce8b2e10666c1b11041917f0))
- blvm-sdk: chore(deps): require published blvm-node 0.4 ([080b7dae7842](https://github.com/BTCDecoded/blvm-sdk/commit/080b7dae78424b0ed1698364cfbd50f9f1d0028e))
- blvm-sdk: Bump version to 0.1.35 for release [skip ci] ([987790abff01](https://github.com/BTCDecoded/blvm-sdk/commit/987790abff010a1618f3d6919da8197b5f1d7b4e))
- blvm-primitives: Bump version to 0.1.49 for release [skip ci] ([21e7b3b16143](https://github.com/BTCDecoded/blvm-primitives/commit/21e7b3b16143ae746b384fb659de14500a4559d3))
- blvm-primitives: Bump version to 0.1.50 for release [skip ci] ([8c21355595ca](https://github.com/BTCDecoded/blvm-primitives/commit/8c21355595caac2bcf1ab40cb9c5f1185fa294a3))

## [0.3.0-rc.14] - 2026-12-24

Previous tag: v0.3.0-rc.13
DIFFERENTIAL_RECORD_ID: f2a1df5699c5bfa8168cd38e7b44c5c7d42c1c0d

### Linked crates

Versions read from `Cargo.lock` at this revision.

- `blvm-node` 0.3.61
- `blvm-consensus` 0.1.108
- `blvm-protocol` 0.1.68
- `blvm-sdk` 0.1.34
- `blvm-primitives` 0.1.49
- `blvm-secp256k1` 0.1.26

### Checksums

- No checksum file at this revision.

### Consensus

- blvm-consensus: Bump version to 0.1.103 for release [skip ci] ([568f51579c9c](https://github.com/BTCDecoded/blvm-consensus/commit/568f51579c9c837b8c1267ba161dcd79399a52f2))
- blvm-consensus: perf(consensus): batch P-521 checks during block validation (#92) ([eb2793aa0138](https://github.com/BTCDecoded/blvm-consensus/commit/eb2793aa013847ffa97741b29f815bedd76cd6bd))
- blvm-consensus: Bump version to 0.1.104 for release [skip ci] ([3c27f98c3e96](https://github.com/BTCDecoded/blvm-consensus/commit/3c27f98c3e9691c6d1b1c176ffaf0dc9fa212d51))
- blvm-consensus: feat(script): enforce Hashstone keys in tapscript leaf 0xc2 ([c40900aa9012](https://github.com/BTCDecoded/blvm-consensus/commit/c40900aa9012ed6efc3ea9152d321c947366c6f0))
- blvm-consensus: Bump version to 0.1.105 for release [skip ci] ([fc74692dda8d](https://github.com/BTCDecoded/blvm-consensus/commit/fc74692dda8d8ac041439f17c2451aec03bba86d))
- blvm-consensus: fix(consensus): enforce script limits, witness flags, and BIP119 CTV ([b657448490a8](https://github.com/BTCDecoded/blvm-consensus/commit/b657448490a81f5a19b8f5ebfc0c016b0d94f23a))
- blvm-consensus: fix(consensus): verify CSFS messages, BIP9 windows, and template weight ([1d883c652d2f](https://github.com/BTCDecoded/blvm-consensus/commit/1d883c652d2f2a5491e345d04871a847949b6c06))
- blvm-consensus: Bump version to 0.1.106 for release [skip ci] ([ccae0d701e35](https://github.com/BTCDecoded/blvm-consensus/commit/ccae0d701e3552e7d956a724b99560fa39500643))
- blvm-consensus: fix(script): charge BIP-348 CSFS validation weight and merge P-521 collector batches (#98) ([f99e33a0d148](https://github.com/BTCDecoded/blvm-consensus/commit/f99e33a0d14811ed42c631007961b55e99c8f4df))
- blvm-consensus: Bump version to 0.1.107 for release [skip ci] ([e6362945bbae](https://github.com/BTCDecoded/blvm-consensus/commit/e6362945bbae0a78e7ac86f66f98c593ed7617f9))
- blvm-consensus: fix(script): reject multisig stack overflow and oversized P2SH pushes ([f99e3870495c](https://github.com/BTCDecoded/blvm-consensus/commit/f99e3870495cea6df5b9084926e959e845a4c990))
- blvm-consensus: Bump version to 0.1.108 for release [skip ci] ([a44cea798da6](https://github.com/BTCDecoded/blvm-consensus/commit/a44cea798da652c8ba2d85ac896b24aa5ea58b16))

### Breaking changes

- blvm-node: feat(network)!: remove economic-node governance handlers and IPC hooks ([e0b42cabd56e](https://github.com/BTCDecoded/blvm-node/commit/e0b42cabd56e3d7e060e4a61608e07bcfcf38afd))
- blvm-node: feat(node)!: publish 0.2.0 for the new UTXO wire messages ([301918ec17d3](https://github.com/BTCDecoded/blvm-node/commit/301918ec17d3f0acf79bf4f94869ca9833d0d190))
- blvm-node: feat(node)!: publish 0.3.0 for 48B OutputKV and LocalBlockMiss::MerkleMismatch ([905e398c621d](https://github.com/BTCDecoded/blvm-node/commit/905e398c621d2a8169704c0867291ce23215c0f4))

### Security

- blvm-node: Upgrade Rust to 1.89.0 for Security Audit job (required by cargo-audit 0.22.0) ([44dd4d641774](https://github.com/BTCDecoded/blvm-node/commit/44dd4d6417748ad58891944e0edd70d18b258e64))
- blvm-node: Fix iroh 0.95 API changes: SecretKey::generate() and borrow checker issues ([47c39287251c](https://github.com/BTCDecoded/blvm-node/commit/47c39287251cadee9d9e4e6f5a6243cc9fa1b4d4))
- blvm-node: Fix remaining iroh migration issues: use OsRng for SecretKey::generate and fix quinn_addr borrow error ([c3a08fafa54a](https://github.com/BTCDecoded/blvm-node/commit/c3a08fafa54acf714bbdcd94295d878b3eefc290))
- blvm-node: Fix iroh SecretKey generation: use getrandom instead of RNG to avoid version conflicts ([2f6b12053051](https://github.com/BTCDecoded/blvm-node/commit/2f6b12053051449c21527416025797cd7e134753))
- blvm-node: feat: implement critical security and code quality improvements ([b1df335bf078](https://github.com/BTCDecoded/blvm-node/commit/b1df335bf07801796d436803190a23ff36ad5133))
- blvm-node: Fix all compilation warnings and complete TODOs ([214d2c41605a](https://github.com/BTCDecoded/blvm-node/commit/214d2c41605a0675b746fd73ace6082ad02c089b))
- blvm-node: Implement TODOs: auto-ban periodic check, prlimit support, block header extraction, secp256k1 signing, spam summary conversion ([6da570fc001c](https://github.com/BTCDecoded/blvm-node/commit/6da570fc001ca54c542f88772eb37049f5b9f982))
- blvm-node: Fix security_tests: Use multi-threaded tokio runtime for blocking operations ([1aa9bfe0a080](https://github.com/BTCDecoded/blvm-node/commit/1aa9bfe0a0809b96bfddc35ad02efa4deb975e3d))
- blvm-node: security: Update tracing-subscriber to 0.3.20 and quinn to 0.11 to fix vulnerabilities ([d5a6411be397](https://github.com/BTCDecoded/blvm-node/commit/d5a6411be3975a794b0c1cad9627daca8c0ba670))
- blvm-node: Standardize CI workflow: security depends on setup, build depends on all checks ([08e90b09f28d](https://github.com/BTCDecoded/blvm-node/commit/08e90b09f28dab302d08fc9d5dbea084af108bb0))
- blvm-node: Add skip_tests to clippy, fmt, docs, security jobs and update build job ([090a5c88728b](https://github.com/BTCDecoded/blvm-node/commit/090a5c88728b6c04ac3da94e79a2f9e2be3f34e0))
- blvm-node: docs: clarify security boundaries in SECURITY.md ([b38a0d6c63e7](https://github.com/BTCDecoded/blvm-node/commit/b38a0d6c63e779e6b2e4650105d172c966cd67a3))
- blvm-node: fix: Pass AMI ID through job output instead of using secrets in with section ([11af8a2d8bea](https://github.com/BTCDecoded/blvm-node/commit/11af8a2d8beae429df452667833f327b823f2f65))
- blvm-node: docs(rpc,zmq): QUIC JSON-RPC vs mandatory auth; ZMQ wire payload format ([0f9445ffd6d6](https://github.com/BTCDecoded/blvm-node/commit/0f9445ffd6d6af4708da9d9167f0dbc3441d42ec))
- blvm-node: docs(security): use security@thebitcoincommons.org for disclosures ([c32371046530](https://github.com/BTCDecoded/blvm-node/commit/c323710465301b07d83494872a60afa211f5eb87))
- blvm-node: ci: trigger fast publish for Windows fixes [skip_tests] [skip_docs] [skip_fuzz] [skip_security] ([eb5c3bfe9ea8](https://github.com/BTCDecoded/blvm-node/commit/eb5c3bfe9ea806187812df56114512b0c0876dd2))
- blvm-node: ci: skip verify to fast-path publish [skip_tests] [skip_docs] [skip_fuzz] [skip_security] [skip_verify] ([0a4990ac127a](https://github.com/BTCDecoded/blvm-node/commit/0a4990ac127a967704c6493cdb3d947d681c0c95))
- blvm-node: ci: fast publish [skip_tests] [skip_docs] [skip_fuzz] [skip_security] [skip_verify] ([c58001cca95d](https://github.com/BTCDecoded/blvm-node/commit/c58001cca95d283b165fe5f055fb9593d41097ef))
- blvm-node: security: harden mempool policy and P2P peer handling ([bd6f005cea1c](https://github.com/BTCDecoded/blvm-node/commit/bd6f005cea1cae739739157a2ceb9a52bc8b307e))
- blvm-node: security: second-pass mempool and P2P hardening ([043e8cb53248](https://github.com/BTCDecoded/blvm-node/commit/043e8cb5324871c0e7a72111d7de7560bcc33419))
- blvm-node: security: third-pass mempool and P2P hardening ([613a4fc14742](https://github.com/BTCDecoded/blvm-node/commit/613a4fc14742f3b905aaffd10cdec5447315ca0e))
- blvm-node: fix(security): centralize cargo audit ignores; tidy CI and cache comments ([2d1c48b66b3e](https://github.com/BTCDecoded/blvm-node/commit/2d1c48b66b3e6c121442c94288644de1524bc485))
- blvm-node: security: RPC RBAC, startup guard, admin defaults; bump actions to Node24 [no ci] ([5531e45e175e](https://github.com/BTCDecoded/blvm-node/commit/5531e45e175ebc18489829dad59e0a757a815bd5))
- blvm-node: fix(node): audit hardening — REST auth guard, WAL docs, mutex safety, QUIC cert ([4acfc23c2d56](https://github.com/BTCDecoded/blvm-node/commit/4acfc23c2d56b389e48873f5635141770dd246d8))
- blvm-node: feat(rpc): ckpool solo mining — HTTP Basic auth, GBT shape, Core hash order ([8a3a3803a288](https://github.com/BTCDecoded/blvm-node/commit/8a3a3803a288307cf5ac8b037dfbdb60b9715dbd))
- blvm-node: fix(rpc): reject invalid Bearer even when auth is optional ([fded6d8f7233](https://github.com/BTCDecoded/blvm-node/commit/fded6d8f72331a082d9b24eb2ca54424f53020ed))
- blvm-node: fix(security): bump quinn-proto git patch to 0.11.15 ([d1da9746a6e8](https://github.com/BTCDecoded/blvm-node/commit/d1da9746a6e804a25d7196762ad7b33ddd8668c7))
- blvm-node: audit: document quinn-proto RUSTSEC-2026-0338..0342 ignores (fix blocked by iroh 0.95 rc crypto) ([aca5b2189039](https://github.com/BTCDecoded/blvm-node/commit/aca5b2189039b3df041ae175630a1d1f1e7a1bd8))
- blvm-node: chore(audit): ignore RUSTSEC-2026-0381/0383 until upstreams leave webpki 0.26 ([26c4d5e6c106](https://github.com/BTCDecoded/blvm-node/commit/26c4d5e6c106dbedc560081207cf25b08fcb47ee))
- blvm-node: Bump zstd to 0.14 for RUSTSEC-2026-0391, -0398 and -0403 ([3181f75ac6f4](https://github.com/BTCDecoded/blvm-node/commit/3181f75ac6f4a7a3a4b56a50dd5b84c877f967c7))
- blvm-node: fix(node): redact RPC and governance secrets in Debug ([a8ecdf7b9537](https://github.com/BTCDecoded/blvm-node/commit/a8ecdf7b953731f8818828390673b9b58bc7c0fa))
- blvm-node: docs: publish the security reporting key ([287adef93221](https://github.com/BTCDecoded/blvm-node/commit/287adef93221e6415c0a60fa09e066a79b64830c))
- blvm-node: fix(deps): bump url to 2.5.9 for RUSTSEC-2026-0592 (#74) ([b66fbf47b13b](https://github.com/BTCDecoded/blvm-node/commit/b66fbf47b13ba188b8e428d8fec3333af5ae47fb))
- blvm-node: chore(deps): bump serde_json to 1.0.157 for RUSTSEC-2026-0649/0650 ([945d533b65cf](https://github.com/BTCDecoded/blvm-node/commit/945d533b65cf97b027db81b71f3eb7cece975c66))
- blvm-node: fix(security): isolate module sandboxes, bound P2P/RPC queues, and fix BIP157 headers ([7fa9cb92964f](https://github.com/BTCDecoded/blvm-node/commit/7fa9cb92964f26b270e37aa4d549b0123544b5d2))

### Features

- blvm-node: feat(mining): add comprehensive test suite for mining implementation ([b1c1233dc57e](https://github.com/BTCDecoded/blvm-node/commit/b1c1233dc57e5b1364bbddf056e75ed67d6461cc))
- blvm-node: feat(mining): complete mining integration with consensus-proof functions ([c98a9bce1c92](https://github.com/BTCDecoded/blvm-node/commit/c98a9bce1c92bde3a204d14f7639c98e87d3414d))
- blvm-node: feat: Integrate BLLVM optimizations for Stratum V2 and mining ([20ca0e4fa17e](https://github.com/BTCDecoded/blvm-node/commit/20ca0e4fa17e1a35110a22db28d1b0d11da9840e))
- blvm-node: feat(rpc): Replace manual HTTP parsing with hyper server ([838228f53049](https://github.com/BTCDecoded/blvm-node/commit/838228f53049c62806a869ec7d62381a379627d7))
- blvm-node: feat: Complete pruning system, RPC parity, and core improvements ([1e92841ed3d7](https://github.com/BTCDecoded/blvm-node/commit/1e92841ed3d764ff00abc802147f9dbc1e1f2de9))
- blvm-node: feat: Implement address relay and peer discovery ([58226fb7c0aa](https://github.com/BTCDecoded/blvm-node/commit/58226fb7c0aa76da88fbad42bfc148a55259e529))
- blvm-node: feat: Integrate Iroh peer discovery with address database ([3b893fdc7d2b](https://github.com/BTCDecoded/blvm-node/commit/3b893fdc7d2b4c84bce787214060b199f7ac4aa1))
- blvm-node: feat: Automatic peer connection initialization on startup ([239554cb99f4](https://github.com/BTCDecoded/blvm-node/commit/239554cb99f49ab7da8559dd9143bfc1806b7e74))
- blvm-node: feat: Add formal verification for Bitcoin network protocol ([d767623b308d](https://github.com/BTCDecoded/blvm-node/commit/d767623b308d8da6531ace11267c327867a9cc3b))
- blvm-node: feat: Concurrency improvements and bllvm-consensus integration ([e8990a72c065](https://github.com/BTCDecoded/blvm-node/commit/e8990a72c0652b5bf9358c9c99525adce0672657))
- blvm-node: feat: Implement better indexing and update Kani proof count ([9b23aa398b21](https://github.com/BTCDecoded/blvm-node/commit/9b23aa398b218bbfc1ef4be15515dae949254be3))
- blvm-node: feat(ha): Add Phase 2 & 3 high availability features ([fb412ae9af61](https://github.com/BTCDecoded/blvm-node/commit/fb412ae9af61bec6b586d71ce016016648404451))
- blvm-node: feat(governance): Add governance webhook client for block notifications ([99bcaf26b233](https://github.com/BTCDecoded/blvm-node/commit/99bcaf26b233820f7754afa6dd2b0294adf23f2c))
- blvm-node: feat: Complete FIBRE implementation with optimizations ([432d22a58850](https://github.com/BTCDecoded/blvm-node/commit/432d22a588503c238eff486a152afdff23945e00))
- blvm-node: feat: integrate protocol validation and update error handling ([975892c78063](https://github.com/BTCDecoded/blvm-node/commit/975892c78063b3d3c3249b15d7225a4690aa360e))
- blvm-node: feat: Add complete payment processing system with CTV support ([00f77f2e76d5](https://github.com/BTCDecoded/blvm-node/commit/00f77f2e76d52dac0f22b591b9d17ffca2a0c897))
- blvm-node: feat(node): add P2P governance message relay to bllvm-node ([a1dc8da3c7e2](https://github.com/BTCDecoded/blvm-node/commit/a1dc8da3c7e25313c627f73b3a2a559def2bdd90))
- blvm-node: feat: Enhance sendrawtransaction with maxfeerate/allowhighfees and add createrawtransaction ([7efe9378f138](https://github.com/BTCDecoded/blvm-node/commit/7efe9378f13886e2f992b57a70b4b4cc5fd9510b))
- blvm-node: feat(node): major module system overhaul - core infrastructure ([58811bf0156b](https://github.com/BTCDecoded/blvm-node/commit/58811bf0156b64562a45d46af7d8add93b7724a1))
- blvm-node: feat(ci): implement strong tier for critical node proofs ([f145f5ac5890](https://github.com/BTCDecoded/blvm-node/commit/f145f5ac589029e5b8746e7443ea221279d8891e))
- blvm-node: feat(ci): Move medium/slow Kani proofs to AWS spot runners ([dc0cae4d239c](https://github.com/BTCDecoded/blvm-node/commit/dc0cae4d239cfe7525a96bca3f1060d8e8f86a02))
- blvm-node: feat: Enhance module system, network integration, and RPC improvements ([74f576b3f6e9](https://github.com/BTCDecoded/blvm-node/commit/74f576b3f6e9c9edf92b7ead15823b65d7cf78b5))
- blvm-node: feat(utxo-commitments): Add UTXO proof network protocol ([2a30377c8418](https://github.com/BTCDecoded/blvm-node/commit/2a30377c84183ad53c36013a17f220f58f221885))
- blvm-node: feat(node): implement IBD optimizations with LAN peer support ([24a30c91fa7b](https://github.com/BTCDecoded/blvm-node/commit/24a30c91fa7b8916ac435d34ec744a6f0ab216fa))
- blvm-node: feat(module): add NodeApiIpc and ModuleIntegration helpers ([d214f67ed26b](https://github.com/BTCDecoded/blvm-node/commit/d214f67ed26b30e46540e05d80537c1c0efd5ee4))
- blvm-node: feat(ibd): increase priority chunks and add buffer overflow protection ([babaee9f97b0](https://github.com/BTCDecoded/blvm-node/commit/babaee9f97b00a7256c6fa0ce4cc67a4049d3ff6))
- blvm-node: feat(ibd): dynamic memory-based buffer limits ([1504b7b81a01](https://github.com/BTCDecoded/blvm-node/commit/1504b7b81a01048d67d053a557f30bf8b66e2fcc))
- blvm-node: feat(bitcoin-rust): integrate miniscript, bitcoinconsensus, standardize bitcoin_hashes ([9d9ceff2544b](https://github.com/BTCDecoded/blvm-node/commit/9d9ceff2544b85e8db49e903bd0af0acb10b1954))
- blvm-node: feat: remove sequential sync fallback, require parallel IBD only ([2fc176986b50](https://github.com/BTCDecoded/blvm-node/commit/2fc176986b50644f69134a1148cb0b789bcb350d))
- blvm-node: feat(node): parallel IBD, storage, RPC, regtest mining; doc link fixes ([f7d676ef6974](https://github.com/BTCDecoded/blvm-node/commit/f7d676ef6974dfd1fb998e69893f7e611dfdee78))
- blvm-node: feat(node): P2P getdata, selective withhold, and module IPC serve policy ([8c5c48384a63](https://github.com/BTCDecoded/blvm-node/commit/8c5c48384a63d6559d6a318704b3f3dfc2fcbbee))
- blvm-node: feat(ibd): parallel IBD throughput, flush/watermark correctness, and hygiene ([19b272f90765](https://github.com/BTCDecoded/blvm-node/commit/19b272f90765799597093e0c8df97cc52a842a93))
- blvm-node: feat(ibd): soft UTXO autorepair; blvm-muhash 0.1 semver like siblings ([538b1636bfd2](https://github.com/BTCDecoded/blvm-node/commit/538b1636bfd27d019b4f7e434498f40eda57cb15))
- blvm-node: feat: miniscript → blvm-miniscript module; generic RPC override system; marketplace auto-load ([37d49f2150a1](https://github.com/BTCDecoded/blvm-node/commit/37d49f2150a116ef58e5aa999c9b7f38696f3e3a))
- blvm-node: feat: bootstrap-download missing enabled_modules on first boot ([07668810b467](https://github.com/BTCDecoded/blvm-node/commit/07668810b467ba5c761869fd1a33efca0f0999d3))
- blvm-node: feat: implement Option B self-describing module registry ([e23d256a9bbe](https://github.com/BTCDecoded/blvm-node/commit/e23d256a9bbe570f66f9e129e2d286aee338b3ba))
- blvm-node: feat(module): add x86_64-windows platform, install binary as .exe on Windows ([b7231603a5b3](https://github.com/BTCDecoded/blvm-node/commit/b7231603a5b3ef45de94dad7738b5d9d48be3f75))
- blvm-node: feat(modules): [modules].registry_url for bootstrap alongside legacy marketplace key ([d2cb010c7593](https://github.com/BTCDecoded/blvm-node/commit/d2cb010c7593b84d6942baabf9f81cd7bb8b1748))
- blvm-node: feat(modules): bootstrap defaults, disabled list, module KV policy ([4b02de3d399a](https://github.com/BTCDecoded/blvm-node/commit/4b02de3d399a4f53b834ea59cf34dfe45e5d4f8f))
- blvm-node: feat(module): FIBRE hooks for loadable module; drop in-process FIBRE ([f7ff5f49234d](https://github.com/BTCDecoded/blvm-node/commit/f7ff5f49234d44aa426bbc256242112fd9192842))
- blvm-node: feat(stratum-v2): module-first transport; drop in-node Stratum listener ([0c2cc9656cd4](https://github.com/BTCDecoded/blvm-node/commit/0c2cc9656cd4ce3da69f827dcaab27216d245c40))
- blvm-node: feat(stratum-v2): gate P2P Stratum demux; trim default bootstrap modules ([a299bd84ca1a](https://github.com/BTCDecoded/blvm-node/commit/a299bd84ca1a25b00c2cbf52c20f476be9c353b1))
- blvm-node: feat(modules): GitHub Releases bootstrap with checksum verify and registry conventions ([f5d6c0127bbe](https://github.com/BTCDecoded/blvm-node/commit/f5d6c0127bbe922e4877052c7583e9be84a3e3fd))
- blvm-node: feat(node): unify JSON-RPC over TCP HTTP and HTTP/3 QUIC ([4ed4fc855430](https://github.com/BTCDecoded/blvm-node/commit/4ed4fc8554307b410ce0b8192005e8025619a439))
- blvm-node: feat(ci): publish-dev and develop-chain for coordinated dev releases ([9a5185f294f0](https://github.com/BTCDecoded/blvm-node/commit/9a5185f294f011df524c9cbd06f548ece6efc99c))
- blvm-node: feat(node): improve mainnet IBD onboarding defaults ([d210dfd0fe62](https://github.com/BTCDecoded/blvm-node/commit/d210dfd0fe628513385e72d184bcd08a2538ec3f))
- blvm-node: feat(ibd): Phase 1 — UtxoDatabase age-tiered UTXO engine (Hornet port) ([699a724512e7](https://github.com/BTCDecoded/blvm-node/commit/699a724512e7eae84180a1991175c083c1f1c2d1))
- blvm-node: feat(ibd-engine): Phase 2 — SpendSession + pipeline wiring ([4c4b23a00cf6](https://github.com/BTCDecoded/blvm-node/commit/4c4b23a00cf62e1b0b296c5d4a27392ed89fcf65))
- blvm-node: feat(ibd-engine): Phase 3 — watermark export + MuHash from scan ([709b99d8c05b](https://github.com/BTCDecoded/blvm-node/commit/709b99d8c05b70629bad00abf6fbf897bfc7be6b))
- blvm-node: feat(ibd): engine checkpoints, OOM-safe export/seed, and crash-safe UTXO flush ([2f73f42b3a6a](https://github.com/BTCDecoded/blvm-node/commit/2f73f42b3a6af6fe155f4bd2fa63c127bf98465f))
- blvm-node: feat(storage): Bitcoin Core drop-in — migrate-on-start, checkpoint resume, block reuse ([f72b5217dad6](https://github.com/BTCDecoded/blvm-node/commit/f72b5217dad67f7f020276de97b1c419cc5ab729))
- blvm-node: feat(module): subprocess ModuleAPI IPC proxy, mesh RPC, and payment verify paths ([86a245a60ba6](https://github.com/BTCDecoded/blvm-node/commit/86a245a60ba622cc971f264150ab5c22c05b7757))
- blvm-node: feat(rpc): expose mesh hop invoice and route quote RPC ([e09f4244c881](https://github.com/BTCDecoded/blvm-node/commit/e09f4244c881167ab9088ccea88f2da455afeaec))
- blvm-node: feat(module): block pipeline hook for filter_block_before_store during IBD flush ([ee4042b5318a](https://github.com/BTCDecoded/blvm-node/commit/ee4042b5318a5ca9eb85ff49302d900837a8af19))
- blvm-node: feat(modules): version-pinned enabled_modules with wildcard bootstrap ([bdb770c8bb00](https://github.com/BTCDecoded/blvm-node/commit/bdb770c8bb00956d64f680dc8ba84c34cb5d4b9e))
- blvm-node: feat(payment): add verifyonchainpaymentbytx for two-node path-3 verify ([dc4d283aba4c](https://github.com/BTCDecoded/blvm-node/commit/dc4d283aba4c9e59278cfaffff6d088abb46f0d2))
- blvm-node: feat(storage): heed3/LMDB default backend with rkyv zero-copy UTXO reads ([3988512db18b](https://github.com/BTCDecoded/blvm-node/commit/3988512db18b8423fccd7aa53d01bbd452c72fc6))
- blvm-node: feat(node): fork choice, reorg executor, REST wiring, and operator docs ([9ee84fe6067e](https://github.com/BTCDecoded/blvm-node/commit/9ee84fe6067e9de8fad39e568193d7067e8ba765))
- blvm-node: feat(node): Signet network wiring, H08 prev-hash check, custom challenge config ([8726c3994b29](https://github.com/BTCDecoded/blvm-node/commit/8726c3994b29a868bfba65377efb5be9d8585ecc))
- blvm-node: feat(mining): Commons Pool GBT wiring and declared-txid templates ([08a48068a1dd](https://github.com/BTCDecoded/blvm-node/commit/08a48068a1dd7860097c062e73c6a43268fb5d5e))
- blvm-node: feat(mempool): sigop-adjusted vsize and UnexecIf policy knob ([fde7e501db1c](https://github.com/BTCDecoded/blvm-node/commit/fde7e501db1cba6372665b97dcc70e5d5f61c5cf))
- blvm-node: feat(module): serve a block and its witnesses over module IPC ([276ee8dfbf4d](https://github.com/BTCDecoded/blvm-node/commit/276ee8dfbf4d333cb9803e380d7feae8c6e2a667))
- blvm-node: feat(node): resume IBD from the canonical UTXO snapshot ([0fb7c298c42a](https://github.com/BTCDecoded/blvm-node/commit/0fb7c298c42a8ecde091ecd1875e62f2df8d116c))
- blvm-node: feat(module): add the node-owned timer service ([e2920875520d](https://github.com/BTCDecoded/blvm-node/commit/e2920875520d1bb91bda58ecffd9ecee450d612e))
- blvm-node: feat(node): load the minimal-hardened profile without a public field ([47362770a282](https://github.com/BTCDecoded/blvm-node/commit/47362770a2824bca4d26b94142d7f9089f862329))
- blvm-node: feat(node): remember when a document rejects the assume-valid seed ([bfba2aed6737](https://github.com/BTCDecoded/blvm-node/commit/bfba2aed67379453ce1700baa7fbbf3b7049c116))
- blvm-node: feat(hashcover): add BIP 360 P2MR & SHRINCS config, mempool policy, RPC, pruning, and mining support (#158) ([c7807b6ff109](https://github.com/BTCDecoded/blvm-node/commit/c7807b6ff109583a5c6a5bf85038cd3e2b16e77d))
- blvm-node: feat(ibd): add pure FrontierScheduler state machine and WAN simulator ([51989e74ab37](https://github.com/BTCDecoded/blvm-node/commit/51989e74ab379ce377492a62d570ff955dca6658))
- blvm-node: feat(ibd): enable production commit-slot durability with bounded WAL and background sealer ([64f22edf922b](https://github.com/BTCDecoded/blvm-node/commit/64f22edf922b4533eed0708cdfc4b805654ff375))
- blvm-node: feat(ibd): wire FrontierScheduler tokio actor and helper peer rotation behind BLVM_IBD_SCHEDULER=frontier ([6671c8bdbb34](https://github.com/BTCDecoded/blvm-node/commit/6671c8bdbb343f740c15ad2b32286733d9f34b1d))
- blvm-node: feat(ibd): default-on async spill pool, dedicated spill compacters, and proportional throttle ([03679e79ddd3](https://github.com/BTCDecoded/blvm-node/commit/03679e79ddd37397d3b0927dd73aea430eb021d6))
- blvm-node: feat(ibd): add opt-in 64-shard RAM UTXO hash index (P9) ([f0b94bbd652b](https://github.com/BTCDecoded/blvm-node/commit/f0b94bbd652b122b309dbfd35da8c0c3c3ab8759))
- blvm-node: feat(ibd): scale frontier download budgets with RSS envelope and lone peer ([1fbf62ae23cc](https://github.com/BTCDecoded/blvm-node/commit/1fbf62ae23cc3e3c28e5727d68777269d9bb79fa))
- blvm-node: feat(storage): stream block bodies and undo logs to flat blk/rev files with DONTNEED (#191) ([a0463a6ddcce](https://github.com/BTCDecoded/blvm-node/commit/a0463a6ddcce78e21d964a7b742b986bce5206ca))
- blvm-node: feat(ibd): zero-disk headers PRESYNC with salted 1-bit commitments and REDOWNLOAD verification (Item 9) ([5eb989b85ad7](https://github.com/BTCDecoded/blvm-node/commit/5eb989b85ad74a080c58ddf54d39b99c86794b72))
- blvm-node: feat(ibd): switch IBD validation pipeline to zero-copy FlatBlock views (Item 4 Stage 3) ([93fa1ea7f293](https://github.com/BTCDecoded/blvm-node/commit/93fa1ea7f293619823929a9e14ff55e6b54343b7))
- blvm-node: feat(ibd): make P9 RAM index default to auto with explicit 0 opt-out (Item 2) (#211) ([697b45f576a8](https://github.com/BTCDecoded/blvm-node/commit/697b45f576a83d52899738e68dcdab1cf89c423e))
- blvm-node: feat(shrincsnet): select the custom signet preset, spacing, and Delving activation ([090025f97943](https://github.com/BTCDecoded/blvm-node/commit/090025f97943ea28e1e9d0dcb5597cc8ae40e4fb))
- blvm-node: feat(pq): plumb Hashstone and PANIC activation through the node ([ea75e212dfac](https://github.com/BTCDecoded/blvm-node/commit/ea75e212dfac45363b502a0538c84c7119c688f3))
- blvm-node: feat(mempool): apply Hashstone tapscript leaf 0xc2 policy ([a07f96136549](https://github.com/BTCDecoded/blvm-node/commit/a07f961365496edf54abca80a9c4eb233ab2430d))

### Fixes

- blvm-node: Fix YAML syntax errors in CI workflow ([0a403af4e102](https://github.com/BTCDecoded/blvm-node/commit/0a403af4e1026762bb170bc4ab0e3bfe2c310e08))
- blvm-node: Fix runner label case sensitivity ([6c523bc6acc7](https://github.com/BTCDecoded/blvm-node/commit/6c523bc6acc76ebc86a2533b266cb66ad3f7fdb9))
- blvm-node: Fix GitHub Actions path issue: move dependencies to parent directory after checkout ([f91bd40ea59e](https://github.com/BTCDecoded/blvm-node/commit/f91bd40ea59e9910346b39a008ea36c76f47cba9))
- blvm-node: Fix move step: handle existing directories in parent ([53326643b5a1](https://github.com/BTCDecoded/blvm-node/commit/53326643b5a1b8a9eb981a374a50d12784c6961c))
- blvm-node: Fix: Update Rust toolchain to 1.88.0 and fix cargo-audit/tarpaulin ([ca7a960a3baa](https://github.com/BTCDecoded/blvm-node/commit/ca7a960a3baa73093aa1c7386778499198fd0c26))
- blvm-node: Fix: Update rust-toolchain.toml to 1.88.0 ([e46d5152d3f7](https://github.com/BTCDecoded/blvm-node/commit/e46d5152d3f72b3580b1d64c742b42d772a95b57))
- blvm-node: Fix: Update format! strings and remove unused imports ([e4ea664c3392](https://github.com/BTCDecoded/blvm-node/commit/e4ea664c33926f92683200cb21f37d2fd03d3fad))
- blvm-node: Fix: Critical clippy errors (deprecated function, unreachable code, etc.) ([429188c729f6](https://github.com/BTCDecoded/blvm-node/commit/429188c729f6d6160bc7ac727bc259cf1077e7d6))
- blvm-node: Fix: Use static cache keys for dependency caches (hashFiles can't access files outside workspace) ([0ce2ea4de382](https://github.com/BTCDecoded/blvm-node/commit/0ce2ea4de382e291b79a7da7fc8629f967bf058d))
- blvm-node: Fix: Update cargo-audit to 0.21.0 to support Cargo.lock format version 4 ([bde26803efe7](https://github.com/BTCDecoded/blvm-node/commit/bde26803efe7443516366bb55c1ffc317367f5a2))
- blvm-node: Fix: Remove unreachable Ok(()) in monitor_module loop ([7e7f2d07cde2](https://github.com/BTCDecoded/blvm-node/commit/7e7f2d07cde2d70b6a2ff52acbbb404657acf000))
- blvm-node: Fix: Use cargo-audit 0.20.0 (0.21.0 requires Rust 1.89, we use 1.88.0) ([aea56522b158](https://github.com/BTCDecoded/blvm-node/commit/aea56522b1580f1ed86f9eca0bde7d2337ec5d9b))
- blvm-node: fix: use protocol-engine features and fix imports ([5cafd024b177](https://github.com/BTCDecoded/blvm-node/commit/5cafd024b177bd7d3b7568e2ae273ad0a3262124))
- blvm-node: Fix compilation errors after separation of concerns refactoring ([2d3437a870c4](https://github.com/BTCDecoded/blvm-node/commit/2d3437a870c4fb5727bbd5b225865bb698b224b5))
- blvm-node: fix: Update workflow to use correct repository names (bllvm-protocol, bllvm-consensus) ([d94bb9ff1208](https://github.com/BTCDecoded/blvm-node/commit/d94bb9ff1208d8aca9cb1387e049d947d9e40327))
- blvm-node: fix: Add bllvm-consensus checkout to all jobs that need it ([28f69a7eb218](https://github.com/BTCDecoded/blvm-node/commit/28f69a7eb218715a95635b47ee4af3853ae6d8f1))
- blvm-node: Fix compilation errors: resolve 45+ errors in bllvm-node ([8cad52c0cab0](https://github.com/BTCDecoded/blvm-node/commit/8cad52c0cab01ab249933984950464820a66bddf))
- blvm-node: Fix remaining compilation errors: borrow checker, integer literals, and missing imports ([31e669cd2474](https://github.com/BTCDecoded/blvm-node/commit/31e669cd247411a8db5f92e92ed35e5c0ca52600))
- blvm-node: Fix all remaining compilation errors - build now succeeds ([a76c8ed46779](https://github.com/BTCDecoded/blvm-node/commit/a76c8ed467797ab55da6df2cc5e7a4abaf69f1e0))
- blvm-node: Fix Send trait errors in async code - all compilation errors resolved ([f8d442d66b06](https://github.com/BTCDecoded/blvm-node/commit/f8d442d66b0656997d962094534459e57db19404))
- blvm-node: Fix async Send errors - all compilation errors now resolved ([f70050fdc3d4](https://github.com/BTCDecoded/blvm-node/commit/f70050fdc3d44dda0f71f1d355aeee396df40c67))
- blvm-node: Fix all remaining Send trait errors - build now succeeds ([702186ac290d](https://github.com/BTCDecoded/blvm-node/commit/702186ac290d2f6beac8952fe5778e99f1bc3e75))
- blvm-node: Fix await in sync closure - all compilation errors resolved ([dfb7cbf6e5e0](https://github.com/BTCDecoded/blvm-node/commit/dfb7cbf6e5e04ada1498448482f9ff7a32942d4b))
- blvm-node: Fix final Send trait error in server.rs - all compilation errors resolved ([cc8650abc2b2](https://github.com/BTCDecoded/blvm-node/commit/cc8650abc2b214bb0b166ed437fe19fc070402ec))
- blvm-node: Fix MutexGuard held across await in send_to_peer_by_transport - all errors resolved ([4f394794a6a7](https://github.com/BTCDecoded/blvm-node/commit/4f394794a6a71d1e7b549e82d06dfc7bee2adace))
- blvm-node: Fix remaining compilation errors: TcpConnection fields and U256 type ([4c557bab4f29](https://github.com/BTCDecoded/blvm-node/commit/4c557bab4f29e71c750975281b16bd6785b692f3))
- blvm-node: Fix syntax error in blockchain.rs - all compilation errors resolved ([f550f27212af](https://github.com/BTCDecoded/blvm-node/commit/f550f27212afe73456c795fa57f641b647041f37))
- blvm-node: fix: remove trailing whitespace in storage/mod.rs ([9e521e5ac0f5](https://github.com/BTCDecoded/blvm-node/commit/9e521e5ac0f597afef0aadac2f08fb193c103852))
- blvm-node: fix(network): use correct IPv6 methods for local address detection ([9aa528117da3](https://github.com/BTCDecoded/blvm-node/commit/9aa528117da39ecb1b1be9a0c64d6aa213182076))
- blvm-node: fix(tests): fix async await and TransportAddr type issues in tests ([9de1b479fadf](https://github.com/BTCDecoded/blvm-node/commit/9de1b479fadf26befdb0e0fbbbebd9f24e444835))
- blvm-node: fix(tests): fix remaining test errors - RpcServer instance methods, Arc mutability, and peer_manager access ([6e4a83b22698](https://github.com/BTCDecoded/blvm-node/commit/6e4a83b226986ceea7c7d6e893b3c677b8ae9aff))
- blvm-node: fix: add bip158 feature flag and format code ([e406a520a9b4](https://github.com/BTCDecoded/blvm-node/commit/e406a520a9b4186fe819c025b8755de98cd5bf81))
- blvm-node: fix(tests): fix test_active_connection_limit logic and test_network_manager_send_to_peer expectations ([ac9979abe69a](https://github.com/BTCDecoded/blvm-node/commit/ac9979abe69a672aa9bc7894fffae9559b8c9f6c))
- blvm-node: fix: add missing std::net::IpAddr qualifier ([d86eea578474](https://github.com/BTCDecoded/blvm-node/commit/d86eea57847490f10296ac5334b7327a45bbfc5d))
- blvm-node: fix: replace deprecated calculate_tx_id, add sigop feature, format code ([bbb2a30df544](https://github.com/BTCDecoded/blvm-node/commit/bbb2a30df544148aa6dcbe9ab4d905028efcaf18))
- blvm-node: fix: fix all clippy warnings - unused variables, unreachable patterns, unused imports ([4e235668fff5](https://github.com/BTCDecoded/blvm-node/commit/4e235668fff5725f806f2c17388dbac24cb78fe9))
- blvm-node: fix: fix remaining unused variables ([c74b96714d32](https://github.com/BTCDecoded/blvm-node/commit/c74b96714d3247e5af3feca3b955e612bca45c6b))
- blvm-node: fix: fix all remaining verbose unused variables ([884c0f26e73e](https://github.com/BTCDecoded/blvm-node/commit/884c0f26e73e28ac04302ba6be8bcfeab7abb307))
- blvm-node: Fix compilation errors: align quinn versions and update API for quinn 0.10 ([c97395c6cdf0](https://github.com/BTCDecoded/blvm-node/commit/c97395c6cdf008590b8614bfc2f0f014b742aab4))
- blvm-node: Fix all compilation errors: BIP70 imports, node tests, property tests ([4917851339de](https://github.com/BTCDecoded/blvm-node/commit/4917851339dec69e83dcf778294faeffee3bca87))
- blvm-node: Fix CI issues: unused variables, stratum-v2 test module structure, rustfmt ([a08f0ba60f40](https://github.com/BTCDecoded/blvm-node/commit/a08f0ba60f40d2ffaeacff4e9bdafd839cdc0f97))
- blvm-node: Fix rustfmt: move common module declaration outside cfg block ([86bfb11e6de2](https://github.com/BTCDecoded/blvm-node/commit/86bfb11e6de24a0092bde93fb0defa32f816782d))
- blvm-node: Fix failing tests: use valid Ed25519 keys, remove block_on, handle RPC errors gracefully ([0941724e34c7](https://github.com/BTCDecoded/blvm-node/commit/0941724e34c798aedc9d05d4c775df792c8daf23))
- blvm-node: Fix clippy warnings (use {e} format) and test_timestamp_cleanup (wait 1 second) ([eeb90bc6b05b](https://github.com/BTCDecoded/blvm-node/commit/eeb90bc6b05b5ac0209dd261879e06dc141754cc))
- blvm-node: Fix clippy warnings: use {e} format strings, fix unnecessary casts, fix dandelion test ([ff058b9fd346](https://github.com/BTCDecoded/blvm-node/commit/ff058b9fd34658d35cc335e4cd831f1b8cf0cefd))
- blvm-node: Fix dandelion test (enable dandelion), fix comparison errors (remove >= 0 on u64) ([80c3235cc682](https://github.com/BTCDecoded/blvm-node/commit/80c3235cc682dabde9554cf0c4372926c6822a60))
- blvm-node: Fix dandelion test: use with_policies to enable dandelion ([da8549f7edb8](https://github.com/BTCDecoded/blvm-node/commit/da8549f7edb8c0a97fbbc7a7bee650799836dc9e))
- blvm-node: Fix dandelion test: use max_stem_hops=0 to fluff on second call ([77a781fd2cb0](https://github.com/BTCDecoded/blvm-node/commit/77a781fd2cb0db7d54ed70e2f4aaa27c3205f354))
- blvm-node: Fix: remove non-existent compute_merkle_root_from_hashes and cached_hash field ([4ee0e8fb0d6b](https://github.com/BTCDecoded/blvm-node/commit/4ee0e8fb0d6b7d5ad7a2e476c0a3af53a2696d4d))
- blvm-node: Fix clippy: change target >= u64::MAX to target == u64::MAX ([d68a6660d8af](https://github.com/BTCDecoded/blvm-node/commit/d68a6660d8af7a4fc133d205cc3926345bd13ba0))
- blvm-node: Fix compilation errors: API changes, borrow checker, Send trait issues ([a9e137d6c3ce](https://github.com/BTCDecoded/blvm-node/commit/a9e137d6c3ce2bce145908207468416000f4f62a))
- blvm-node: Fix clippy warnings ([d33c95e6c720](https://github.com/BTCDecoded/blvm-node/commit/d33c95e6c720ac15d8cf20630f5e57f8626c20ac))
- blvm-node: Fix compilation errors from workflow logs ([5b7c806c8fa5](https://github.com/BTCDecoded/blvm-node/commit/5b7c806c8fa504e7b632e62352ea68f77007e473))
- blvm-node: Fix duplicate Default implementation for ParallelBlockValidator ([089b4b33a66c](https://github.com/BTCDecoded/blvm-node/commit/089b4b33a66c93791ec70e6af8083383afe4fe08))
- blvm-node: Fix RPC server tests: parse String response to Value ([20669d99def6](https://github.com/BTCDecoded/blvm-node/commit/20669d99def6c87fbd04aaeca272f10a687b1fd7))
- blvm-node: Fix rpc_routing_tests: parse JSON string response before indexing ([edd6549258e1](https://github.com/BTCDecoded/blvm-node/commit/edd6549258e1827a01b3709498b5e8a2250b488a))
- blvm-node: Fix feature_flags_reflection_tests: parse JSON string response before indexing ([c3b3237da928](https://github.com/BTCDecoded/blvm-node/commit/c3b3237da928bab76547b4bcf1ae5523e3d410cd))
- blvm-node: Fix hanging test: change async test to sync test ([39bcce8273d2](https://github.com/BTCDecoded/blvm-node/commit/39bcce8273d25a74f9311949bf96282fbd39a204))
- blvm-node: Fix hanging test: remove nested runtime in async test ([7cd5920448be](https://github.com/BTCDecoded/blvm-node/commit/7cd5920448be94fd7401bad079a53f6cf87057fc))
- blvm-node: Fix hanging test: add timeout and use dynamic port ([9e156f54ed96](https://github.com/BTCDecoded/blvm-node/commit/9e156f54ed9617271c83f260a466ebb477066dc3))
- blvm-node: Fix send_to_peer to return Ok for non-existent peers ([c06e84e61dc9](https://github.com/BTCDecoded/blvm-node/commit/c06e84e61dc9f01ec8be2f9eebaee08d1318ca83))
- blvm-node: fix: resolve critical MutexGuard-across-await issues and convert to tokio::sync::Mutex ([7deb22ddc5c6](https://github.com/BTCDecoded/blvm-node/commit/7deb22ddc5c6ebb267be6217af4b31a260b77292))
- blvm-node: fix: Resolve remaining compilation errors ([ac2620c0762a](https://github.com/BTCDecoded/blvm-node/commit/ac2620c0762a3e83ec5da54b917b58e27e19eaf2))
- blvm-node: fix: Resolve hyper::Error conversion issue ([609d1705bc28](https://github.com/BTCDecoded/blvm-node/commit/609d1705bc28bfbd83550bd7fec81c6b22f6b8a1))
- blvm-node: fix: Use expect() for Response::builder() error handling ([aef7155d6480](https://github.com/BTCDecoded/blvm-node/commit/aef7155d6480e1f3eb9d5605bb2ad0f4fc33d512))
- blvm-node: Fix compilation errors: Update for production feature type changes ([60879dbdab41](https://github.com/BTCDecoded/blvm-node/commit/60879dbdab416793fa3229c70c8f91c29ec4541c))
- blvm-node: fix: add ctv feature pass-through from bllvm-protocol ([f7f34e4a8ef1](https://github.com/BTCDecoded/blvm-node/commit/f7f34e4a8ef125d878af15660ecffc7278a3fcc3))
- blvm-node: fix: use write() instead of lock() for RwLock in iroh address handling ([587ea5ce66c7](https://github.com/BTCDecoded/blvm-node/commit/587ea5ce66c71de92bc26115f839c5fc28e2da31))
- blvm-node: Fix network manager tests for multi-threaded runtime ([97c9ea462a26](https://github.com/BTCDecoded/blvm-node/commit/97c9ea462a26218cc322a0fa68d5adab2b328a73))
- blvm-node: fix: add missing tracing::info import in relay.rs ([c79786191de7](https://github.com/BTCDecoded/blvm-node/commit/c79786191de762e5bf6d50b822092fa2e298ea39))
- blvm-node: Fix test isolation issues for Redb database ([f5f484eedc0b](https://github.com/BTCDecoded/blvm-node/commit/f5f484eedc0b94f1fb671c918697e55e59e456e5))
- blvm-node: Fix remaining test failures in bllvm-node ([11e705c56bf8](https://github.com/BTCDecoded/blvm-node/commit/11e705c56bf8a4e023402be0c58a72a5a08786f6))
- blvm-node: Fix mempool test to match actual implementation behavior ([920fcc83df3d](https://github.com/BTCDecoded/blvm-node/commit/920fcc83df3dbb455a8fb7b9dad1dad984b89a5d))
- blvm-node: Fix overflow bug in calculate_work_from_bits ([29829b321b4b](https://github.com/BTCDecoded/blvm-node/commit/29829b321b4bf37561dd8cb833e1bce456431250))
- blvm-node: Fix all remaining test failures in bllvm-node ([aac168fe8ef2](https://github.com/BTCDecoded/blvm-node/commit/aac168fe8ef2013fb2e5aa01157db1faee6d7349))
- blvm-node: Fix rpc_tests: Initialize chain state for getblocktemplate test ([e469bb812396](https://github.com/BTCDecoded/blvm-node/commit/e469bb8123967d6b7b14e73b1e67395be762f60b))
- blvm-node: Fix storage_tests: Use multi-threaded tokio runtime for all tests ([6aaa06d9dac2](https://github.com/BTCDecoded/blvm-node/commit/6aaa06d9dac2b754eab8983f91c036f5c324e00e))
- blvm-node: Fix test failures: RedbTree iteration, TxIndex hash calculation, Node storage Arc handling ([6cd01228e85e](https://github.com/BTCDecoded/blvm-node/commit/6cd01228e85e58d067231bb3a5c047f7c9f5f48a))
- blvm-node: fix: make IPC module Unix-only to support Windows cross-compilation ([c30f1634825b](https://github.com/BTCDecoded/blvm-node/commit/c30f1634825b5c7fcb1ca2fc73cc8892938e7ad6))
- blvm-node: fix: remove non-existent governance config field access ([1e57b2e05364](https://github.com/BTCDecoded/blvm-node/commit/1e57b2e053644197e489366e85370d9adf28eda4))
- blvm-node: fix: make IPC protocol available on all platforms, conditionally compile client usage ([d8bcd05cefbf](https://github.com/BTCDecoded/blvm-node/commit/d8bcd05cefbf0e85258bd40fde719ab2fc6364a3))
- blvm-node: fix: disable mimalloc for Windows cross-compilation ([6a401b96e063](https://github.com/BTCDecoded/blvm-node/commit/6a401b96e0632281012099201106efae8b86ded8))
- blvm-node: fix: make all optional dependencies conditional for Windows cross-compilation ([ef44ff5b081a](https://github.com/BTCDecoded/blvm-node/commit/ef44ff5b081a9b0b7ae3fd86cf1360b9407b26f4))
- blvm-node: fix: pin dependencies to exact versions for release ([fcf244c2ae27](https://github.com/BTCDecoded/blvm-node/commit/fcf244c2ae27e32a371fe307e460e1d99dc4bfde))
- blvm-node: fix: resolve merge conflict markers in config/mod.rs ([41af2d1bf525](https://github.com/BTCDecoded/blvm-node/commit/41af2d1bf5259a491afbd9bd1994705fe6271bd0))
- blvm-node: fix: resolve remaining merge conflict marker in NodeConfig Default ([18ec0190588e](https://github.com/BTCDecoded/blvm-node/commit/18ec0190588e5970964c041a3ea47e494c4c8d31))
- blvm-node: Fix compilation errors and test failures ([ea53aeba8d56](https://github.com/BTCDecoded/blvm-node/commit/ea53aeba8d565e3a8e2eea9d8020248da7d12d47))
- blvm-node: fix: remove underscore prefix from keep_filters parameter ([16f0792f7fde](https://github.com/BTCDecoded/blvm-node/commit/16f0792f7fdeb87a8073edbc08a6e16ad5e4f9fc))
- blvm-node: fix: Add missing info import in network/fibre.rs ([fb60115460df](https://github.com/BTCDecoded/blvm-node/commit/fb60115460df9f2e90244f3454737d892bd555c3))
- blvm-node: Fix formatting: add trailing newlines ([5d2195d6dc38](https://github.com/BTCDecoded/blvm-node/commit/5d2195d6dc380f98391a13503b968a784eaede77))
- blvm-node: Fix version determination to only match package version ([179bcfd76501](https://github.com/BTCDecoded/blvm-node/commit/179bcfd7650142710ec71ccd72090afeffcf934e))
- blvm-node: Fix version extraction: use grep instead of awk ([63529a6007bc](https://github.com/BTCDecoded/blvm-node/commit/63529a6007bc69ac87e19173e9901c13e90c87e7))
- blvm-node: Fix clippy, fmt, and audit issues; add Kani verify step to CI ([07a17a83c788](https://github.com/BTCDecoded/blvm-node/commit/07a17a83c788cd937f40e4d883cf8f56813ee9d5))
- blvm-node: Fix cargo-audit version compatibility with Rust 1.88.0 ([d059be22da1e](https://github.com/BTCDecoded/blvm-node/commit/d059be22da1e4a76e0c642530415b2d53d130cc4))
- blvm-node: Fix Kani jobs flag in bllvm-node CI ([5a89c03c3402](https://github.com/BTCDecoded/blvm-node/commit/5a89c03c340207bd313f16106210564afdd1b846))
- blvm-node: Fix build job to use 'builds' runner ([0a6746d53f4c](https://github.com/BTCDecoded/blvm-node/commit/0a6746d53f4cde5ab14b5f3768fbc009d8be9dec))
- blvm-node: Fix: Add workflow_dispatch to build and release job conditions ([45f02204e8be](https://github.com/BTCDecoded/blvm-node/commit/45f02204e8beb8f1a64b8e159baa83e85186e1b8))
- blvm-node: Fix: Handle 'crate already exists' error gracefully ([74cfd389db0a](https://github.com/BTCDecoded/blvm-node/commit/74cfd389db0a92ae53dfe8827f099c74ffb5d7b4))
- blvm-node: Fix: Restructure conditional expressions to avoid shell syntax errors ([48dea04b877b](https://github.com/BTCDecoded/blvm-node/commit/48dea04b877be3a4125f5c7c09a3447db36b4c4b))
- blvm-node: Fix: Update Collect build metadata condition for skip_tests ([f33fd40874d6](https://github.com/BTCDecoded/blvm-node/commit/f33fd40874d6d8078eebc4e7059436bda2e650a9))
- blvm-node: Fix: Avoid shell syntax errors in version determination ([4d74cade701c](https://github.com/BTCDecoded/blvm-node/commit/4d74cade701cc8a4dfda30c32b506467916a97bc))
- blvm-node: Fix: Add [skip ci] and REPO_ACCESS_TOKEN to version commit ([535057e521f6](https://github.com/BTCDecoded/blvm-node/commit/535057e521f6fbd5043546839501c1a4d4611f43))
- blvm-node: Fix release workflow: don't commit crates.io dependency changes ([42148366b5ba](https://github.com/BTCDecoded/blvm-node/commit/42148366b5ba802a3ec20e864bcface7788549d3))
- blvm-node: Fix YAML syntax: remove emoji causing parsing error ([84dec260d51d](https://github.com/BTCDecoded/blvm-node/commit/84dec260d51dce2695761216e048ea495917731b))
- blvm-node: Fix YAML: quote step name with colon ([24349a0a4a5d](https://github.com/BTCDecoded/blvm-node/commit/24349a0a4a5dc7dd1fe45476bbc8d6d6aec810bd))
- blvm-node: Fix CI workflow PATH issues and update dependencies ([35118c906174](https://github.com/BTCDecoded/blvm-node/commit/35118c9061741e5935eb69a002d4725b0365cf7a))
- blvm-node: Fix compilation errors and test failures ([3bc8fcf6ea12](https://github.com/BTCDecoded/blvm-node/commit/3bc8fcf6ea12ade02b8744d6d81918b9cd451efd))
- blvm-node: Fix test and benchmark compilation errors ([7c2f1aea8897](https://github.com/BTCDecoded/blvm-node/commit/7c2f1aea8897458c5f8744b340c108d56514df0b))
- blvm-node: Fix compilation errors in bllvm-node ([ed1397c5c574](https://github.com/BTCDecoded/blvm-node/commit/ed1397c5c57445ef8ce9c87d7c2319bcf3303790))
- blvm-node: Fix total_supply variable name ([533bf675975b](https://github.com/BTCDecoded/blvm-node/commit/533bf675975b2da28239b4e9cc4e822dec157e4e))
- blvm-node: Fix remaining compilation errors ([7d7646d08907](https://github.com/BTCDecoded/blvm-node/commit/7d7646d08907f3c277b40afc0306ec6c5163c0ea))
- blvm-node: Fix clippy warnings and formatting ([b5920f633389](https://github.com/BTCDecoded/blvm-node/commit/b5920f63338999b99fc27ebc2e52d95dc5ef7ff7))
- blvm-node: Fix attribute syntax for dead_code allow ([3efdcc8d37c1](https://github.com/BTCDecoded/blvm-node/commit/3efdcc8d37c13b7521c604e6cf3e9e93f3c69e78))
- blvm-node: Fix refutable pattern error and unused variable warnings ([869f01f6d706](https://github.com/BTCDecoded/blvm-node/commit/869f01f6d706a148c3c299e240086a1f6da91f29))
- blvm-node: Fix verify job skip condition - remove ${{ }} wrapper ([8c42fe5451c9](https://github.com/BTCDecoded/blvm-node/commit/8c42fe5451c9b323bbed2c9f3ceec8519d0d8ce1))
- blvm-node: Fix all clippy errors and compilation issues ([18ab586b1882](https://github.com/BTCDecoded/blvm-node/commit/18ab586b1882b52d7c4e4034ed839cacfc2f6621))
- blvm-node: Fix remaining clippy errors: while let loop and filter_map ([e8752a73ca56](https://github.com/BTCDecoded/blvm-node/commit/e8752a73ca56590cb6f9f16a535406e9a9d00ec4))
- blvm-node: Fix final clippy errors: to_string allow, while let loop, loop never loops ([067753c79a48](https://github.com/BTCDecoded/blvm-node/commit/067753c79a481d03e3f2ab7ca38d5659fe92b8ca))
- blvm-node: Fix to_string allow attribute ([2471366d9484](https://github.com/BTCDecoded/blvm-node/commit/2471366d948439bb26247a00a0f37dc67dba9900))
- blvm-node: Fix final clippy error: use &Path instead of &PathBuf ([176479957432](https://github.com/BTCDecoded/blvm-node/commit/1764799574321dca5c3bcd663ff325054825bc9f))
- blvm-node: Fix compilation errors and clippy format string warnings ([63cda44868ea](https://github.com/BTCDecoded/blvm-node/commit/63cda44868ea76f49b0361a074faa136740c3622))
- blvm-node: Fix formatting in dns_seeds.rs ([153fc8f5b23e](https://github.com/BTCDecoded/blvm-node/commit/153fc8f5b23ee87e0680889720ac7b106bcdeae2))
- blvm-node: Fix remaining clippy format string warnings ([5cdbae0e95dc](https://github.com/BTCDecoded/blvm-node/commit/5cdbae0e95dc1c925cb659a894353d1890cdfd1a))
- blvm-node: Fix all remaining clippy format string warnings ([84ac690517d8](https://github.com/BTCDecoded/blvm-node/commit/84ac690517d8da1e1373c03c3918f93114e6a907))
- blvm-node: Fix remaining format strings in network and tests ([ecc6bb55fb7b](https://github.com/BTCDecoded/blvm-node/commit/ecc6bb55fb7b119b90774d0a481970f76caf615f))
- blvm-node: Fix write! macros in transport.rs ([999623ad0128](https://github.com/BTCDecoded/blvm-node/commit/999623ad01287edb373ace83ae83e18d1efa1883))
- blvm-node: Fix version auto-increment to check crates.io and find available version ([b80cc6b77aa8](https://github.com/BTCDecoded/blvm-node/commit/b80cc6b77aa849cb525349873daa817f401cfd5d))
- blvm-node: Fix format strings in test files by extracting expressions ([b08beac7602e](https://github.com/BTCDecoded/blvm-node/commit/b08beac7602e8a68d5fba48e1ef56debd50570e7))
- blvm-node: Fix final format string warnings ([9b527b98a97d](https://github.com/BTCDecoded/blvm-node/commit/9b527b98a97d7bc7a0fa122df1f6355ed2285a46))
- blvm-node: Fix all remaining clippy errors ([ed04e5b09ff2](https://github.com/BTCDecoded/blvm-node/commit/ed04e5b09ff28d8a0cf2c2fdd95406077e378b03))
- blvm-node: Fix remaining clippy issues ([3e68fcb5a889](https://github.com/BTCDecoded/blvm-node/commit/3e68fcb5a889effba6617a4156986f1f8eea3cbf))
- blvm-node: Fix doc indentation and test unused Result ([c03a03ca02a2](https://github.com/BTCDecoded/blvm-node/commit/c03a03ca02a2c8fbe4cd50e4661488eb224cb122))
- blvm-node: Fix version check to use cargo index in Determine version step ([7513fd2cb6e5](https://github.com/BTCDecoded/blvm-node/commit/7513fd2cb6e57fbed10fb31a137a1ea545e6d26c))
- blvm-node: Fix compilation errors ([d0b5058c90f8](https://github.com/BTCDecoded/blvm-node/commit/d0b5058c90f8fbb39da4127349024ae81671af57))
- blvm-node: Fix clippy uninlined_format_args in convert-bitcoin-core-config ([0662f3407ab3](https://github.com/BTCDecoded/blvm-node/commit/0662f3407ab3ff9559cc314d3d7ad17476ad5c8c))
- blvm-node: Fix proof tier categorization for unwind_bounds constants ([2304fee7fb71](https://github.com/BTCDecoded/blvm-node/commit/2304fee7fb7165a21655f87cb44df23035931325))
- blvm-node: Fix Kani proof compilation errors in bllvm-node ([afa414f8578d](https://github.com/BTCDecoded/blvm-node/commit/afa414f8578db7eefa6d8abca28faa5ffbfe7883))
- blvm-node: Fix remaining Kani proof compilation errors ([02fee48d998f](https://github.com/BTCDecoded/blvm-node/commit/02fee48d998f5798509c5f51d95d94dd724e16ec))
- blvm-node: fix: Use local path dependency for bllvm-protocol to access fibre module ([ea4c821779bf](https://github.com/BTCDecoded/blvm-node/commit/ea4c821779bf7c1844b5933fe76526ba20a64be1))
- blvm-node: fix: Restore published crate dependency with patch override for local dev ([b0b18a63eb17](https://github.com/BTCDecoded/blvm-node/commit/b0b18a63eb1766d5c586fedb17dd362629639980))
- blvm-node: Fix clippy warnings and use inexact version for bllvm-protocol ([9b3a4cb098ea](https://github.com/BTCDecoded/blvm-node/commit/9b3a4cb098ead8b0f59792a38d0c89100a53ef66))
- blvm-node: Fix clippy to exclude tests (standard practice) ([50c3ec2a8d0b](https://github.com/BTCDecoded/blvm-node/commit/50c3ec2a8d0bd6eb52c6f1a395251c454f0041a4))
- blvm-node: Fix release pipeline: Comment out patch section instead of removing ([672b2e2ee1c1](https://github.com/BTCDecoded/blvm-node/commit/672b2e2ee1c191f8fd93fc6a8d0f762c987135c8))
- blvm-node: Fix type annotation error when zmq feature is disabled ([9f77aea38bb8](https://github.com/BTCDecoded/blvm-node/commit/9f77aea38bb802847a06a4b782965dd27826b777))
- blvm-node: Fix formatting and clippy warnings ([cf99a0672a1e](https://github.com/BTCDecoded/blvm-node/commit/cf99a0672a1e23b067775ba3841b5debc56cc1f1))
- blvm-node: Fix fibre feature compilation issues ([5e9a616c4a66](https://github.com/BTCDecoded/blvm-node/commit/5e9a616c4a66d473ac3b156234c3a557397748ef))
- blvm-node: Fix duplicate FibreConfig import ([059f436cf19f](https://github.com/BTCDecoded/blvm-node/commit/059f436cf19fcc38ac1ae8f8a4b1da4862e55222))
- blvm-node: Fix setup job to not leave dependency directories behind ([65abe2edf0db](https://github.com/BTCDecoded/blvm-node/commit/65abe2edf0dbb54f90b4522c11c22326d28e3087))
- blvm-node: Fix edge case test in bip21_comprehensive_tests ([caa0c9c3df90](https://github.com/BTCDecoded/blvm-node/commit/caa0c9c3df90b7251ce42e06b6ca89b322b1dda2))
- blvm-node: Fix test warnings, clippy issues, and ensure all tests pass per file/subsystem ([551f6c4b91ce](https://github.com/BTCDecoded/blvm-node/commit/551f6c4b91ce04d4189a3777d4c934051e7a5192))
- blvm-node: Fix test compilation errors and update documentation ([7c88492b51b2](https://github.com/BTCDecoded/blvm-node/commit/7c88492b51b2115e725f96ed7aab76efe2add2e6))
- blvm-node: Fix IBD header sync and implement iterative header download ([ac05d0f0305b](https://github.com/BTCDecoded/blvm-node/commit/ac05d0f0305b24690735fe2c615c616d8fadf7fe))
- blvm-node: Fix height 0 storage and peer index bounds in header sync ([0cc61bda7e14](https://github.com/BTCDecoded/blvm-node/commit/0cc61bda7e142434c5fa9d4c12ca7ac007632d99))
- blvm-node: fix: pruning, connect_block, UTXO commitments client, bllvm typos ([70c0890e01b6](https://github.com/BTCDecoded/blvm-node/commit/70c0890e01b6f799c8a60e50da90c071ecedc591))
- blvm-node: fix: pin rustc-hash for bindgen compatibility ([e9cc71fc7caf](https://github.com/BTCDecoded/blvm-node/commit/e9cc71fc7caf14290e6ecadc3ecf1c6af2b7c9c5))
- blvm-node: fix(node): RocksDB 0.24, P2P parity, IPC length codec ([0ad590a22ca2](https://github.com/BTCDecoded/blvm-node/commit/0ad590a22ca23caa6b783c28efcd9c97782dc4b5))
- blvm-node: fix(blvm-node): build with rest-api and iroh; relax regex for toolchains ([e4912c4d3b63](https://github.com/BTCDecoded/blvm-node/commit/e4912c4d3b633701ee2ca74443c2390eb61d38cb))
- blvm-node: Fix compilation errors for all-features build ([e69ce34bbe8e](https://github.com/BTCDecoded/blvm-node/commit/e69ce34bbe8ef8e17eaecc82c9c4017bb662b10f))
- blvm-node: fix(test): read Full<Bytes> REST bodies via BodyExt::collect ([47e8805c1a8d](https://github.com/BTCDecoded/blvm-node/commit/47e8805c1a8d329a77a34bd4a6f0a09d70a0764a))
- blvm-node: fix(network): AddrV2 TCP adapter + correct mainnet magic for wire ([c97edd086b19](https://github.com/BTCDecoded/blvm-node/commit/c97edd086b19b757060c52cdc193ad5b3420990d))
- blvm-node: fix(storage): pre-register RocksDB CF names used by rocksdb_tests [skip_fuzz] ([5aa30e3157b1](https://github.com/BTCDecoded/blvm-node/commit/5aa30e3157b1d72830bb2037a3a9cf9cf7beab0c))
- blvm-node: fix(utxo-commitments): safe get_peer_ids sync bridge + multi_thread tests [skip_fuzz] ([0d1c393809d4](https://github.com/BTCDecoded/blvm-node/commit/0d1c393809d4aca5b308306d6f180476d5e8756a))
- blvm-node: fix(ibd): parallel download liveness and feeder ordering deadlocks ([f684b3967ac4](https://github.com/BTCDecoded/blvm-node/commit/f684b3967ac49763a33516c3d87a2e31524b1057))
- blvm-node: fix(storage): remove forced 4-thread floor for RocksDB parallelism on weak hardware ([23852eb35422](https://github.com/BTCDecoded/blvm-node/commit/23852eb354226068ca3cd1b23e782617726c7b37))
- blvm-node: fix(ibd): add retire-lag backpressure to prevent pending_log OOM on 16 GiB hosts ([94ba74980ba6](https://github.com/BTCDecoded/blvm-node/commit/94ba74980ba65649730656b5da90db68d0b501a0))
- blvm-node: fix(ibd): switch retire backpressure from block-lag to pending-ops, fix BPS regression ([d50aebc86039](https://github.com/BTCDecoded/blvm-node/commit/d50aebc86039e274d354d00e8bd573571df3d32f))
- blvm-node: fix(ibd): restore peer binding in ChunkAssigner to fix 10x BPS regression ([05af974a2901](https://github.com/BTCDecoded/blvm-node/commit/05af974a2901ee1006d6ce3f9f5772de6f364403))
- blvm-node: fix(ibd): stop retire from scanning huge pending logs each block ([3e2a99be13e9](https://github.com/BTCDecoded/blvm-node/commit/3e2a99be13e92a892334fe30c6571447d4dd7aad))
- blvm-node: fix: expose maybe_evict for IBD bench; narrow tokio features; tidy mempool tests ([0ba5bb532ac7](https://github.com/BTCDecoded/blvm-node/commit/0ba5bb532ac747ea98ca9c54cc691d4a1b4352d6))
- blvm-node: fix(tests): pruning + backend interchangeability after default redb removed ([5e178bbc3db1](https://github.com/BTCDecoded/blvm-node/commit/5e178bbc3db1b74a218efb84f16efac8d7bd467c))
- blvm-node: fix: add version = "0.6.7" to tidesdb git dep for cargo publish [skip_tests] [skip_docs] [skip_fuzz] [skip_verify] ([40b4ac8006fe](https://github.com/BTCDecoded/blvm-node/commit/40b4ac8006fed968d53239e10e78db553f3c0e98))
- blvm-node: fix: add --allow-dirty to cargo publish and clean up check-version step ([d6a190505bf4](https://github.com/BTCDecoded/blvm-node/commit/d6a190505bf4edbb7ae5fe9b42b6d72d30d257b3))
- blvm-node: fix: skip cargo publish verification compile with --no-verify ([d1820e60748d](https://github.com/BTCDecoded/blvm-node/commit/d1820e60748dc8cb2cb47dc54b7a02dd904a5440))
- blvm-node: fix: add attestations/id-token write perms to release job ([c6e539a64e9d](https://github.com/BTCDecoded/blvm-node/commit/c6e539a64e9da4ca6836dfb30a4dffa598644284))
- blvm-node: fix: remove duplicate permissions block in release job ([98ec18facca7](https://github.com/BTCDecoded/blvm-node/commit/98ec18facca75a0e27fda15221629c6754117153))
- blvm-node: fix: treat already-published version as failure in publish step ([e2fdf19c0d74](https://github.com/BTCDecoded/blvm-node/commit/e2fdf19c0d74c9e13d0acda8219e5e7d81c200bf))
- blvm-node: fix: bump version directly in Cargo.toml, add hard verification before publish ([6dd21f1b22f4](https://github.com/BTCDecoded/blvm-node/commit/6dd21f1b22f4c264381edbe3a0235b9dbdea477e))
- blvm-node: fix(windows): resolve Windows cross-compile errors in blvm-node ([194ed09dfcbd](https://github.com/BTCDecoded/blvm-node/commit/194ed09dfcbd733d66f1a949babc0e5ffeaede04))
- blvm-node: fix(windows): gate unix-only IPC code; move dashmap to universal deps ([93449dcae727](https://github.com/BTCDecoded/blvm-node/commit/93449dcae7270cf5869478edf98b22c9023ce853))
- blvm-node: fix: restore sysinfo dep accidentally dropped in dashmap move ([74c8d979ff4e](https://github.com/BTCDecoded/blvm-node/commit/74c8d979ff4ee85eeb7cacbcbc3dacc1046d8dba))
- blvm-node: fix: make sysinfo an optional dep; activate via feature ([0c8cb110af19](https://github.com/BTCDecoded/blvm-node/commit/0c8cb110af193f522edf498681fcbceb36676ee3))
- blvm-node: fix: make zeromq optional dep; activate via zmq feature ([856636a6427d](https://github.com/BTCDecoded/blvm-node/commit/856636a6427df03a5bf144e0c889c8e8ad97fdf5))
- blvm-node: fix: clippy and fmt ([7f28f735135e](https://github.com/BTCDecoded/blvm-node/commit/7f28f735135e4a093110e41dce8557767a878488))
- blvm-node: fix: resolve coordinator livelock when pipeline backlog exceeds next_prefetch_height ([2162ac645b86](https://github.com/BTCDecoded/blvm-node/commit/2162ac645b862fea126a1fed27260fa7b3007b87))
- blvm-node: fix(ibd): validation pipeline, UTXO flush, ram tier; integration test fixes ([6755115621f4](https://github.com/BTCDecoded/blvm-node/commit/6755115621f440394ccd25d10b60c4f6fad1b11e))
- blvm-node: fix(tests): use valid_transaction() in test_mempool_manager [skip_docs] [skip_verify] [skip_fuzz] ([1eb18ecb0f86](https://github.com/BTCDecoded/blvm-node/commit/1eb18ecb0f86880cbd6ed2f0b6acd7a6090f4905))
- blvm-node: fix(rpc): add missing server_arc field in RpcManager::with_quinn initializer [skip_docs] [skip_verify] [skip_fuzz] ([164e522c1d54](https://github.com/BTCDecoded/blvm-node/commit/164e522c1d54e58edb7d114e4088bacf78b52bcd))
- blvm-node: fix: link sysinfo + reqwest on Windows (was only under cfg(unix)) ([31a78b264126](https://github.com/BTCDecoded/blvm-node/commit/31a78b2641263fefbf8489bbf93c927120bac5db))
- blvm-node: fix(tests): add ModuleManifest.downloads to test structs ([f736859e79cd](https://github.com/BTCDecoded/blvm-node/commit/f736859e79cd67c3c300989277133f54cd5174cd))
- blvm-node: fix(modules): default module subprocess KV backend to sled for RocksDB/Redb ([a162acc1600a](https://github.com/BTCDecoded/blvm-node/commit/a162acc1600ab7faca4aa206616f6a68959a64a9))
- blvm-node: fix(ci): detect working linker instead of hardcoded lld ([b524284d212b](https://github.com/BTCDecoded/blvm-node/commit/b524284d212b9ef1eea0d42729262fcbc97a021b))
- blvm-node: fix(node): mainnet IBD auto-LAN prefer and WAN single-peer parallel sync ([6369af9f6e85](https://github.com/BTCDecoded/blvm-node/commit/6369af9f6e85cdffe37c0bcda5cacb65d658a711))
- blvm-node: fix(node): audit remediation for IBD, RPC, storage, and transport ([8e1ca842bb54](https://github.com/BTCDecoded/blvm-node/commit/8e1ca842bb548a568d44a6a7f4d8a786c3863e89))
- blvm-node: fix(transport): derive Debug on NoServerCertVerification for rustls ServerCertVerifier [no ci] ([90afb878e83b](https://github.com/BTCDecoded/blvm-node/commit/90afb878e83b1cef4d1fa80f9501907d52a6740a))
- blvm-node: fix(ci): remove blank needs entry left by build-dev removal [no ci] ([7d4a43900204](https://github.com/BTCDecoded/blvm-node/commit/7d4a439002044f0a87a8043cc7491d224c3f417d))
- blvm-node: fix(ci): remove dangling needs..result guard left by build-dev removal [no ci] ([eddb0cc4d266](https://github.com/BTCDecoded/blvm-node/commit/eddb0cc4d266c1a4fcda2f850720a47660a69b49))
- blvm-node: fix(node): audit hardening, dep minimization, and storage rename ([c1616362133f](https://github.com/BTCDecoded/blvm-node/commit/c1616362133f69c7f0885daf9f6bc11ff183d1a7))
- blvm-node: fix(node): use published BIP54 deployment helper for crates.io CI ([7006884fc390](https://github.com/BTCDecoded/blvm-node/commit/7006884fc3908d379ffdfba807a466dde60feb36))
- blvm-node: fix(node): restore bip54_deployment_for_network via protocol re-export ([d21c8f1920d6](https://github.com/BTCDecoded/blvm-node/commit/d21c8f1920d6072ddfbe8f2867df73623a3c94df))
- blvm-node: fix(build): resolve --no-default-features compile errors and add audit.toml ([39ab20e26196](https://github.com/BTCDecoded/blvm-node/commit/39ab20e26196226684eb63fe7bfea031c568d427))
- blvm-node: fix(quinn): gate outbound TLS client config off production feature ([ab0267c09e8c](https://github.com/BTCDecoded/blvm-node/commit/ab0267c09e8c463809da7288196a29e5abc3dd55))
- blvm-node: fix(node): annotate handle_version_received for protocol-verification builds ([d695298712d3](https://github.com/BTCDecoded/blvm-node/commit/d695298712d3dd74ab6c227e21ea412bb2fcace6))
- blvm-node: fix(ibd): enable assume-valid, graceful shutdown, and faster defaults ([8de25449d940](https://github.com/BTCDecoded/blvm-node/commit/8de25449d94044e91e34fc7b90306500d39577b1))
- blvm-node: fix(ci): refresh blvm-spec cache and apply rustfmt ([9485f2de50ca](https://github.com/BTCDecoded/blvm-node/commit/9485f2de50cab3773d9c278007a3a2650ca4afb6))
- blvm-node: fix(verify): annotate calculate_checksum with explicit spec name + ensures ([85c176e7dfb7](https://github.com/BTCDecoded/blvm-node/commit/85c176e7dfb70fdd84ac7b1028cd7e0466a5073f))
- blvm-node: fix(build): gate io-uring and IBD engine file I/O for Windows cross-compile ([d27a5a4a3801](https://github.com/BTCDecoded/blvm-node/commit/d27a5a4a380128bd2e55ca39224a028b994e39c8))
- blvm-node: fix(deps): require blvm-consensus >=0.1.26 for 10-arg connect_block_ibd ([c4c892a76fac](https://github.com/BTCDecoded/blvm-node/commit/c4c892a76fac6e62291be9d536bc82664a0bd204))
- blvm-node: fix(test): mesh_ipc_proxy_test uses ModuleIpcHandle after IPC refactor ([2930d8745142](https://github.com/BTCDecoded/blvm-node/commit/2930d8745142b06b6de57c730a5d6a3e2311d2f2))
- blvm-node: fix(rpc): create data dir before savemempool writes mempool.dat ([8d43a0bcb017](https://github.com/BTCDecoded/blvm-node/commit/8d43a0bcb0177fb13c8a59277a29bd134c898a70))
- blvm-node: fix: edition 2024 compile fixes and dependency alignment ([fb49b5b0ff9d](https://github.com/BTCDecoded/blvm-node/commit/fb49b5b0ff9d4c075ba158f0025bc2cfb6e40b0c))
- blvm-node: fix(core-import): LevelDB chainstate, mixed index safety, default block reuse ([578d2ab32ddd](https://github.com/BTCDecoded/blvm-node/commit/578d2ab32ddd87477f0f0f79fff13e51b4bbc982))
- blvm-node: fix(ibd): drain DEL tombstone backlog that wedged pending-ops cap ([3dcdb0c452d0](https://github.com/BTCDecoded/blvm-node/commit/3dcdb0c452d0a26686276721fb3989bd94c947b0))
- blvm-node: fix: address blvm#6 lower-severity IBD and RPC CLI findings ([b9eb07681b61](https://github.com/BTCDecoded/blvm-node/commit/b9eb07681b61e213eecb6002036f9e252dfdf1cd))
- blvm-node: fix(ibd): complete validation at effective_end_height (tip off-by-one) ([5eecf744b3c1](https://github.com/BTCDecoded/blvm-node/commit/5eecf744b3c16c859e75f27f2e993b5199fbe90e))
- blvm-node: fix(ibd): unblock shutdown flush paths and satisfy clippy -D warnings ([ae281ece447b](https://github.com/BTCDecoded/blvm-node/commit/ae281ece447b6706d662942ca11a27ccf7c43c1f))
- blvm-node: fix(test): isolate block pipeline integration tests from global state ([42b77cddfe04](https://github.com/BTCDecoded/blvm-node/commit/42b77cddfe04ad7689f8d27b3bb4c203f203cd08))
- blvm-node: fix(node): parallel IBD sync, post-IBD tip follow, and network/RPC fixes ([9ed2aa56b271](https://github.com/BTCDecoded/blvm-node/commit/9ed2aa56b271964ab10b2aead3dbc01a99332df0))
- blvm-node: fix(test): chunk assigner bootstrap gate and rustfmt ([37936e6a79e7](https://github.com/BTCDecoded/blvm-node/commit/37936e6a79e7e59f44fe9a613c596ad83bf32592))
- blvm-node: fix(test): align fork reorg tests with storage-derived connect height ([9ff9aa19fd1f](https://github.com/BTCDecoded/blvm-node/commit/9ff9aa19fd1f538e8ba23f3e31732e9d86fab59e))
- blvm-node: fix(test): deterministic block times in fork reorg mining ([9149cab140b5](https://github.com/BTCDecoded/blvm-node/commit/9149cab140b5b7cfef9c0ad59ffd1495c71a7293))
- blvm-node: fix(test): regtest_mine_sync storage-derived connect height ([3a751a650b19](https://github.com/BTCDecoded/blvm-node/commit/3a751a650b196e5ec4ec5a8f65791859eaac68d1))
- blvm-node: fix(test): align sync_coordinator valid-block test with connect height ([bd739b99b66b](https://github.com/BTCDecoded/blvm-node/commit/bd739b99b66beb567ba1b9eab4fa9b4a0233a4ed))
- blvm-node: fix(windows): gate libc sysconf calls behind unix + libc feature ([f09a464aeb9f](https://github.com/BTCDecoded/blvm-node/commit/f09a464aeb9f51267d21f304a5c29365bd0ee93b))
- blvm-node: fix(ibd): seed BIP113 recent headers from blockstore at validation start ([ac6c91ec92df](https://github.com/BTCDecoded/blvm-node/commit/ac6c91ec92dfddddbc9ee4e1b247f3e794ef11d9))
- blvm-node: fix(ibd): unblock single-chunk retry when peer exclude deadlocks workers ([a85049798c5c](https://github.com/BTCDecoded/blvm-node/commit/a85049798c5c8b16dc609a6cc2bb0382c7d485b5))
- blvm-node: fix(ibd): resume gap downloads and wait for peer reconnect ([84a0f740efd7](https://github.com/BTCDecoded/blvm-node/commit/84a0f740efd7ed240c15e052085c6ff584be5b44))
- blvm-node: fix(ibd): assign next-height chunk when max_ahead is zero ([8c47c88dc337](https://github.com/BTCDecoded/blvm-node/commit/8c47c88dc337cf3495f922bb2acdc473bb8a02e7))
- blvm-node: fix(ibd): avoid mutex self-deadlock in chunk assigner get_work ([9277be533c9a](https://github.com/BTCDecoded/blvm-node/commit/9277be533c9aceb2351f0d2ac097ec26524db851))
- blvm-node: fix(release): align defaults and fix Windows dep resolution ([b5d9aaefbf22](https://github.com/BTCDecoded/blvm-node/commit/b5d9aaefbf22b33c0c530f64660b363ce9a54434))
- blvm-node: fix(ci): pin ed25519/pkcs8 for iroh defaults and restore nix/libc ([8dd93686f48a](https://github.com/BTCDecoded/blvm-node/commit/8dd93686f48a0ecd1996b7c773a6b30db8ea9964))
- blvm-node: fix(ci): satisfy clippy and tests for expanded default features ([3dc763cfff56](https://github.com/BTCDecoded/blvm-node/commit/3dc763cfff561732de268e46abfdd80d70d8fad7))
- blvm-node: fix(ci): repair dandelion tests and iroh roundtrip on defaults ([21d85db81934](https://github.com/BTCDecoded/blvm-node/commit/21d85db819340dac9fda3181fdf2446a43b3302b))
- blvm-node: fix(test): REST address tests accept base58 on empty chain ([ba0151436107](https://github.com/BTCDecoded/blvm-node/commit/ba01514361079da437e6c7fde70c12c9f1015e31))
- blvm-node: fix(ibd): recover parallel download gaps without multi-minute stalls ([4c53d16f712b](https://github.com/BTCDecoded/blvm-node/commit/4c53d16f712b63670c0b06a8f00a23b669fc19c6))
- blvm-node: fix(ibd): RSS envelope + cut hot-path allocations ([7c0644cab66b](https://github.com/BTCDecoded/blvm-node/commit/7c0644cab66b0134fa5e34a55861299644278d2d))
- blvm-node: fix(ci): rustfmt rawtx/strip_bodies and skip CUDA on Test. ([88efbb2eb725](https://github.com/BTCDecoded/blvm-node/commit/88efbb2eb72525d69a2825a16c00a80cb39aee55))
- blvm-node: fix(ibd): BIP113 MTP window tracks dispatch, not drain (R-365) ([1d12241013ef](https://github.com/BTCDecoded/blvm-node/commit/1d12241013ef8252ba8f9bed65377916f321c312))
- blvm-node: fix(net): answer ban-list messages only when sharing is configured ([210675271fc6](https://github.com/BTCDecoded/blvm-node/commit/210675271fc6c5e942b7db7d3542d9b1b321fc72))
- blvm-node: fix(ibd): rustfmt the checkpoint brace and call jemalloc only where it is linked ([c720e6e9fb0f](https://github.com/BTCDecoded/blvm-node/commit/c720e6e9fb0f441be8c224849fdb0b3fb8825785))
- blvm-node: fix(rpc): export SegWit transaction bytes and witness ids ([e054cc10d885](https://github.com/BTCDecoded/blvm-node/commit/e054cc10d885208c9d8247523ca2f359ebf87380))
- blvm-node: fix(rpc): show transaction ids in BIP145 display order ([b1cc2771e263](https://github.com/BTCDecoded/blvm-node/commit/b1cc2771e2636eb60583b78d7163e9e0b9d59132))
- blvm-node: fix(ibd): keep delivered hole heights hidden while the tip is uncovered ([8a45c36f0c4e](https://github.com/BTCDecoded/blvm-node/commit/8a45c36f0c4e9a369b418d9c62424f04471d1c45))
- blvm-node: fix(node): compile the retire loop and supply relative-lock medians ([80f123c9d53e](https://github.com/BTCDecoded/blvm-node/commit/80f123c9d53e007e75ac94f38d409d7d1f2a2af3))
- blvm-node: fix(node): keep the duplicate-coinbase index until the height-in-coinbase block ([6e9631fc2c93](https://github.com/BTCDecoded/blvm-node/commit/6e9631fc2c9314a7cb8b34044595d04cd84a8126))
- blvm-node: fix(miner): give the coinbase the witness-commitment nonce ([2d78eafcab7a](https://github.com/BTCDecoded/blvm-node/commit/2d78eafcab7a74b967f5d98f1535c5f3ff030c7e))
- blvm-node: fix(miner): expect the coinbase reserved nonce in the witness test ([53cbc9c465e5](https://github.com/BTCDecoded/blvm-node/commit/53cbc9c465e51ff43fbde4da7b004658d75d197b))
- blvm-node: fix(miner): a same-second regtest block must be later than the median ([589df38f17f7](https://github.com/BTCDecoded/blvm-node/commit/589df38f17f7563fcfed63253c5e9fa1c53a9bf2))
- blvm-node: fix(miner): regtest coinbase carries the commitment nonce ([b592aac6a9ac](https://github.com/BTCDecoded/blvm-node/commit/b592aac6a9ace4077feb84787979f2085b879f5b))
- blvm-node: fix(node): check required bits against stored headers ([c08d7b72e15c](https://github.com/BTCDecoded/blvm-node/commit/c08d7b72e15ceba74cc87a1121177088c6f1f4d7))
- blvm-node: fix(ci): use REPO_ACCESS_TOKEN for release tags when workflows change ([649cd49dd11c](https://github.com/BTCDecoded/blvm-node/commit/649cd49dd11c04dae8e7eaf0af6632d888ce4065))
- blvm-node: fix(mining): index genesis before regtest generatetoaddress ([d212f7a804b6](https://github.com/BTCDecoded/blvm-node/commit/d212f7a804b69bbb834a7c266c672cd9606432ed))
- blvm-node: fix(rpc): make ping RPC actually send pings to all peers ([5952c93aca15](https://github.com/BTCDecoded/blvm-node/commit/5952c93aca15e5c8948343db1c237bbe33392252))
- blvm-node: fix(rpc): verifychain false failures on chains with spends ([68d77989227d](https://github.com/BTCDecoded/blvm-node/commit/68d77989227d145ce205d9bae9652440363e902b))
- blvm-node: Fix verifychain level 4: consensus disconnect semantics + per-block MTP ([c6c33d4f85cd](https://github.com/BTCDecoded/blvm-node/commit/c6c33d4f85cdc2beec7b0f3c88dddbaa898d0620))
- blvm-node: Fix formatting (trailing space in doc comment + rustfmt) ([9f94ed9cf6d5](https://github.com/BTCDecoded/blvm-node/commit/9f94ed9cf6d5a1048de27b5ba82daf8f77b808b9))
- blvm-node: Fix level 4 rewind: one-pass-per-entry disconnect semantics ([86f8ce02809e](https://github.com/BTCDecoded/blvm-node/commit/86f8ce02809e46112f0c132a6b66df2ed1ec128f))
- blvm-node: Fix: revert Cargo.toml to main, remove trailing space in docstring ([10e608e30c97](https://github.com/BTCDecoded/blvm-node/commit/10e608e30c97f172c1d08a06109af1fd21830177))
- blvm-node: fix(node): encode mined BIP34 heights 1 through 16 as OP_1 through OP_16 ([665308365002](https://github.com/BTCDecoded/blvm-node/commit/665308365002910d1d0ed6bc90e3f2d1c1a0f2de))
- blvm-node: fix(node): use OP_1 for the height-1 coinbase in verifychain tests ([8c25ab56aa17](https://github.com/BTCDecoded/blvm-node/commit/8c25ab56aa17047ba79b0ba462ecdcd60ef745db))
- blvm-node: fix(detection): add testnet4 arms to detect_network and testnet3 alias ([ed52660ee064](https://github.com/BTCDecoded/blvm-node/commit/ed52660ee064e6b295a9d330e92277b0b741d238))
- blvm-node: fix(storage): detect signet_<hash> directories and respect network arg ([53332f56c45b](https://github.com/BTCDecoded/blvm-node/commit/53332f56c45b66a99c27b617e863f0d2e710532f))
- blvm-node: fix(storage): use detect_network_strict in Core block reuse path ([2bdd1d15c508](https://github.com/BTCDecoded/blvm-node/commit/2bdd1d15c508fc2d1ca0e449a73a61cb19d8b891))
- blvm-node: fix(node): reorg on the real fork and use the network subsidy ([cc4867f085ef](https://github.com/BTCDecoded/blvm-node/commit/cc4867f085efce3b588d0c3677c5ab9a396e5ba4))
- blvm-node: fix(storage): register the block_undo table on the redb backend ([de5dac8a74f6](https://github.com/BTCDecoded/blvm-node/commit/de5dac8a74f63a088bca3bf373f51ebc4451dc27))
- blvm-node: fix(storage): cross-check the Core reuse network against marker, folder and node ([8487dbd7bc43](https://github.com/BTCDecoded/blvm-node/commit/8487dbd7bc431d9fab6c806a750fb38c302d15db))
- blvm-node: fix(storage): register the block_index table on the redb backend ([b117c2687f84](https://github.com/BTCDecoded/blvm-node/commit/b117c2687f848c88a2d6639f2b23ed506015820e))
- blvm-node: fix(node): relay witness transactions with their stacks ([0085f26f0c6d](https://github.com/BTCDecoded/blvm-node/commit/0085f26f0c6daee723066aa284086776f618ae4c))
- blvm-node: fix(node): finish the mempool, relay, and RPC behavior the plan locked ([5b3c0d136bbf](https://github.com/BTCDecoded/blvm-node/commit/5b3c0d136bbf681811032c3f79c7334badf81221))
- blvm-node: fix(node): format the relay changes and satisfy clippy ([c6376bf3215d](https://github.com/BTCDecoded/blvm-node/commit/c6376bf3215df4fb45a6fbfa5f90559c89a7bdcc))
- blvm-node: fix(node): submit a mined block at the next height ([78bdc22c9ed9](https://github.com/BTCDecoded/blvm-node/commit/78bdc22c9ed995739c31255f08f9bfa96aa3da27))
- blvm-node: fix(node): keep the tip, honor config, and close the next hunt ([efa0e33a4858](https://github.com/BTCDecoded/blvm-node/commit/efa0e33a48589e2d1a79bb69b1560f6dc5d95228))
- blvm-node: fix(node): stop disconnecting valid relay and honor peer asks ([7750a393d5ab](https://github.com/BTCDecoded/blvm-node/commit/7750a393d5ab127a1eee2bc49b4ac5d71ab44650))
- blvm-node: fix(node): format for CI rustfmt and clear the package fee bump ([a9132b09d030](https://github.com/BTCDecoded/blvm-node/commit/a9132b09d030df899d1ed60f9923e0d3903abdf5))
- blvm-node: fix(node): keep getblocks bodies and isolate append diagnostics ([5685eae75022](https://github.com/BTCDecoded/blvm-node/commit/5685eae750228e0a3b8a2e3f18433ef1fa772393))
- blvm-node: fix(node): cap mempool descendants and mine a block that connects ([8cb87db7df77](https://github.com/BTCDecoded/blvm-node/commit/8cb87db7df779997bb4278080e84ed1d6d2578f8))
- blvm-node: fix(node): follow a reorg, relay witnesses, and keep the active height ([5b93c95a9da2](https://github.com/BTCDecoded/blvm-node/commit/5b93c95a9da24924b18bbd4447030b08732ac0f5))
- blvm-node: fix(node): store the UTXO that was written ([262cfd5cab33](https://github.com/BTCDecoded/blvm-node/commit/262cfd5cab3396c3d77f25db6867622625d4bdad))
- blvm-node: fix(node): admit a future witness spend when the payload is true ([e39e82a1abd1](https://github.com/BTCDecoded/blvm-node/commit/e39e82a1abd1c5e26089bbfc0280a00edbb2a637))
- blvm-node: fix(module): flush decrypted binary before returning in store_decrypted_module ([3c52be804a1a](https://github.com/BTCDecoded/blvm-node/commit/3c52be804a1af609929ff0ef0578d4de4d485a2f))
- blvm-node: fix(rpc): push the witness program length ([f90ba4ba7e73](https://github.com/BTCDecoded/blvm-node/commit/f90ba4ba7e737a505fb1c2bbd20d6e4703b8cf95))
- blvm-node: fix(module): gate WASM CLI-spec registration on unix; fix storage test types ([e34174ec0a1b](https://github.com/BTCDecoded/blvm-node/commit/e34174ec0a1b06ab22d6c923e60380389fd20956))
- blvm-node: fix(node): close the open RPC, payment, and module QA locks ([7c73c23b71b5](https://github.com/BTCDecoded/blvm-node/commit/7c73c23b71b5e475779afb8fe3a4b22c390ed61a))
- blvm-node: fix(rpc): refill the RPC rate limiter from a monotonic clock ([d5079c8d1ba5](https://github.com/BTCDecoded/blvm-node/commit/d5079c8d1ba5ea8b310908ce5e485d5771ce7fd6))
- blvm-node: fix(node): close the confirmed hunt locks for RPC, mempool, and headers ([8fcda11aa0e9](https://github.com/BTCDecoded/blvm-node/commit/8fcda11aa0e94fcf2933e029ff90a58b641c628a))
- blvm-node: fix(node): drop same-type casts of header bits ([5742d1d509a8](https://github.com/BTCDecoded/blvm-node/commit/5742d1d509a83252fdf799641b2de33e03f16b67))
- blvm-node: fix(node): keep the hunt locks inside the existing tests ([f1b9cfaf922a](https://github.com/BTCDecoded/blvm-node/commit/f1b9cfaf922a7ccdfe5cc3d7e7731c037344b2ce))
- blvm-node: fix(rpc): report no tip on submitblock and run the ckpool payout test on mainnet. ([09a652694107](https://github.com/BTCDecoded/blvm-node/commit/09a652694107df6be30780fb0ee019e8f4a81b18))
- blvm-node: fix(rpc): take validateaddress network from the stored chain and check base58 versions ([21ac13b5e95b](https://github.com/BTCDecoded/blvm-node/commit/21ac13b5e95b8125c79e03ca7554acd3264706bc))
- blvm-node: fix(storage): import rocksdb_block_cache_mb into rocksdb_impl ([7fdae4676530](https://github.com/BTCDecoded/blvm-node/commit/7fdae46765300234e9de0d5a29a5ac6455e3423d))
- blvm-node: fix(node): report an uninitialized chain before the parent check ([71b2ada12e34](https://github.com/BTCDecoded/blvm-node/commit/71b2ada12e34616eda63aee013c7089cf38d3ddf))
- blvm-node: fix(node): resolve the rocksdb block-cache helper from its parent module ([d9c9b37e980b](https://github.com/BTCDecoded/blvm-node/commit/d9c9b37e980b68e256726d1b035a63102723ba19))
- blvm-node: fix(node): cap RPC bodies and mempool witness bytes, and report chain errors honestly ([a6944655e19c](https://github.com/BTCDecoded/blvm-node/commit/a6944655e19c33979e14e41fbcd4efa0982016a7))
- blvm-node: fix(node): reject only a transaction larger than the mempool cap ([cb58cc4e333b](https://github.com/BTCDecoded/blvm-node/commit/cb58cc4e333b33cd18f8f2f752da41229874d614))
- blvm-node: fix(node): expect getblockchaininfo to error before a chain is loaded ([4f1be96a65f8](https://github.com/BTCDecoded/blvm-node/commit/4f1be96a65f8980d9d3f149a4d17182df8a0c4f9))
- blvm-node: fix(node): check address networks whenever the chain is known ([cafc63c599e8](https://github.com/BTCDecoded/blvm-node/commit/cafc63c599e8b9af7b7579ff383b3237c04e3d8e))
- blvm-node: fix(rpc): validateaddress fails closed when the chain is unknown ([74e2c8a67c33](https://github.com/BTCDecoded/blvm-node/commit/74e2c8a67c33e8001c42eec5a484cc4712555bbc))
- blvm-node: fix(network): use Bitcoin Core's default signet magic 0a03cf40 ([d8a3467f9aba](https://github.com/BTCDecoded/blvm-node/commit/d8a3467f9abadcd569e0705c40177e791b6002ab))
- blvm-node: fix(node): reject a bad peer frame and keep default relay inside standard policy ([d9c153c77157](https://github.com/BTCDecoded/blvm-node/commit/d9c153c77157262a03734024a89c877cbdd33f0a))
- blvm-node: fix(node): borrow scripts for mempool checks and compact filters ([eddbe74d18d9](https://github.com/BTCDecoded/blvm-node/commit/eddbe74d18d9c42128e44e955261e45db8ceda91))
- blvm-node: fix(node): format the filter and blockstore paths ([9525201a19f1](https://github.com/BTCDecoded/blvm-node/commit/9525201a19f1baea6f7d293db1105fed61c6f674))
- blvm-node: fix(node): derive filter spans and build the GCM nonce by value ([f4130b5da476](https://github.com/BTCDecoded/blvm-node/commit/f4130b5da47617b0070c4492643d68f838b7b9a1))
- blvm-node: fix(node): admit a standard output in the mempool storage tests ([5ae8a95bc9bc](https://github.com/BTCDecoded/blvm-node/commit/5ae8a95bc9bcca3b302bf89e2b79b8662cf7f304))
- blvm-node: fix(node): admit a standard output in the mining mempool tests ([105648386176](https://github.com/BTCDecoded/blvm-node/commit/105648386176337cf890a843fc771751503cf66f))
- blvm-node: fix(node): admit a standard output in the block template tests ([8f0f6f797a95](https://github.com/BTCDecoded/blvm-node/commit/8f0f6f797a951542494a3e541229166acd6ac681))
- blvm-node: fix(node): let the RBF fixtures spend a bare OP_1 ([3d6655d166af](https://github.com/BTCDecoded/blvm-node/commit/3d6655d166af1dc0272cb1e1b14d4966bde603bb))
- blvm-node: fix(node): keep the three default modules when a config table is present ([0cadb229632d](https://github.com/BTCDecoded/blvm-node/commit/0cadb229632d40ea29468340b9881b36521589b7))
- blvm-node: fix(node): keep a cooled peer on the reconnect queue ([2d82337e8513](https://github.com/BTCDecoded/blvm-node/commit/2d82337e85131e3d32b0ed8cc04c929f6b1ee7d5))
- blvm-node: fix(node): read chain coins from the checkpoint and stop repeating the full scan ([7dd7eec30e43](https://github.com/BTCDecoded/blvm-node/commit/7dd7eec30e430d803ca2ba8079856a6463b1c9ec))
- blvm-node: fix(node): reorg the chainstate table when no checkpoint is present ([a83c166250d3](https://github.com/BTCDecoded/blvm-node/commit/a83c166250d308b19288fc7a8417bc77557ad610))
- blvm-node: fix(node): follow a heavier fork without restarting IBD ([001383104836](https://github.com/BTCDecoded/blvm-node/commit/001383104836d3042896fba81de1c8e7207e4be5))
- blvm-node: fix(node): keep bulk IBD peers busy and duplicate a covered front ([a74bde453f26](https://github.com/BTCDecoded/blvm-node/commit/a74bde453f262b08103f72f17dd0b20b30f29fad))
- blvm-node: fix(node): close mempool and template splits with Core ([f7804dcdc253](https://github.com/BTCDecoded/blvm-node/commit/f7804dcdc2535b58e447b98d3c4bb6a77b5b2606))
- blvm-node: fix(node): admit the policy the tests are actually checking ([23ff2493bd75](https://github.com/BTCDecoded/blvm-node/commit/23ff2493bd75da42eb28bea3bd6d688471f6dbc4))
- blvm-node: fix(node): admit the second mempool fixture ([3aada044f765](https://github.com/BTCDecoded/blvm-node/commit/3aada044f765a9f98e6b0cfdf26a58cdbb480902))
- blvm-node: fix(node): price the bare funded spend in testmempoolaccept ([9d9392678ff2](https://github.com/BTCDecoded/blvm-node/commit/9d9392678ff2899ce1ba5ecea27a0480a2132f8d))
- blvm-node: fix(node): import the RocksDB cache helpers into the feature module ([dfb3517e4ed8](https://github.com/BTCDecoded/blvm-node/commit/dfb3517e4ed8af92f89713dfd951664e3932cce4))
- blvm-node: fix(node): stop treating damaged chain data as mainnet ([ae74fd784890](https://github.com/BTCDecoded/blvm-node/commit/ae74fd784890f06742cefc4b85f0d2aa16650c98))
- blvm-node: fix(node): persist mempool witnesses and close shutdown and RBF gaps ([4df7d363a713](https://github.com/BTCDecoded/blvm-node/commit/4df7d363a713c0ee9d6affefc5519cbeed38ff65))
- blvm-node: fix(node): refuse a package when the UTXO lock is busy ([7b923c3b9c87](https://github.com/BTCDecoded/blvm-node/commit/7b923c3b9c871f1edd61b47401f2dc72ff3e18b0))
- blvm-node: fix(node): publish disconnects after a disk reorg ([3b75c6d19050](https://github.com/BTCDecoded/blvm-node/commit/3b75c6d19050bf9fac939898555332217891ea90))
- blvm-node: fix(node): give version-2 compact-block matching the stored witnesses ([fd590f901965](https://github.com/BTCDecoded/blvm-node/commit/fd590f901965c2fb28aa34aa0eb2a71bb1d7a177))
- blvm-node: fix(node): close the confirmed general-QA gaps in storage, peers, and timeouts ([f65919d616a3](https://github.com/BTCDecoded/blvm-node/commit/f65919d616a3b394815ac0a642ef448b9cb5ff78))
- blvm-node: fix(node): ignore a stale addr update for a known peer ([0b8fe68ad884](https://github.com/BTCDecoded/blvm-node/commit/0b8fe68ad88406c182f40f9b4d5865fa57a136f1))
- blvm-node: fix(node): hash each compact-block short id once ([c997e03a8b67](https://github.com/BTCDecoded/blvm-node/commit/c997e03a8b67e6fb0579e5a30e71f59b64bda98e))
- blvm-node: fix(node): keep the compact-block deadline on a repeated hash ([ffd401bf49d8](https://github.com/BTCDecoded/blvm-node/commit/ffd401bf49d87344f78dd706b44fc7a64b129790))
- blvm-node: fix(node): abort the peer read when the peer disconnects ([e7226019fff4](https://github.com/BTCDecoded/blvm-node/commit/e7226019fff46ad3c30b5d8ed9f50a54cdfeb0b9))
- blvm-node: fix(node): drop connection-rate violations after the window ([7cee709398f4](https://github.com/BTCDecoded/blvm-node/commit/7cee709398f487908fdcc0ac642903b7f18e58fc))
- blvm-node: fix(node): cap inbound TCP connections at three per address ([ca0b77e3e9f0](https://github.com/BTCDecoded/blvm-node/commit/ca0b77e3e9f016d06113590896a667b55a925efd))
- blvm-node: fix(node): use standard raw-tx codes and the operator mempool file ([206c5a402cc4](https://github.com/BTCDecoded/blvm-node/commit/206c5a402cc49e5515256b4890f739bfed925124))
- blvm-node: fix(node): confine module processes and close the reviewed trust gaps ([6230a225e259](https://github.com/BTCDecoded/blvm-node/commit/6230a225e2592211be4f1a32395441a4844f7808))
- blvm-node: fix(node): commit one storage update in one LMDB transaction ([427210deb75f](https://github.com/BTCDecoded/blvm-node/commit/427210deb75ffd470c654603ad2b1ac25e9b45c9))
- blvm-node: fix(node): use the consensus BIP68 version gate in the mempool ([c2fadbbaa72e](https://github.com/BTCDecoded/blvm-node/commit/c2fadbbaa72e911eda7c9ab427096b295a79d501))
- blvm-node: fix(node): honor Core listen=0 and drop unread config fields ([0427d9025ac3](https://github.com/BTCDecoded/blvm-node/commit/0427d9025ac3f652d5502464765146bebabfffdf))
- blvm-node: fix(dandelion): jitter per-tx stem timeout to prevent timing-based origin inference ([7c1a3b5434fb](https://github.com/BTCDecoded/blvm-node/commit/7c1a3b5434fbbe7bea544e0ceb697b8e99520777))
- blvm-node: fix(node): apply BIP90 version floors when storing headers ([98c81df6f7f9](https://github.com/BTCDecoded/blvm-node/commit/98c81df6f7f9eb15bfb604969422b93017097e71))
- blvm-node: fix(node): keep header sync on the next peer ([ca478f20d9cf](https://github.com/BTCDecoded/blvm-node/commit/ca478f20d9cff64b82ea8a28bdab87b2976025ee))
- blvm-node: fix(node): hash the wire header without parsing the block ([462a88f1c6d3](https://github.com/BTCDecoded/blvm-node/commit/462a88f1c6d3a5345921be6f6bc5bb00de80a4ce))
- blvm-node: fix(node): stop cloning a witness list the connect path ignores ([e82c45c5bc26](https://github.com/BTCDecoded/blvm-node/commit/e82c45c5bc26421210e484c72b9d80dc3de7a6ff))
- blvm-node: fix(node): probe confirmed bodies with a key check ([9aed64eb9938](https://github.com/BTCDecoded/blvm-node/commit/9aed64eb9938c1f9ed3c6baa75eacca7e568c862))
- blvm-node: fix(node): serialize only the duplicate-coinbase heights ([a9cae821d57b](https://github.com/BTCDecoded/blvm-node/commit/a9cae821d57b4c579c95198f9633bd26b73faf61))
- blvm-node: fix(node): move a delivered block to its only receiver ([5e231196aa03](https://github.com/BTCDecoded/blvm-node/commit/5e231196aa03c586899265e0c8b15f661f805adf))
- blvm-node: fix(node): log the body probe startup already stored ([bc0aa1d50065](https://github.com/BTCDecoded/blvm-node/commit/bc0aa1d500651eafaca9f78dfd78796c31e7317a))
- blvm-node: fix(node): return the connected UTXO set without cloning it ([9fe6dcdb59f3](https://github.com/BTCDecoded/blvm-node/commit/9fe6dcdb59f3b05cf70c74a38efc2c610d47a0b4))
- blvm-node: fix(node): keep the next header peer after a short batch ([01f5e92b33f2](https://github.com/BTCDecoded/blvm-node/commit/01f5e92b33f2eae51d1c369012ec53ac97283e7b))
- blvm-node: fix(node): read a stored testnet3 name as testnet ([105178de6752](https://github.com/BTCDecoded/blvm-node/commit/105178de6752c54db92ba286fca215f9483778ae))
- blvm-node: fix(node): reject a Core coin height that does not fit in u32 ([5ce137c9b256](https://github.com/BTCDecoded/blvm-node/commit/5ce137c9b256186a6696dc1016288f54112036df))
- blvm-node: fix(node): ask the next header peer from the last slot ([87478dac54fc](https://github.com/BTCDecoded/blvm-node/commit/87478dac54fcc3aa02cf6388b76a085a94564cc7))
- blvm-node: fix(node): refuse startup when a commitment marker is present ([895b1fc5d9ba](https://github.com/BTCDecoded/blvm-node/commit/895b1fc5d9baac646f599da48b1a4dd0f8669013))
- blvm-node: fix(node): drop body-dup heights behind the download window ([cf83a688a80e](https://github.com/BTCDecoded/blvm-node/commit/cf83a688a80e8be0437633eca42a824cb81ba878))
- blvm-node: fix(node): commit the tip update in one transaction ([7db0266a23d7](https://github.com/BTCDecoded/blvm-node/commit/7db0266a23d793a3d47b28ab3b08696cff8323ca))
- blvm-node: fix(node): drop the custom tx index when asked ([2c87836887c1](https://github.com/BTCDecoded/blvm-node/commit/2c87836887c1553b069b29d24cf1a9216c99f447))
- blvm-node: fix(node): move the owned block into fork choice ([d813c00a5f0a](https://github.com/BTCDecoded/blvm-node/commit/d813c00a5f0a4292a492f7ad0a993a708ec56560))
- blvm-node: fix(node): drop local-gap misses behind the cursor ([64a22982c1f2](https://github.com/BTCDecoded/blvm-node/commit/64a22982c1f26fb7fe6bf857c49ce4d731b357b4))
- blvm-node: fix(node): estimate a block before the bridge lock ([68393b0fbdb8](https://github.com/BTCDecoded/blvm-node/commit/68393b0fbdb88c460a90916e4c1951bd7f5249b4))
- blvm-node: fix(node): give a slow peer the last tile of a short window ([63134b5cd4e1](https://github.com/BTCDecoded/blvm-node/commit/63134b5cd4e1d9fe3394ecb999f078fd1d80f0fb))
- blvm-node: fix(node): keep one ancestor list for a header batch ([84977b6c65ec](https://github.com/BTCDecoded/blvm-node/commit/84977b6c65ecfd75544e4bb24517d65f10f78203))
- blvm-node: fix(node): drop skipped block hashes behind the cursor ([8eccf3fd45c1](https://github.com/BTCDecoded/blvm-node/commit/8eccf3fd45c132f94dcb01fd743641f4275dba46))
- blvm-node: fix(node): forget a GetData hash when the request is cancelled ([0813a988f0dc](https://github.com/BTCDecoded/blvm-node/commit/0813a988f0dc166169284cad4113d86f7136485c))
- blvm-node: fix(node): index the undo log once per block ([d44da012eb7d](https://github.com/BTCDecoded/blvm-node/commit/d44da012eb7d9ef9d1045f4d71311f8a282d79d8))
- blvm-node: fix(node): read smaps once per memory report ([29d0350f706d](https://github.com/BTCDecoded/blvm-node/commit/29d0350f706dc845a9ed4e53f55f247238d0991f))
- blvm-node: fix(node): build the output cache on the connect worker ([3578416e3bca](https://github.com/BTCDecoded/blvm-node/commit/3578416e3bca61d19d59409cb1ed3e6301eb1a8f))
- blvm-node: fix(node): do not let detected LAN peers exclude WAN peers ([630d38459829](https://github.com/BTCDecoded/blvm-node/commit/630d384598292de2cc3544f21bfc2d7ebf2dc053))
- blvm-node: fix(node): top up the roster when a pin does not restrict download ([441e00a2325e](https://github.com/BTCDecoded/blvm-node/commit/441e00a2325eadcc670e45313b84c83de80e30ad))
- blvm-node: fix(node): import a 0.14 coin as its unspent outputs ([27ed11da630a](https://github.com/BTCDecoded/blvm-node/commit/27ed11da630a685946dfc141be096b7ddf8b1648))
- blvm-node: fix(module): publish ban-list share and receive events ([18fce9ff2bbb](https://github.com/BTCDecoded/blvm-node/commit/18fce9ff2bbbad503130b63fde8f7f65082f3939))
- blvm-node: fix(node): make fuzz, landlock, and clippy match the CI contract ([e0692df0f365](https://github.com/BTCDecoded/blvm-node/commit/e0692df0f3652785986cb5f1322b111ea20e5f5a))
- blvm-node: fix(node): keep Iroh peer identity behind the iroh feature ([1fb07de1201b](https://github.com/BTCDecoded/blvm-node/commit/1fb07de1201bd8a9fb4e873eaca9c6627ea4cf43))
- blvm-node: fix(node): close module IPC connections when the server task stops ([2b55450fb1c0](https://github.com/BTCDecoded/blvm-node/commit/2b55450fb1c0c638c347afe26fd93d3ca43e7811))
- blvm-node: fix(node): publish the storage fence before the node crate ([92aaeb01ca88](https://github.com/BTCDecoded/blvm-node/commit/92aaeb01ca88fd7974db280c2f8d5ea782d3ddc8))
- blvm-node: fix(node): keep Landlock in the Linux build ([9918c7a7379d](https://github.com/BTCDecoded/blvm-node/commit/9918c7a7379d16437350df45f10c97b120be19bc))
- blvm-node: fix(node): install a module release whose module.toml lags the tag ([778423d6504e](https://github.com/BTCDecoded/blvm-node/commit/778423d6504e774b06740fd87837e7dab1b52187))
- blvm-node: fix(node): close mempool, IBD, and storage holes from the QA pass ([982ef1cde1d0](https://github.com/BTCDecoded/blvm-node/commit/982ef1cde1d07e14c72c86f91e0b320b76271a39))
- blvm-node: fix(node): replace by the incremental relay fee in standard mode ([05e3e1402723](https://github.com/BTCDecoded/blvm-node/commit/05e3e1402723c7b69498d656ef3bec7f1315a5be))
- blvm-node: fix(node): keep a reorg out of fee-history failures ([19c16de0472c](https://github.com/BTCDecoded/blvm-node/commit/19c16de0472c54376674eb9c50a3c86c613208c8))
- blvm-node: fix(module): accept every in-flight timer acknowledgement ([4922e38951ca](https://github.com/BTCDecoded/blvm-node/commit/4922e38951cac5ff337c2bdd8d779d219a6724f6))
- blvm-node: fix(node): apply the configured fee floor in conservative RBF ([d29ecfbf7476](https://github.com/BTCDecoded/blvm-node/commit/d29ecfbf7476d79061e6170f7364c73847be270e))
- blvm-node: fix(node): restore a failed reorg and bound peer intake ([76f2b437ceed](https://github.com/BTCDecoded/blvm-node/commit/76f2b437ceed005da0d5b26365b06e952e6d4cc8))
- blvm-node: fix(node): connect a submitted sibling at its parent's height ([148f75f66fec](https://github.com/BTCDecoded/blvm-node/commit/148f75f66fecfc754e6098126fdaa043ac4c68bf))
- blvm-node: fix(node): grind the side-block submit until it meets the regtest target ([70b8562522b5](https://github.com/BTCDecoded/blvm-node/commit/70b8562522b53dce01ba0435211252a44f156a91))
- blvm-node: fix(node): reject a compact-filter length that overflows ([9096b8414777](https://github.com/BTCDecoded/blvm-node/commit/9096b8414777f8718de1264ba9ac81dcd00d1dfc))
- blvm-node: fix(node): keep module config out of the spawn log ([140bbeb9f984](https://github.com/BTCDecoded/blvm-node/commit/140bbeb9f98479b5bed1feb83824b98a56c79d57))
- blvm-node: fix(node): do not treat a manifest key as a module publisher ([277cf3b8c663](https://github.com/BTCDecoded/blvm-node/commit/277cf3b8c6638df974e9566e1adf49588199b1ba))
- blvm-node: fix(node): reject a module handshake the node did not issue ([d0649ea0bba2](https://github.com/BTCDecoded/blvm-node/commit/d0649ea0bba23e59b42c0c51568a6e00960f69b5))
- blvm-node: fix(node): move iroh to 1.0 so hickory 0.25 leaves the tree ([851dc32e1363](https://github.com/BTCDecoded/blvm-node/commit/851dc32e13633b07996a63bd930ca7b143fe076f))
- blvm-node: fix(node): resume header sync when stored chainwork meets the floor ([a0b483ba48d6](https://github.com/BTCDecoded/blvm-node/commit/a0b483ba48d67dbf11055a473ae216d98274d60a))
- blvm-node: fix(node): give the no-commitment retire loop its engine handle ([1a28c1181d34](https://github.com/BTCDecoded/blvm-node/commit/1a28c1181d3407bc44851ae6562c6a8d91359dcb))
- blvm-node: fix(node): publish the fee block sequence before the count is visible ([cb3903decda3](https://github.com/BTCDecoded/blvm-node/commit/cb3903decda3529ce7d4620679435272574c3ef7))
- blvm-node: fix(node): issue module ids only where the IPC handle exists ([2ed076cf2338](https://github.com/BTCDecoded/blvm-node/commit/2ed076cf23389a28ca95855ab442d6b3ecdb6cc9))
- blvm-node: fix(node): construct NodeConfig without the private seed flag ([f248b9cf4384](https://github.com/BTCDecoded/blvm-node/commit/f248b9cf4384391ad7b1d6a225345b4383c10abb))
- blvm-node: fix(node): refuse a private address for a public HTTP host ([530c25a670c2](https://github.com/BTCDecoded/blvm-node/commit/530c25a670c2a1cefe4ff8e5dd86f12acfb27ee8))
- blvm-node: fix(node): name deployment profiles and drop dirs from the node build ([03ee384da69a](https://github.com/BTCDecoded/blvm-node/commit/03ee384da69a1cab7080e1c843d2f35a8acd4b31))
- blvm-node: fix(node): load the local profile when no config file is present ([c5fa30ecaf12](https://github.com/BTCDecoded/blvm-node/commit/c5fa30ecaf1204e4abf33131e66eecedaa1d0143))
- blvm-node: fix(node): print the default fee line without unwrap_or_else ([0aa240eb6767](https://github.com/BTCDecoded/blvm-node/commit/0aa240eb67678d62fc1747ab8df0ac1b572c6281))
- blvm-node: fix(node): pin rand 0.8.6 ([f8b8d79ce4a5](https://github.com/BTCDecoded/blvm-node/commit/f8b8d79ce4a52b4e879d89867d0d57ec0a5c2616))
- blvm-node: fix(node): format the default fee line ([173df0ca3f56](https://github.com/BTCDecoded/blvm-node/commit/173df0ca3f56637f2481d0235523994957475ed6))
- blvm-node: fix(node): pin quinn 0.11.12 ([827089ae71a3](https://github.com/BTCDecoded/blvm-node/commit/827089ae71a3821a74360d1ed75cd51e5700f4d8))
- blvm-node: fix(node): pass the assume-valid burial flag into IBD connect ([604993d07cc6](https://github.com/BTCDecoded/blvm-node/commit/604993d07cc6bdb294795e31213540710584de00))
- blvm-node: fix(node): notify systemd when the RPC port binds ([9e1c2a5c1a68](https://github.com/BTCDecoded/blvm-node/commit/9e1c2a5c1a689493b0e5d162ac50745f946f6862))
- blvm-node: fix(node): collapse pruning to one keep_blocks window ([997d413125b1](https://github.com/BTCDecoded/blvm-node/commit/997d413125b13cc90f110134ff67d53a1d3c1ab8))
- blvm-node: fix(node): retire the legacy IBD UTXO path and set weak-hardware floors ([a2f68c49cd89](https://github.com/BTCDecoded/blvm-node/commit/a2f68c49cd8914b626ef74b2d37c260c0cf6f44b))
- blvm-node: fix(node): rotate a file log at UTC midnight or 200 MiB ([3a42c193533b](https://github.com/BTCDecoded/blvm-node/commit/3a42c193533bdb90f92914d9fe0168a67a75dc12))
- blvm-node: fix(node): stop a refused checkpoint seed from holding the UTXO tail ([37d48b3a01ad](https://github.com/BTCDecoded/blvm-node/commit/37d48b3a01adc30670ea88ab694314885b48b9b0))
- blvm-node: fix(node): cap unspendable outputs and announce a duplicate txid ([d0d5c2bff5d3](https://github.com/BTCDecoded/blvm-node/commit/d0d5c2bff5d3155412fea28465c1a3d2d9b91494))
- blvm-node: fix(node): report the OP_RETURN script limit admission uses ([7a03ca0f364e](https://github.com/BTCDecoded/blvm-node/commit/7a03ca0f364ee7b3f1f0459760334d16882ee516))
- blvm-node: fix(node): bound refused-seed retries and the IBD memory caps ([b236f5cabdc0](https://github.com/BTCDecoded/blvm-node/commit/b236f5cabdc07799c289559d011ed893ea68537b))
- blvm-node: fix(node): bound the seed writer, export scratch, and the IBD caps ([6ee885a22b2a](https://github.com/BTCDecoded/blvm-node/commit/6ee885a22b2a7ce4d13bbf05aaf6b585c1594f58))
- blvm-node: fix(node): put the seed import docs back on the function ([4a5ee538de34](https://github.com/BTCDecoded/blvm-node/commit/4a5ee538de3436bc23a531bff6e8be968d3e807b))
- blvm-node: fix(node): stop prefetch workers when a peer semaphore is missing ([f9cd5ddc4cc4](https://github.com/BTCDecoded/blvm-node/commit/f9cd5ddc4cc49a8c47a8f4c9bcc16796495e2f8f))
- blvm-node: fix(node): join the UTXO compacter threads on shutdown ([68416d6879ee](https://github.com/BTCDecoded/blvm-node/commit/68416d6879ee20166b022b8b48796772586f251e))
- blvm-node: fix(node): do not import a partial heed3 scan twice ([17da33a8ae13](https://github.com/BTCDecoded/blvm-node/commit/17da33a8ae13c84b010fa2908c2ee29158fc33ba))
- blvm-node: fix(node): scale the feeder byte cap with the session height ([072520c5e61e](https://github.com/BTCDecoded/blvm-node/commit/072520c5e61e4b9fb1c71e2ebe6a8e84e1b93225))
- blvm-node: fix(node): wait 30 seconds before retrying a heavier fork ([827a6e8638bc](https://github.com/BTCDecoded/blvm-node/commit/827a6e8638bcf4706f595e929e8828105ed2a36b))
- blvm-node: fix(node): skip jemalloc calls in the IBD scoreboard under test ([cf1e76c2887a](https://github.com/BTCDecoded/blvm-node/commit/cf1e76c2887abf5141f924d338a95c053f716620))
- blvm-node: fix(node): return a snapshot open error instead of no snapshot ([b0e56125420e](https://github.com/BTCDecoded/blvm-node/commit/b0e56125420efbfc81d7cd141d2aff361c433c91))
- blvm-node: fix(node): do not treat a muhash read error as a missing hash ([906df05cde5e](https://github.com/BTCDecoded/blvm-node/commit/906df05cde5e0581edb7f27a4d2ea163c508e306))
- blvm-node: fix(node): finish a snapshot journal when a later connect step fails ([f9049df7fb19](https://github.com/BTCDecoded/blvm-node/commit/f9049df7fb1979b63062ebe8d800bb1324ecbd25))
- blvm-node: fix(node): store the memory-set coins before moving the tip ([3904fc7b6d3b](https://github.com/BTCDecoded/blvm-node/commit/3904fc7b6d3b923e7d9493b5d11520a3899ce01b))
- blvm-node: fix(node): apply a chainstate undo in one batch before the tip moves ([a32039c6c8a2](https://github.com/BTCDecoded/blvm-node/commit/a32039c6c8a20c516c4dcd0bb0031cd44ceaa9ce))
- blvm-node: fix(node): stop startup when snapshot recovery fails ([6b7df61a1237](https://github.com/BTCDecoded/blvm-node/commit/6b7df61a1237bbdf23233cc04df81c1c0989f7e1))
- blvm-node: fix(node): test the refused-checkpoint catch-up stop ([86c990d1023d](https://github.com/BTCDecoded/blvm-node/commit/86c990d1023d0e95bc7adc80bcd7c241fa312ce9))
- blvm-node: fix(node): do not reconnect to a permanently banned peer ([892af5bfd0d4](https://github.com/BTCDecoded/blvm-node/commit/892af5bfd0d4f118eab13131fc1e7dd651d7adfd))
- blvm-node: fix(node): write a reopened UTXO table at its allocated offset ([7be67c82edc8](https://github.com/BTCDecoded/blvm-node/commit/7be67c82edc8ca382f1525c6ddd37bac034f4b5b))
- blvm-node: fix(node): resume from the checkpoint at or below the block tip ([f9ab02c06d69](https://github.com/BTCDecoded/blvm-node/commit/f9ab02c06d69fef09e77e55e234d4d6aaeab0b0d))
- blvm-node: fix(node): keep published modules on a frozen sandbox generation ([29836950a643](https://github.com/BTCDecoded/blvm-node/commit/29836950a643668a0ef41d1919269f2c3f0d3f2f))
- blvm-node: fix(node): stop a failed IBD session from leaving workers and packages behind ([6892a0113b42](https://github.com/BTCDecoded/blvm-node/commit/6892a0113b42ee6fed8ad1a3a0a6f00be9ef28ba))
- blvm-node: fix(node): pass the reorder cap into the resume-gap inject test ([6f634b76b402](https://github.com/BTCDecoded/blvm-node/commit/6f634b76b4021dd4bf3c630d94b8dbeccecb3fe9))
- blvm-node: fix(node): refresh the tracing interest cache in the spawn-log test ([62b197d579c0](https://github.com/BTCDecoded/blvm-node/commit/62b197d579c087397c240bedea3ba60b01c4e017))
- blvm-node: fix(node): capture the module spawn log with the fmt subscriber ([fd2210a1f405](https://github.com/BTCDecoded/blvm-node/commit/fd2210a1f405c71ad2c9e1e5d4916388d536852c))
- blvm-node: fix(node): check the module spawn error for leaked config ([990607b62715](https://github.com/BTCDecoded/blvm-node/commit/990607b62715b9032fca04209d747f15293401c3))
- blvm-node: fix(node): format the spawn error without Debug on the process ([c126aafa7e16](https://github.com/BTCDecoded/blvm-node/commit/c126aafa7e164d42f668e601474e1c16bfe54270))
- blvm-node: fix(node): set the GC fence before validation passes the checkpoint ([73e6e6d24d3c](https://github.com/BTCDecoded/blvm-node/commit/73e6e6d24d3c7c9168ca34e553f43944412930e0))
- blvm-node: fix(http): harden module-http address resolution (#48) ([ad0a8756e6b0](https://github.com/BTCDecoded/blvm-node/commit/ad0a8756e6b066065859ac4a904468c494d6e308))
- blvm-node: fix(http): reject NAT64-embedded private addresses and check http(s) proxies ([b1a28c5f72d8](https://github.com/BTCDecoded/blvm-node/commit/b1a28c5f72d8a96f1fcd66b0ee959a14a95a60f4))
- blvm-node: fix(node): do not remap LMDB while a transaction can see it ([feeccb56913e](https://github.com/BTCDecoded/blvm-node/commit/feeccb56913e09a4f0b6b08e27d9a76dce05395a))
- blvm-node: fix(node): drop the unused legacy IBD UTXO flush ([649cd9632bff](https://github.com/BTCDecoded/blvm-node/commit/649cd9632bff329163f2f1641f2e7af045a54ab0))
- blvm-node: fix(node): name the engine coin tip with a commit file ([923adae14467](https://github.com/BTCDecoded/blvm-node/commit/923adae1446745981cb0b4d712e351683f65915b))
- blvm-node: fix(node): keep the Landlock ruleset open through module spawn ([190edcdffa60](https://github.com/BTCDecoded/blvm-node/commit/190edcdffa60dad9a28c1a7bea1b0d452df839ef))
- blvm-node: fix(module): route IPC replies and events through one reader ([3f329dd2a690](https://github.com/BTCDecoded/blvm-node/commit/3f329dd2a6901416b1650184e3361a42c36b16fb))
- blvm-node: fix(module): bind native manifest grants to the IPC instance id ([a3e76e7a893b](https://github.com/BTCDecoded/blvm-node/commit/a3e76e7a893b8616e7caef37d0428fbda5b6a152))
- blvm-node: fix(module): bind the session IPC test socket under /tmp ([3aae53fe8766](https://github.com/BTCDecoded/blvm-node/commit/3aae53fe8766a411e9131735310de75638f526c2))
- blvm-node: fix(config): default blvm-zmq to one endpoint ([0d103105526c](https://github.com/BTCDecoded/blvm-node/commit/0d103105526ca90345d671aa44ced10dc2d435cb))
- blvm-node: fix(module): take config defaults from the module manifest ([ea5e9ca7804c](https://github.com/BTCDecoded/blvm-node/commit/ea5e9ca7804ca5f9c665c70c9d438711c5f25c4c))
- blvm-node: fix(node): hide a coin while a disconnect is still unfinished ([fe027fd20df7](https://github.com/BTCDecoded/blvm-node/commit/fe027fd20df786cbe1582cc3f56f346a369fb0d9))
- blvm-node: fix(node): keep the chain-view wait exclusive under parallel tests ([a034de976d97](https://github.com/BTCDecoded/blvm-node/commit/a034de976d973a899842d23c8214a1d2c8487c9b))
- blvm-node: fix(node): do not hold the chain-view test lock across gettxout ([6ff993e2a88d](https://github.com/BTCDecoded/blvm-node/commit/6ff993e2a88d97f25bc5b4577eca2b74a8084a1f))
- blvm-node: fix(node): keep early IBD off the bulk disk and the orchestrator ([66aa80df0a93](https://github.com/BTCDecoded/blvm-node/commit/66aa80df0a93717dee35f8de329374d10c4e0975))
- blvm-node: fix(node): stop tip-SLA rearm from wiping EMPTY_TIP await clocks ([75ea4cf40279](https://github.com/BTCDecoded/blvm-node/commit/75ea4cf40279ce7b53b8d37377709b05fac7e7d7))
- blvm-node: fix(node): jump header resume via contiguous tip search ([cc7682d7cced](https://github.com/BTCDecoded/blvm-node/commit/cc7682d7ccedeed818f523368a83c0672ce58a3c))
- blvm-node: fix(node): credit stored tip chainwork after header skip jump ([3a5434d29b0d](https://github.com/BTCDecoded/blvm-node/commit/3a5434d29b0d4b3bdfb838b8e4145069d382dda0))
- blvm-node: fix(node): release header pre-sync on contiguous stored tip skip ([8ada3f5d60f9](https://github.com/BTCDecoded/blvm-node/commit/8ada3f5d60f94756da61f32ed9312db3fe53b88b))
- blvm-node: fix(node): stop header skip at the first hole or unlinked row ([f82d7e984362](https://github.com/BTCDecoded/blvm-node/commit/f82d7e98436253b0ebf97a780d4531908fbf87c9))
- blvm-node: fix(node): release header pre-sync only past the assume-valid checkpoint ([bce0ee60f602](https://github.com/BTCDecoded/blvm-node/commit/bce0ee60f602c8ce9aab81533c64e6ace4b3985f))
- blvm-node: fix(node): credit skipped header work on non-mainnet resume ([3db3e13334da](https://github.com/BTCDecoded/blvm-node/commit/3db3e13334da14eaa6e9a7160fc2b16d60dca99c))
- blvm-node: fix(node): drop full headers-tree scan on resume skip ([794a470c6741](https://github.com/BTCDecoded/blvm-node/commit/794a470c6741052c4f77bc0e2ba30fb5ec80dea3))
- blvm-node: fix(node): take governance off the ship default and fetch modules without reqwest ([b01bf73eb0cf](https://github.com/BTCDecoded/blvm-node/commit/b01bf73eb0cf1b2a56970c4ec32856597b761e61))
- blvm-node: fix(node): use stored_height_gap for header skip tip ([5f1985780b09](https://github.com/BTCDecoded/blvm-node/commit/5f1985780b09f49008c887e46d41611a3c0a9174))
- blvm-node: fix(node): stop highest_extending_height from walking to tip ([0f0c9b33d98a](https://github.com/BTCDecoded/blvm-node/commit/0f0c9b33d98a2610a768c8105347b1a37f32b158))
- blvm-node: fix(node): do not truncate header skip on stale checkpoints ([5c57a05c03b7](https://github.com/BTCDecoded/blvm-node/commit/5c57a05c03b770789073ce2e5a0e4ad5343ebbc3))
- blvm-node: fix(ibd): do not block validation spawn on full-store body-tip walk ([54af8163627b](https://github.com/BTCDecoded/blvm-node/commit/54af8163627b84b29d06088c2ae0a2e2e5a3e81b))
- blvm-node: fix(node): drop the stale rocksdb and erlay build conflict ([afa8e98b2e6c](https://github.com/BTCDecoded/blvm-node/commit/afa8e98b2e6c54ddf85c3e15a59ba54a92dec98f))
- blvm-node: fix(ibd): use 50ms gap poll whenever confirmed bodies exist ([68bf78d82266](https://github.com/BTCDecoded/blvm-node/commit/68bf78d8226649f02c4ba7665872d7895dba8365))
- blvm-node: fix(node): keep the unfinished Erlay sketch out of the feature build ([1112379a0f29](https://github.com/BTCDecoded/blvm-node/commit/1112379a0f29502cc4c033e705307a057465fc2b))
- blvm-node: fix(node): build Bitcoin Core import on the default feature set ([1a529b3c1c7c](https://github.com/BTCDecoded/blvm-node/commit/1a529b3c1c7c13cc8bf6e507f9d68a60c184f4bb))
- blvm-node: fix(ibd): read a gap chain in one LMDB cursor per tree ([9b395cbe365b](https://github.com/BTCDecoded/blvm-node/commit/9b395cbe365b59764a08f94b95bc7845a7ed4337))
- blvm-node: fix(node): allow the intentional default-feature break in semver-checks ([4483274eb322](https://github.com/BTCDecoded/blvm-node/commit/4483274eb3227947932f146440bd8556c20785f9))
- blvm-node: fix(node): reject an address for a different chain ([622af758b0fd](https://github.com/BTCDecoded/blvm-node/commit/622af758b0fd970b221167bebe08f63c47c4eae7))
- blvm-node: fix(node): reissue an IBD hole that sits in front of the bridge ([a9a0e046c553](https://github.com/BTCDecoded/blvm-node/commit/a9a0e046c55397026ca87454596ef9deac21861f))
- blvm-node: fix(node): keep the pending-ops cap at the tier ceiling when the flush floor is above it ([18af00355d8c](https://github.com/BTCDecoded/blvm-node/commit/18af00355d8cb8f479ddb0f18c195f1826eb857b))
- blvm-node: fix(storage): drop the sled engine ([6f3fd2103de7](https://github.com/BTCDecoded/blvm-node/commit/6f3fd2103de739b8d7cb38965205d412145fa963))
- blvm-node: fix(node): delete a block's undo with its body when pruning ([4cfebf232bf0](https://github.com/BTCDecoded/blvm-node/commit/4cfebf232bf01314d4fd4c2f123ece633bababb5))
- blvm-node: fix(rpc): check invalidateblock has undo for every block before disconnecting ([b2361d76fb43](https://github.com/BTCDecoded/blvm-node/commit/b2361d76fb4347bdbb1d35cab3f01d0b4d39352b))
- blvm-node: fix(storage): keep undo when a height strip drops the body ([db50a10f5c80](https://github.com/BTCDecoded/blvm-node/commit/db50a10f5c8059dea36f5876a2249edb21b9ef4a))
- blvm-node: fix(network): count one historical sync per socket ([f8fdb9dd4cb8](https://github.com/BTCDecoded/blvm-node/commit/f8fdb9dd4cb8ba3280cafcea85b191cb22878f6a))
- blvm-node: fix(node): bump curve25519-dalek to 5.1.0 and drop a needless return ([f283217e1d42](https://github.com/BTCDecoded/blvm-node/commit/f283217e1d4249bd6aeb21ff83cf08d332613e7e))
- blvm-node: fix(node): bound package relay and fill the OutputKV gap ([2026eed85420](https://github.com/BTCDecoded/blvm-node/commit/2026eed854209b76c00d4dd231ec36ac874aab52))
- blvm-node: fix(rpc): reject oversized counts in a partial merkle tree instead of aborting ([98725ce22b2d](https://github.com/BTCDecoded/blvm-node/commit/98725ce22b2dcc50a95764a3c398aa13e58722ef))
- blvm-node: fix(network): drop dial FuturesUnordered before locking peer_manager ([b70afd6203ba](https://github.com/BTCDecoded/blvm-node/commit/b70afd6203ba8764135918cc9a224745ac11742b))
- blvm-node: fix(ibd): keep WAN throughput from collapsing after 600k ([7724b051963b](https://github.com/BTCDecoded/blvm-node/commit/7724b051963b7107cf5b13de8650d8e946cbd779))
- blvm-node: fix(network): fill the IBD roster from archive seeds ([5aeb7d88931a](https://github.com/BTCDecoded/blvm-node/commit/5aeb7d88931a1a608f4aab7fde433eb6ff43de59))
- blvm-node: fix(ibd): keep validation moving and the engine UTXO set honest ([99ff213a0aab](https://github.com/BTCDecoded/blvm-node/commit/99ff213a0aab84c484c8de27e0d39cbfe7d2f90c))
- blvm-node: fix(network): keep archive-seed priority off the public address entry ([db5f665340ea](https://github.com/BTCDecoded/blvm-node/commit/db5f665340ea79f6fa1e3fb1b4686af76425d881))
- blvm-node: fix(ibd): keep PartialSpendSession's public fields stable ([045e9929e7b9](https://github.com/BTCDecoded/blvm-node/commit/045e9929e7b91557b305fae23495da0de8686575))
- blvm-node: fix(ibd): scale UtxoTable tail window and swap pressure thresholds for low-RAM hosts ([ded6d80d4cfd](https://github.com/BTCDecoded/blvm-node/commit/ded6d80d4cfd669b8141a884b13880bd2eec5bcc))
- blvm-node: fix(ibd): stop receive-queue peer disconnects and activate near-tip hedging ([2116f216ecea](https://github.com/BTCDecoded/blvm-node/commit/2116f216ecea8ac95fda4a7820d5cbd8eb7fec39))
- blvm-node: fix(ibd): ignore advertised peer heights that do not extend the tip ([8d395b163bd6](https://github.com/BTCDecoded/blvm-node/commit/8d395b163bd661469dc5cc7ff9776d4636cbe4b0))
- blvm-node: fix(ibd): eliminate feeder byte-counter leak and stale store-ahead reloads ([762ce9e0392c](https://github.com/BTCDecoded/blvm-node/commit/762ce9e0392c2f859f68c5e8a763f70f15b4728d))
- blvm-node: fix(ibd): verify block merkle root before persisting WAN blocks ([a8fd4e91c7c9](https://github.com/BTCDecoded/blvm-node/commit/a8fd4e91c7c971483fe0e5e4d1b803e98f05758c))
- blvm-node: fix(node): build UTXO commitment peers from the real config ([c933575419fb](https://github.com/BTCDecoded/blvm-node/commit/c933575419fbc3ce588c125352c43fee6dc8978a))
- blvm-node: fix(node): start UTXO commitment sync when the config section is set ([f2f7cab1214f](https://github.com/BTCDecoded/blvm-node/commit/f2f7cab1214f8573e5ceeae212885a2b67792e79))
- blvm-node: fix(node): stop serving when a UTXO snapshot disagrees with replay ([3885715504b6](https://github.com/BTCDecoded/blvm-node/commit/3885715504b68e864d16061d604dbbf309928faf))
- blvm-node: fix(node): alert and stop serving on a UTXO tip cross-check mismatch ([d228dad9d069](https://github.com/BTCDecoded/blvm-node/commit/d228dad9d069a769cc43cb4303271fa9a693f7bc))
- blvm-node: fix(node): pass the network manager into the UTXO commitment client ([9a4876ed5724](https://github.com/BTCDecoded/blvm-node/commit/9a4876ed57240fc6b8df06ee89c78f945a6b0add))
- blvm-node: fix(node): serve a downloaded UTXO snapshot until genesis replay checks it ([501a0d964c69](https://github.com/BTCDecoded/blvm-node/commit/501a0d964c694e266d4aa35c4a12087b7f9ea38e))
- blvm-node: fix(node): serve a UTXO snapshot only after one matching tip reply ([e25f222725ee](https://github.com/BTCDecoded/blvm-node/commit/e25f222725eeb9115291a0ebd4b366c2593007ff))
- blvm-node: fix(node): fold snapshot coins with the published MuHash insert ([194f71bda6af](https://github.com/BTCDecoded/blvm-node/commit/194f71bda6af7aaa47e402ab5380925c7dbdfab3))
- blvm-node: fix(node): depend on the published UTXO commitment protocol ([2981b47cc790](https://github.com/BTCDecoded/blvm-node/commit/2981b47cc79032a6de400357d58c6447a65914bc))
- blvm-node: fix(node): set the Taproot script flag published consensus requires ([9ad5da897d10](https://github.com/BTCDecoded/blvm-node/commit/9ad5da897d10e7f7ae51c9f3fec65c857aa1a99d))
- blvm-node: fix(ibd): use jemalloc MALLCTL_ARENAS_ALL (4096) for arena purge + RAM-tiered decay (Wave 19) ([a2cf8d0aed6d](https://github.com/BTCDecoded/blvm-node/commit/a2cf8d0aed6d286f181b14b80cdf10ab6afea219))
- blvm-node: fix(node): close inherited fds with the close_range syscall ([cf5fedc95b64](https://github.com/BTCDecoded/blvm-node/commit/cf5fedc95b645ee8774ef8528c6ecdb8a69062cd))
- blvm-node: fix(node): follow a heavier sibling at tip+1 after catch-up ([5dfabf783524](https://github.com/BTCDecoded/blvm-node/commit/5dfabf783524c4f63266012e6b2584d67f63d17d))
- blvm-node: fix(node): recover BIP34 resume state and eliminate per-block bip30_index clones ([3c9d2699d31a](https://github.com/BTCDecoded/blvm-node/commit/3c9d2699d31a86caaa41661fdfec5341397680af))
- blvm-node: fix(node): harden reorg witnesses, commit durability order, and background queue bounds ([2b7a750e2c9c](https://github.com/BTCDecoded/blvm-node/commit/2b7a750e2c9c4420e3161d1e73c189074cf99134))
- blvm-node: fix(storage): exclude provably unspendable outputs from post-IBD UTXO set and MuHash ([0944d8433bdb](https://github.com/BTCDecoded/blvm-node/commit/0944d8433bdbdcf2c487307e11ef0424d1cb7c3f))
- blvm-node: fix(network): name BLVM and Bitcoin Commons in the user agent ([46f90d81f114](https://github.com/BTCDecoded/blvm-node/commit/46f90d81f114f4340fb686ea6d7cfb45e87ba093))
- blvm-node: fix(hashcover): propagate protocol context across reorg, RPC, mining, validation, and musl build ([70a8cbd566ab](https://github.com/BTCDecoded/blvm-node/commit/70a8cbd566ab798be6aa90a7cc50745b344a1d4b))
- blvm-node: fix(rpc): report softforks in getblockchainstate, reuse prevouts, lock consensus 0.1.96 ([173bdc355d09](https://github.com/BTCDecoded/blvm-node/commit/173bdc355d0932f83ff1ee265fc680b79a376663))
- blvm-node: fix(ibd): reject forward and duplicate intra-block spends ([9e30eff8d797](https://github.com/BTCDecoded/blvm-node/commit/9e30eff8d7970868fe7c28b2f7795f0f46452e51))
- blvm-node: fix(ibd): mark consensus-invalid blocks and switch to alternate header chain ([f35fb4de9c4a](https://github.com/BTCDecoded/blvm-node/commit/f35fb4de9c4a05ba95ef11a12872cc81f5a54939))
- blvm-node: fix(ibd): use canonical txids for zero-input zero-output SegWit txs ([ccb4c1268cbe](https://github.com/BTCDecoded/blvm-node/commit/ccb4c1268cbef0b847d0dbadef4fa09c96f8c012))
- blvm-node: fix(ibd): guard P9 warm against concurrent pressure shed and scale P10 workers on 64+ GiB hosts ([a801fdaeb513](https://github.com/BTCDecoded/blvm-node/commit/a801fdaeb513b27f6a6d9ce301353da0f373870d))
- blvm-node: fix(ibd): mark a missing input invalid when the engine is intact ([0730c04eaaf5](https://github.com/BTCDecoded/blvm-node/commit/0730c04eaaf53c9d8a585aaba6fe506eb3682faa))
- blvm-node: fix(ibd): mark an old-coin double spend and repair a lookup miss ([4bbc67655070](https://github.com/BTCDecoded/blvm-node/commit/4bbc6765507088e0f79d3ac3beb6a83a809abb35))
- blvm-node: fix(ibd): repair a missing input unless a MuHash check passed ([776c4648f439](https://github.com/BTCDecoded/blvm-node/commit/776c4648f43927935f585edd6a377a181071bce6))
- blvm-node: fix(ibd): fail the seal when a segment length cannot be read ([efd1bd2c9210](https://github.com/BTCDecoded/blvm-node/commit/efd1bd2c9210ddaf6197694424a26aa396e74266))
- blvm-node: fix(ibd): keep the previous seal when segment metadata fails ([ed56aa38774d](https://github.com/BTCDecoded/blvm-node/commit/ed56aa38774df42c254d8d6efa74c8558f855ac4))
- blvm-node: fix(ibd): warm engine view RAM in commit mode and stop double-subtracting budget ([ca6beed37b14](https://github.com/BTCDecoded/blvm-node/commit/ca6beed37b141104ca55d6ebb86b8f3fcc0d8aee))
- blvm-node: fix(ibd): compact young spills before base prefix and hint THP on P9 shards ([800312cb8810](https://github.com/BTCDecoded/blvm-node/commit/800312cb88103db66fe24a87ac2116555b1e51bc))
- blvm-node: fix(storage): enforce flat-file durability ordering, open repair, prune reclaim, and dedup ([7b7d9da6fe5f](https://github.com/BTCDecoded/blvm-node/commit/7b7d9da6fe5f0756195feff7a7acb8e323bcfee3))
- blvm-node: fix(ibd): rotate slow peers during PRESYNC header sync (#214) ([896b03dc4695](https://github.com/BTCDecoded/blvm-node/commit/896b03dc4695c4510aa1804523266e3595d6ef24))
- blvm-node: fix(pq): keep Hashstone and PANIC heights off ConsensusActivationsConfig ([cbeade75a99a](https://github.com/BTCDecoded/blvm-node/commit/cbeade75a99af877e2b38032177156634261709d))
- blvm-node: fix(modules): keep published modules loaded on a 0.3 node ([ef51ffaba716](https://github.com/BTCDecoded/blvm-node/commit/ef51ffaba71663731f4de4555a02b0e62d167bab))
- blvm-node: fix(ibd): keep flat disk-read marks out of unit tests ([6ae272501948](https://github.com/BTCDecoded/blvm-node/commit/6ae27250194845a5ab1b43c15da90b2d9beff641))
- blvm-node: fix(rpc): report signet and testnet4 from getmininginfo ([f6e4ccdf009f](https://github.com/BTCDecoded/blvm-node/commit/f6e4ccdf009f8c14249e1134b3cf1727d023d1e4))
- blvm-node: fix(rpc): report Hashstone and PANIC in softforks and GBT rules ([276afd86fcfd](https://github.com/BTCDecoded/blvm-node/commit/276afd86fcfd657fe848c35fb784f8003fe7c133))
- blvm-node: fix(node): keep post-IBD tip follow on P2P relay instead of restarting parallel IBD ([59e8b071af6a](https://github.com/BTCDecoded/blvm-node/commit/59e8b071af6a268a130f135f12830293ab4e5531))
- blvm-node: fix(network): preserve steady-state outbound roles, replenish drops, and harden peer lifecycle ([6774e94162a9](https://github.com/BTCDecoded/blvm-node/commit/6774e94162a9428d4747b207bc65b138da9e7635))
- blvm-node: fix(rpc): report Core-order muhash and unspent txid counts ([4ddb28e09e7b](https://github.com/BTCDecoded/blvm-node/commit/4ddb28e09e7b4f1b7789cef1f1efaf948a64edd9))
- blvm-node: fix(node): fail fast on Phase 3 export / ENOSPC and clean up E4 scratch dir ([9a6cfc03703f](https://github.com/BTCDecoded/blvm-node/commit/9a6cfc03703f3cffbea0d37873045fa9f2a183ca))
- blvm-node: fix(node): close mempool, RPC, storage, and IBD audit gaps ([2e6ecc6496f7](https://github.com/BTCDecoded/blvm-node/commit/2e6ecc6496f7dc2d8084a018c52e8a86f1e7a363))
- blvm-node: fix(node): restore reorg coins, key RPC limits by IP, and index wtxids ([04d22583ec46](https://github.com/BTCDecoded/blvm-node/commit/04d22583ec46afbbea7bef67d70ba7f237ccb32c))
- blvm-node: fix(node): preserve TransportConnection semver and harden reorg/RBF rollback ([5faa1ca88b74](https://github.com/BTCDecoded/blvm-node/commit/5faa1ca88b742f52c9dbe8e00515bd9e6650dc75))
- blvm-node: fix(node): close BIP157, reorg, IPC, and RPC audit gaps ([7fa3b8728ed5](https://github.com/BTCDecoded/blvm-node/commit/7fa3b8728ed5fab285a21736b881fd9adcb5a0e7))
- blvm-node: fix(node): serve complete compact filters and repair reorg RPC ([7630294e1d97](https://github.com/BTCDecoded/blvm-node/commit/7630294e1d97a46ed9ce1409c01d98e58c7112d4))
- blvm-node: fix(node): keep published BIP157 handler signatures ([fed8456b3229](https://github.com/BTCDecoded/blvm-node/commit/fed8456b3229d6c2ae6586c5d751b336f48baa16))
- blvm-node: fix(rpc): prevent PartialMerkleTree calc_tree_width overflow on oversized n_transactions (#254) ([46c95f0bed05](https://github.com/BTCDecoded/blvm-node/commit/46c95f0bed05cc04d9d51b5c5d714852fbaa9a99))
- blvm-node: fix(node): close reorg, BIP30, sandbox, mempool, and RPC hunt gaps ([e2e2defcf9dc](https://github.com/BTCDecoded/blvm-node/commit/e2e2defcf9dc15d4a8df670f4fa6a8a7f202e083))
- blvm-node: fix(test): match coverage suites to compiled AssumeUTXO and undo recovery ([49e9ccc23e0e](https://github.com/BTCDecoded/blvm-node/commit/49e9ccc23e0e81ae9e1d9be31aa297e186508c43))
- blvm-protocol: fix(protocol): stop treating Hashstone as Hashcover ([e4387ed32181](https://github.com/BTCDecoded/blvm-protocol/commit/e4387ed32181cae6861ae07cb882e90a73f13d84))
- blvm-protocol: fix(protocol): validate witness lengths, testnet4 genesis, and empty SMT leaves ([23961646ef5a](https://github.com/BTCDecoded/blvm-protocol/commit/23961646ef5a157d7a15fe5d3b35fef13d636643))
- blvm-protocol: fix(protocol): encode BIP157, addrv2, reject, and bounded P2P payloads ([eb2de5b052cf](https://github.com/BTCDecoded/blvm-protocol/commit/eb2de5b052cf9f4619dcd3548c293a799399e8a4))
- blvm-protocol: fix(protocol): BIP157 GCS counts, cfheaders cap, and network-magic v2 ([625a4eb2a28a](https://github.com/BTCDecoded/blvm-protocol/commit/625a4eb2a28a866a48022f4f71cebeec2b22b884))
- blvm-protocol: fix(wire): skip unknown BIP-155 addrv2 network IDs and bound addr length (#46) ([388a9053ad2e](https://github.com/BTCDecoded/blvm-protocol/commit/388a9053ad2e0ed7b30d191de2d54783935e79b4))
- blvm-protocol: fix(protocol): decode bincode with fixint and bound cfilter length ([2948ac8c5921](https://github.com/BTCDecoded/blvm-protocol/commit/2948ac8c5921b77188c371b7c8ad04108581a86e))

### Internal

- chore(deps): lock node 0.3.60, protocol 0.1.68, and consensus 0.1.108 ([8661f17c6158](https://github.com/BTCDecoded/blvm/commit/8661f17c6158ede2eb6ebf975433aaef723e093e))
- chore(deps): lock blvm-secp521r1 0.1.7 ([3f0c22310726](https://github.com/BTCDecoded/blvm/commit/3f0c22310726624ee21164933fa08a7072b12f2f))
- chore(deps): lock blvm-node 0.3.61 ([6d46b41ed127](https://github.com/BTCDecoded/blvm/commit/6d46b41ed1277138519152e3742c4b702cd0adf6))
- blvm-node: Complete reference-node implementation ([f081ce506542](https://github.com/BTCDecoded/blvm-node/commit/f081ce506542c43123c841cef2d02d71882fdfab))
- blvm-node: Complete reference-node implementation ([75067c0bd31a](https://github.com/BTCDecoded/blvm-node/commit/75067c0bd31a0f209d6bc0e72adc13151244ea16))
- blvm-node: Update reference node implementation and documentation ([43f82f5cda5f](https://github.com/BTCDecoded/blvm-node/commit/43f82f5cda5f7813ee8388c185c3d0c10ad6d407))
- blvm-node: docs: Organize documentation into structured directories ([66c7ecbd2421](https://github.com/BTCDecoded/blvm-node/commit/66c7ecbd2421b5778242191c6e3d0db26d5d2e68))
- blvm-node: chore: Update codebase with various improvements ([00d2edacf925](https://github.com/BTCDecoded/blvm-node/commit/00d2edacf9250a001eb6e433d9e0800ae8c38610))
- blvm-node: Add benchmark comparison infrastructure and production features benchmarks ([c6e6adc31561](https://github.com/BTCDecoded/blvm-node/commit/c6e6adc31561de847ed68ffa9ddcf89412555722))
- blvm-node: Simplify CI to Linux-only self-hosted runners ([add1b2755630](https://github.com/BTCDecoded/blvm-node/commit/add1b27556309dcf08201b165a1da6320fb060bb))
- blvm-node: Update CI workflow to use array format for runner labels ([7add92ec785c](https://github.com/BTCDecoded/blvm-node/commit/7add92ec785cb51abb6b1efdae4f1c58901aeb26))
- blvm-node: Update Rust toolchain to 1.82.0 ([4851352e544b](https://github.com/BTCDecoded/blvm-node/commit/4851352e544b52d8e807cb989f59949014903c9f))
- blvm-node: chore: trigger CI workflow ([1f9ac5b64ff4](https://github.com/BTCDecoded/blvm-node/commit/1f9ac5b64ff47cebbda8af36a368763db25d1714))
- blvm-node: refactor: remove direct consensus-proof dependency ([0a303f5d7cc8](https://github.com/BTCDecoded/blvm-node/commit/0a303f5d7cc8eee2fd3967194c7142c56c032682))
- blvm-node: perf(rpc): Cache RPC handler instances to reduce allocations ([429e2851ef48](https://github.com/BTCDecoded/blvm-node/commit/429e2851ef48f3c87eb01c992c526a29f9f13be8))
- blvm-node: Update repository references to new names (bllvm-*) ([bd1961a1c696](https://github.com/BTCDecoded/blvm-node/commit/bd1961a1c696d61f467d2196bd9e7fffd1d48daf))
- blvm-node: docs: Add reference to master status document ([1cbd19360556](https://github.com/BTCDecoded/blvm-node/commit/1cbd19360556883bb3537b6e8f92fd4272bbe797))
- blvm-node: docs: Update bllvm-sdk description to 'developer toolkit' ([cbf2181a09d9](https://github.com/BTCDecoded/blvm-node/commit/cbf2181a09d964823be78dbd2352c836856eaed8))
- blvm-node: Implement Phase 3 mainnet hardening and critical improvements ([0b77cb7d292b](https://github.com/BTCDecoded/blvm-node/commit/0b77cb7d292b391735a9780c11a01c2187eb7e0d))
- blvm-node: test: Add Iroh integration tests and integration status doc ([671475f52087](https://github.com/BTCDecoded/blvm-node/commit/671475f520878bde66ecc8b41547b08934919a29))
- blvm-node: chore: Add trailing newlines to test files ([09e90dad35c2](https://github.com/BTCDecoded/blvm-node/commit/09e90dad35c24830e749d6227ae06983a1ef1ace))
- blvm-node: Add missing debug macro import to fix compilation errors ([49940d271c83](https://github.com/BTCDecoded/blvm-node/commit/49940d271c83a864f967afcc38702231de1e723f))
- blvm-node: cd /home/user/src/BTCDecoded/bllvm-node && git add src/network/address_db.rs && git rebase --continue fix(address_db): fix code duplication, IPv6 detection, eviction bugs, and optimize sorting ([78d5b5113b24](https://github.com/BTCDecoded/blvm-node/commit/78d5b5113b24aa21dc9af37360ae74fa165eccc3))
- blvm-node: perf(rpc): Optimize RPC performance with safe caching ([8e7a0fcf7be4](https://github.com/BTCDecoded/blvm-node/commit/8e7a0fcf7be4c9a5784845e875ef636d5024fd06))
- blvm-node: perf(rpc): Additional RPC optimizations for competitive performance ([41f25901dff7](https://github.com/BTCDecoded/blvm-node/commit/41f25901dff763bd8820b9f60126b1f017937345))
- blvm-node: Add comprehensive formal verification: 66 new Kani proofs ([a9f66364cd17](https://github.com/BTCDecoded/blvm-node/commit/a9f66364cd17f85a6204062ed94bb107e61bfd4d))
- blvm-node: Optimize RPC performance: eliminate double JSON serialization, use direct Value constructors, optimize request parsing ([d7ed8338f0b9](https://github.com/BTCDecoded/blvm-node/commit/d7ed8338f0b9c50f91702a66e936c9ec9bc01475))
- blvm-node: Additional low-risk RPC optimizations: params cloning, storage lookup batching, hex caching ([50fc77bd22d1](https://github.com/BTCDecoded/blvm-node/commit/50fc77bd22d19c24735765aaf3e050c475423773))
- blvm-node: Additional RPC optimizations: getrawmempool, get_chain_tx_stats, get_block_header ([8bb06f935a3b](https://github.com/BTCDecoded/blvm-node/commit/8bb06f935a3bd02813c97b5831f20dbcd1313735))
- blvm-node: Additional safe RPC optimizations: static constants, hex helper, Vec pre-allocation, caching ([0349eca84c88](https://github.com/BTCDecoded/blvm-node/commit/0349eca84c88299ae8dd45a25ae14d5eb3ce0243))
- blvm-node: Merge: resolve conflicts in network module ([842f70f77f0d](https://github.com/BTCDecoded/blvm-node/commit/842f70f77f0d1029f8e34fcca830d9e04cb37082))
- blvm-node: Upgrade cargo-audit to 0.22.0 for Cargo.lock format version 4 support ([2852e3a40d77](https://github.com/BTCDecoded/blvm-node/commit/2852e3a40d77cf83aabb7c4fe4f6e06cd5919f5f))
- blvm-node: Add --locked flag to cargo-audit installation to use exact dependency versions ([d34bd247a529](https://github.com/BTCDecoded/blvm-node/commit/d34bd247a529e4026aff562b080c355fe6806b9f))
- blvm-node: Migrate from iroh-net 0.12 to iroh 0.95.1 ([02822ad422f8](https://github.com/BTCDecoded/blvm-node/commit/02822ad422f8844b9348494bcc94b021a023645c))
- blvm-node: Temporarily ignore hanging test until mutex issue is fixed ([5ff6bb3d5072](https://github.com/BTCDecoded/blvm-node/commit/5ff6bb3d5072edf17d6bd389f910bf6ff6371ce5))
- blvm-node: Remove hanging test that blocks test suite ([100e5e8f5f9f](https://github.com/BTCDecoded/blvm-node/commit/100e5e8f5f9f8f55154e17310ecef3963ebbff6c))
- blvm-node: Add configurable network timing, request timeouts, and module resource limits ([a36cf322960c](https://github.com/BTCDecoded/blvm-node/commit/a36cf322960cbfa8a1327af3dc70ffbe66f37e08))
- blvm-node: Add user-operated node signaling infrastructure ([ac7c63b4bacb](https://github.com/BTCDecoded/blvm-node/commit/ac7c63b4bacb47fc6654b17771bb0f276b8bf393))
- blvm-node: Add governance module with user signaling ([8c68c607954f](https://github.com/BTCDecoded/blvm-node/commit/8c68c607954fe0db3060b74da3c730d2dde60e57))
- blvm-node: refactor: Remove bench definitions - moved to bllvm-bench ([9113445281ee](https://github.com/BTCDecoded/blvm-node/commit/9113445281ee19f6cd96895d13ebddc8e2b5c189))
- blvm-node: Organize documentation: update README structure ([48172fe8c24b](https://github.com/BTCDecoded/blvm-node/commit/48172fe8c24b7cbba70e2d5d9d434d2efd35c70c))
- blvm-node: Update .gitignore: remove fuzz/target/ from tracking ([1fe77b7a4613](https://github.com/BTCDecoded/blvm-node/commit/1fe77b7a461377c441f0c288069545564edcef80))
- blvm-node: Archive historical documentation to bllvm-docs ([04e567e84dc9](https://github.com/BTCDecoded/blvm-node/commit/04e567e84dc95f99432b2f7bfcca9125f0042b42))
- blvm-node: Improve logging system: add utilities, config integration, and standards compliance ([3de89e412968](https://github.com/BTCDecoded/blvm-node/commit/3de89e412968bf14ead4065c1954ade480a3b9bc))
- blvm-node: Remove verbose workflow name ([925fa54bdeda](https://github.com/BTCDecoded/blvm-node/commit/925fa54bdeda2d76f130eff5d57c9bc2af54dc3e))
- blvm-node: chore: Update dependencies and formatting ([510471cc2420](https://github.com/BTCDecoded/blvm-node/commit/510471cc242078c51a37a067be469994e8446861))
- blvm-node: Clean up verbose workflow names and echo statements ([441f4bf994cb](https://github.com/BTCDecoded/blvm-node/commit/441f4bf994cbe81a91f2165dcda935ecc568912e))
- blvm-node: Resolve merge conflicts and fix formatting ([47818357a9c1](https://github.com/BTCDecoded/blvm-node/commit/47818357a9c1a41f876df6ce9fed583004516dbb))
- blvm-node: Add orchestrator trigger: trigger release orchestrator on push to main ([ec0f14c0a857](https://github.com/BTCDecoded/blvm-node/commit/ec0f14c0a857915e25eb87023743b851536d27e4))
- blvm-node: Add independent release workflow for bllvm-node ([30ca656f9ac1](https://github.com/BTCDecoded/blvm-node/commit/30ca656f9ac14d7c825eb23055428f0a8dfa920b))
- blvm-node: Add release job to CI workflow ([118e5c9501f1](https://github.com/BTCDecoded/blvm-node/commit/118e5c9501f19b8267ab010c3586720b7780c7fa))
- blvm-node: Commit Cargo.toml changes before publish ([a0a34dacbff1](https://github.com/BTCDecoded/blvm-node/commit/a0a34dacbff14badbac760ef369e75e360a3da68))
- blvm-node: Optimize Kani verification and test execution ([4fc241346773](https://github.com/BTCDecoded/blvm-node/commit/4fc241346773316d97b88370f77417e9746ba558))
- blvm-node: Change non-verification jobs to use 'builds' runners ([ade912a22caf](https://github.com/BTCDecoded/blvm-node/commit/ade912a22caf8c8ccf06e4d0cf0b5614abaf9b26))
- blvm-node: Add GitHub attestations for releases ([4fc135a9159f](https://github.com/BTCDecoded/blvm-node/commit/4fc135a9159fd6ac3e7d978e799b61e877065854))
- blvm-node: Remove attestations from bllvm-node ([241eed99b8fc](https://github.com/BTCDecoded/blvm-node/commit/241eed99b8fc334a218a752a021dbe92eab34dd6))
- blvm-node: Add simple attestation step to bllvm-node release ([75bf164a3fc8](https://github.com/BTCDecoded/blvm-node/commit/75bf164a3fc8f500ec19cd236a34d200ba092e09))
- blvm-node: Add skip_verification workflow input ([66c745ad9f56](https://github.com/BTCDecoded/blvm-node/commit/66c745ad9f56f92897af6261f7ec1158d53ad7a8))
- blvm-node: Add skip_tests workflow input option ([2862e49c4668](https://github.com/BTCDecoded/blvm-node/commit/2862e49c466860e0da515ce1af5a6034e94a7028))
- blvm-node: Simplify version tag: untested counts as unverified ([b28eb9461c3b](https://github.com/BTCDecoded/blvm-node/commit/b28eb9461c3b11e20ecf4bda94cd71df1c9b634e))
- blvm-node: Make verify job conditional when skip_verification is true ([3b7257166afb](https://github.com/BTCDecoded/blvm-node/commit/3b7257166afb9f04e4824afadd8d915c33b3855d))
- blvm-node: Make test job conditional when skip_tests is true ([9a6a2841791c](https://github.com/BTCDecoded/blvm-node/commit/9a6a2841791caffa49a6d775183b47f8f0bc2d43))
- blvm-node: Add [skip ci] support and fix attestation ([9e77a073a9a2](https://github.com/BTCDecoded/blvm-node/commit/9e77a073a9a24441f4a78f1a24473e213072b79d))
- blvm-node: Add ZMQ notification support and fix feature placement ([818f84277ab1](https://github.com/BTCDecoded/blvm-node/commit/818f84277ab1d7088ace0c07a0a394c8e63644eb))
- blvm-node: Enforce test/verification requirements for build and release ([fd0fb24b82fe](https://github.com/BTCDecoded/blvm-node/commit/fd0fb24b82fe6dacf9ff7c0769b89d39e98c5ce1))
- blvm-node: Update bllvm-node to use published bllvm-protocol crate ([80c6e213549f](https://github.com/BTCDecoded/blvm-node/commit/80c6e213549f96b0c161fb65afd1455fbb3a0a67))
- blvm-node: Remove duplicate benchmarks - they belong in bllvm-bench ([212c238ea941](https://github.com/BTCDecoded/blvm-node/commit/212c238ea941c423bbfd12a5d1b4f7f2818cadac))
- blvm-node: Add crate-level allow(dead_code) attribute ([3d92e2e1e5e1](https://github.com/BTCDecoded/blvm-node/commit/3d92e2e1e5e1b7b2efc3a39240a06a58586b3ac4))
- blvm-node: Restore mut on tcp_listener - accept() requires mutable reference ([7d849f8e6a50](https://github.com/BTCDecoded/blvm-node/commit/7d849f8e6a50fc61bc4b9dbd94995e81dd4d6a6f))
- blvm-node: Remove build-chain trigger from repository_dispatch ([b59e7561e65a](https://github.com/BTCDecoded/blvm-node/commit/b59e7561e65af000b90fd081df7328ddbb3bbb4b))
- blvm-node: Delete build-chain.yml workflow ([b9a5d839d8e3](https://github.com/BTCDecoded/blvm-node/commit/b9a5d839d8e3181e49694cb68963dc06163e9819))
- blvm-node: Remove redundant release.yml workflow ([10add8166b06](https://github.com/BTCDecoded/blvm-node/commit/10add8166b069038ef97be2edc781822dcb2b308))
- blvm-node: Make Build step depend on Verify step ([9ff336261217](https://github.com/BTCDecoded/blvm-node/commit/9ff336261217d03cde96ad0ef484bd802660e5b6))
- blvm-node: Add Kani verification tier system to bllvm-node ([fda5efba41a9](https://github.com/BTCDecoded/blvm-node/commit/fda5efba41a96e8f5da9c3359765870e9eadd657))
- blvm-node: Improve proof tier categorization to handle unwind_bounds constants ([eb45120a160c](https://github.com/BTCDecoded/blvm-node/commit/eb45120a160cedc43d2d91d99f84190fd48d765d))
- blvm-node: Limit proptest cases for expensive mining property tests ([706d35036241](https://github.com/BTCDecoded/blvm-node/commit/706d350362410b5e023893e9407446e0b1af60c5))
- blvm-node: Optimize test execution: run tests once with coverage ([217da1eafd1c](https://github.com/BTCDecoded/blvm-node/commit/217da1eafd1c33452ad109843d861304f2198fca))
- blvm-node: Skip test job entirely when skip_tests is true ([6ec5f6362634](https://github.com/BTCDecoded/blvm-node/commit/6ec5f636263457f1357e6ef534501fa54fbb818d))
- blvm-node: Enable local path dependencies for Kani verification testing ([37ad593ba397](https://github.com/BTCDecoded/blvm-node/commit/37ad593ba397dd2219d39977d1a57ce256d8d93f))
- blvm-node: Release pipeline: Use published crates instead of checking out repos ([b3b249808a27](https://github.com/BTCDecoded/blvm-node/commit/b3b249808a27fdc9525c25cb352a8cbcac8333d9))
- blvm-node: Use temporary Cargo.toml for release instead of modifying source ([1dd7f32cac61](https://github.com/BTCDecoded/blvm-node/commit/1dd7f32cac61c23604e96489ab2e97d7c951eff2))
- blvm-node: Refactor: Use .cargo/config.toml for local dependencies instead of [patch.crates-io] ([3c804d57eefc](https://github.com/BTCDecoded/blvm-node/commit/3c804d57eefc5c7b13d06ce7f84a2314533a3270))
- blvm-node: Make FIBRE module optional behind feature flag ([3bebf5cf40c9](https://github.com/BTCDecoded/blvm-node/commit/3bebf5cf40c92b0f093b67c03f8494b41d77ce68))
- blvm-node: Apply cargo fmt formatting fix ([43d458318dd3](https://github.com/BTCDecoded/blvm-node/commit/43d458318dd33ae17faa8cbaf567906ea3bbc76a))
- blvm-node: Gate entire fibre.rs module behind feature flag at file level ([5d08605dbdb3](https://github.com/BTCDecoded/blvm-node/commit/5d08605dbdb331e9ab28df7c6d893b76f88fd22b))
- blvm-node: Remove local dependency checkouts from test job ([269bbb7b0497](https://github.com/BTCDecoded/blvm-node/commit/269bbb7b0497f99ee08caf63ed631aa23d380508))
- blvm-node: Remove local dependency checkouts from clippy and build jobs ([de294e0522a3](https://github.com/BTCDecoded/blvm-node/commit/de294e0522a3cf6cd84aa37ac69b801b3f1d9bbf))
- blvm-node: Remove leftover dependency checkouts from test job ([fdc78f258c30](https://github.com/BTCDecoded/blvm-node/commit/fdc78f258c30e0b65e6ba222ede07eeb280e7b82))
- blvm-node: Limit tarpaulin parallelism to prevent OOM ([78a1f1fb8142](https://github.com/BTCDecoded/blvm-node/commit/78a1f1fb8142d141c13cda41d5919b37345d1efa))
- blvm-node: Implement coverage strategy and add comprehensive test coverage ([13fd42f816a7](https://github.com/BTCDecoded/blvm-node/commit/13fd42f816a7a40b1a0c3e1c1f00e1aa88f61928))
- blvm-node: Mark timing-dependent rate limiter test as ignored ([b5e55e07e487](https://github.com/BTCDecoded/blvm-node/commit/b5e55e07e4878da4d94121869b2208aea39dbfec))
- blvm-node: Complete getblock RPC method implementation ([63d8bae842e0](https://github.com/BTCDecoded/blvm-node/commit/63d8bae842e064ce45a271205eab3844dac29b3b))
- blvm-node: Implement advanced indexing: address and value range indexing ([18040e83c7f2](https://github.com/BTCDecoded/blvm-node/commit/18040e83c7f282bd9b6450a61fe9161804f600a4))
- blvm-node: Implement Fibre statistics tracking ([9167478488d5](https://github.com/BTCDecoded/blvm-node/commit/9167478488d5bca65128b3d0298ae02a43bf6288))
- blvm-node: Implement RBF and Mempool Policies ([e26e0a7f0d32](https://github.com/BTCDecoded/blvm-node/commit/e26e0a7f0d32328b050d6bb3a9ada5bc59676af7))
- blvm-node: docs: remove working documents and improve timelessness ([0cd9ab167162](https://github.com/BTCDecoded/blvm-node/commit/0cd9ab167162b2aee07b62e51a3262089902993e))
- blvm-node: Remove arc_clone and arc_new helper functions ([607cb45ce2db](https://github.com/BTCDecoded/blvm-node/commit/607cb45ce2dbf5294c7b53c99ee380cab0abc843))
- blvm-node: Add Current Implementation Status section to README ([b1cfc532bd7f](https://github.com/BTCDecoded/blvm-node/commit/b1cfc532bd7fc444091ed0fdc808ad722763c1bd))
- blvm-node: Add comprehensive test coverage for remaining gaps ([117e16051f53](https://github.com/BTCDecoded/blvm-node/commit/117e16051f53c8521dbc495d1fd21003ab136fad))
- blvm-node: Add comprehensive test coverage for integration tests, config, monitoring, and feature-gated components ([34f6e3e1726b](https://github.com/BTCDecoded/blvm-node/commit/34f6e3e1726b78eed77f3af60adec451dd3fbf05))
- blvm-node: Add comprehensive test coverage for utility modules (arc, async, env, lock, signal, time, option, error) ([62ece82c9a2e](https://github.com/BTCDecoded/blvm-node/commit/62ece82c9a2e2492d6871349f8b1a098a98af4a5))
- blvm-node: Add comprehensive test coverage for protocol extensions, logging, and module API edge cases ([1270a1a03fb7](https://github.com/BTCDecoded/blvm-node/commit/1270a1a03fb7f5f8400d3b1dc574ab68562c2c83))
- blvm-node: docs: apply documentation standards - imperative mood, timeless language ([745934a7dd38](https://github.com/BTCDecoded/blvm-node/commit/745934a7dd381fd63aa21b8c38390ea66b4a4724))
- blvm-node: docs: add architecture and module system documentation ([646ebf056018](https://github.com/BTCDecoded/blvm-node/commit/646ebf056018a085c5c2ecfe9bfe49844e45f57e))
- blvm-node: Improve Bitcoin Core RPC compatibility: SegWit support and comprehensive testing ([4f21b166cd99](https://github.com/BTCDecoded/blvm-node/commit/4f21b166cd99ef8a30ee6e828ae41aea0b097533))
- blvm-node: refactor: Rename from bllvm-node to blvm-node ([21c4864fc558](https://github.com/BTCDecoded/blvm-node/commit/21c4864fc5583384a3f12fe37c03960680f1a1f7))
- blvm-node: docs: consolidate CONTRIBUTING.md, link to blvm-docs ([8c63f87ba188](https://github.com/BTCDecoded/blvm-node/commit/8c63f87ba188e67a0b72eb9cd28019b57d012875))
- blvm-node: refactor(spam-filtering): update imports to use top-level spam_filter module ([d094d48a2530](https://github.com/BTCDecoded/blvm-node/commit/d094d48a253017a1b8125243801001d4d95b4b9f))
- blvm-node: perf(ci): use jobs=3 for strong tier proofs ([dc7eb94e4632](https://github.com/BTCDecoded/blvm-node/commit/dc7eb94e4632e646e809adaa0c8591261118cfdd))
- blvm-node: Resolve merge conflicts after pulling remote changes ([32b6248789d5](https://github.com/BTCDecoded/blvm-node/commit/32b6248789d5c2a9c9a9d3b5e82208860ee55f51))
- blvm-node: Update CI and module system improvements ([80fbcee97cd3](https://github.com/BTCDecoded/blvm-node/commit/80fbcee97cd38a0c8ecb7c905a2e59f21c50fd41))
- blvm-node: Update connect_block calls to provide network_time parameter ([710abfaef5ee](https://github.com/BTCDecoded/blvm-node/commit/710abfaef5ee897f7f6caf8fac2fba6efc15b9d5))
- blvm-node: Remove historical documentation summaries ([41ce95046096](https://github.com/BTCDecoded/blvm-node/commit/41ce95046096899f30a950e5710ff6e41d67dade))
- blvm-node: docs: fix typos (bllvm -> blvm) and improve feature descriptions ([6531409f21c7](https://github.com/BTCDecoded/blvm-node/commit/6531409f21c74c342933d00321267062a8c4079f))
- blvm-node: Update module marketplace payment split and manifest fields ([df444aa9f413](https://github.com/BTCDecoded/blvm-node/commit/df444aa9f413d444924d72933e2c0feaa1500d5a))
- blvm-node: Remove fee forwarding configuration ([c36e848d1ff0](https://github.com/BTCDecoded/blvm-node/commit/c36e848d1ff000f79c440f2ba78a93fd0c88bf6e))
- blvm-node: Implement request_full_block() for UTXO commitments ([28be930c7747](https://github.com/BTCDecoded/blvm-node/commit/28be930c7747e1b0ea1b108fb278e0fe425a0576))
- blvm-node: refactor(network): Restructure NetworkManager to use Arc for Parallel IBD ([a1de27c87544](https://github.com/BTCDecoded/blvm-node/commit/a1de27c87544493ef2010098c4bcc7b8bd925474))
- blvm-node: Add RocksDB backend with Bitcoin Core compatibility ([7d93533f330b](https://github.com/BTCDecoded/blvm-node/commit/7d93533f330b88c9c1b3ad467b64ce015f15974e))
- blvm-node: Documentation cleanup: Remove outdated status docs and fix README ([652e6ad8201e](https://github.com/BTCDecoded/blvm-node/commit/652e6ad8201e1327a697237e43a35c5f19600d21))
- blvm-node: docs: extract caching analysis and remove temporary file ([0486c76c5041](https://github.com/BTCDecoded/blvm-node/commit/0486c76c50415ed00eeaa88d4abe2e5c54e86975))
- blvm-node: Implement peer disconnection logic with message size limits and timeouts ([36d0ebaae9b6](https://github.com/BTCDecoded/blvm-node/commit/36d0ebaae9b6d54d841c7bf3ae1dd646e6d4c241))
- blvm-node: Optimize header sync with parallel pipelining ([8519c3801340](https://github.com/BTCDecoded/blvm-node/commit/8519c38013400c77b17408f9fea5d2fd9e764781))
- blvm-node: perf: IBD Phase A/B/C, flush caps, memory off path, gap-fill profiling ([a73b14ce7312](https://github.com/BTCDecoded/blvm-node/commit/a73b14ce7312dda9bcffd4f89d9eac94d8aab689))
- blvm-node: perf: IBD prefetch pipeline, RocksDB default, disk_utxo batch, FxHash ([7c4ab1605d1c](https://github.com/BTCDecoded/blvm-node/commit/7c4ab1605d1c238742ad10d2d5ef98ba12007fd8))
- blvm-node: perf: parallel_ibd pipeline, prefetch, disk_utxo, feeder lock ([76b6c2efc505](https://github.com/BTCDecoded/blvm-node/commit/76b6c2efc505a3b84a8a448f1e13cbf1642ba02e))
- blvm-node: refactor: secp256k1 crates.io, blvm-muhash, utxo-commitments default, IBD/storage ([3624be2aa026](https://github.com/BTCDecoded/blvm-node/commit/3624be2aa0267074f5c85b179fac18900702b6d2))
- blvm-node: refactor: remove Kani proofs, update docs and module system ([84edc5a268d1](https://github.com/BTCDecoded/blvm-node/commit/84edc5a268d118dad18bf68970e3436d40876627))
- blvm-node: refactor(node): modular IBD and storage; expanded network, RPC, config, and CLI ([a0ad44aca3c1](https://github.com/BTCDecoded/blvm-node/commit/a0ad44aca3c13628fadfe18cd0ee0aaf19d83fdf))
- blvm-node: style: rustfmt; deps: crates.io blvm-muhash (>=0.1, <1) ([9d2981bd5f07](https://github.com/BTCDecoded/blvm-node/commit/9d2981bd5f07265d73c8fb4e98cc2a38f59b5ada))
- blvm-node: chore: CI cache keys from Cargo.toml (libraries do not commit Cargo.lock) ([99d592a551ec](https://github.com/BTCDecoded/blvm-node/commit/99d592a551ec4a15488893e83043d35fb9f187c9))
- blvm-node: ci: BTCDecoded/rust-ci composites and install-rust-toolchain ([500b952d27b5](https://github.com/BTCDecoded/blvm-node/commit/500b952d27b5f62271c6fda433f2a69c2b1e41b6))
- blvm-node: add RPC method examples ([e5130a0cc168](https://github.com/BTCDecoded/blvm-node/commit/e5130a0cc1685113eeb998ed6d364d2223b70aa8))
- blvm-node: check spacing ([d38cec7996c3](https://github.com/BTCDecoded/blvm-node/commit/d38cec7996c39928f1bbe241ca9dbc638409ffd5))
- blvm-node: minor spacing updates ([4db23f81284b](https://github.com/BTCDecoded/blvm-node/commit/4db23f81284b601fbf23f7681315b9543b4810ec))
- blvm-node: add additional RPC method examples ([73db79f15137](https://github.com/BTCDecoded/blvm-node/commit/73db79f1513714a711457c675cf607240a8596d0))
- blvm-node: pre PR review cleanup ([d95088255767](https://github.com/BTCDecoded/blvm-node/commit/d950882557670b62188b4d649e3e7060b21f2280))
- blvm-node: test(utxo-commitments): integration tests, Redb storage in tests, stable test allocator ([b7eb40a58560](https://github.com/BTCDecoded/blvm-node/commit/b7eb40a585608164e078119de13fe1b979c7b01f))
- blvm-node: ci: crates.io-only workflow; tighten Cargo.toml policy ([beae43a4a494](https://github.com/BTCDecoded/blvm-node/commit/beae43a4a494ead28ae9f89cd8f700fb521b081a))
- blvm-node: deps: align zeroize and smallvec with iroh/rustls and hyper ([e096765f3df4](https://github.com/BTCDecoded/blvm-node/commit/e096765f3df40d9d3e444c69dced22b3744b5ed4))
- blvm-node: docs, fuzz: soften Core-specific claims; monorepo fuzz patches ([61012a360791](https://github.com/BTCDecoded/blvm-node/commit/61012a360791f1d2a31ba7bc2e1dfd6f488fa028))
- blvm-node: ci(verify): inline blvm-spec clone (setup-blvm-spec action missing on rust-ci) ([5747d3ceb24e](https://github.com/BTCDecoded/blvm-node/commit/5747d3ceb24e31a273f32b479080a673c8ed2994))
- blvm-node: Revert "ci(verify): inline blvm-spec clone (setup-blvm-spec action missing on rust-ci)" ([61fcccfc8412](https://github.com/BTCDecoded/blvm-node/commit/61fcccfc8412e515eb3f5ac1452b3f884dfd4407))
- blvm-node: fuzz: extend node fuzz crate and CI ([b30578be782b](https://github.com/BTCDecoded/blvm-node/commit/b30578be782b5d9f11a3e094f8f359d2e268b28e))
- blvm-node: chore(node): consensus import gate tooling and rustfmt protocol parser ([43fb15110b07](https://github.com/BTCDecoded/blvm-node/commit/43fb15110b073347291542bcdfd5e681de788c40))
- blvm-node: ci(fuzz): shard node fuzz jobs, one build per shard ([b08e9848b2f3](https://github.com/BTCDecoded/blvm-node/commit/b08e9848b2f3c55c9aa5e1e205f6bcb17d621085))
- blvm-node: docs: point readers at docs.thebitcoincommons.org for BLVM book links [skip ci] ([b2d6687ae5f1](https://github.com/BTCDecoded/blvm-node/commit/b2d6687ae5f1607b5b97844ffdb75f3ff5a0044a))
- blvm-node: ci: align workflow, release manifest check, and clippy -D clean ([89dd5982b2e3](https://github.com/BTCDecoded/blvm-node/commit/89dd5982b2e396bd60e78eaee0964e60b75b409a))
- blvm-node: ci: drop perf label from verify job runs-on ([b94a39a920d9](https://github.com/BTCDecoded/blvm-node/commit/b94a39a920d91412a29576f24ac079a8d58eafc2))
- blvm-node: style: rustfmt miniscript_tests policy bindings ([9edf178eb1ea](https://github.com/BTCDecoded/blvm-node/commit/9edf178eb1ea8b6502916e85a525d327a8cdf81b))
- blvm-node: ci(fuzz): checkout blvm-primitives sibling for fuzz [patch] ([c4d71ccb4364](https://github.com/BTCDecoded/blvm-node/commit/c4d71ccb4364d3d4d0de77167d97cbbbce35688f))
- blvm-node: fuzz(blvm-node): resolve blvm-protocol from crates.io; drop sibling CI checkouts ([bb3b6bfc024e](https://github.com/BTCDecoded/blvm-node/commit/bb3b6bfc024e6e32e21a7ac2dbb748935547f1ae))
- blvm-node: fuzz: restore [patch.crates-io] for local monorepo (CI strips) [skip ci] ([75938595d098](https://github.com/BTCDecoded/blvm-node/commit/75938595d098eb3ea9cd07ce876c37f82fdf2a37))
- blvm-node: ci: quieter tests; fix tidesdb_tests Arc<dyn Database> inference ([fe3615c29adc](https://github.com/BTCDecoded/blvm-node/commit/fe3615c29adc6e75ed542c297645ab71cab14834))
- blvm-node: ci: rustfmt tidesdb tests; crates.io UA + retries for verify fetch ([9ce0beb3a35e](https://github.com/BTCDecoded/blvm-node/commit/9ce0beb3a35e17613ef5041f05a3f4ef371b817b))
- blvm-node: ci(verify): clone blvm-spec and pass --spec-path to spec-lock ([8e6fd21954a0](https://github.com/BTCDecoded/blvm-node/commit/8e6fd21954a0f04d8b411c77367fc09f05e3c09b))
- blvm-node: tests: fix get_mempool arity and silence unused config warnings ([6ab19b6d39d8](https://github.com/BTCDecoded/blvm-node/commit/6ab19b6d39d84138eac990817067723ea0612985))
- blvm-node: tests(iroh): import TransportListener for local_addr() ([2fcbde796ddd](https://github.com/BTCDecoded/blvm-node/commit/2fcbde796dddd55619e7d2f118cbeb2d87459863))
- blvm-node: docs(contributing): warn about RAM when building all-features tests ([d86c72aea43a](https://github.com/BTCDecoded/blvm-node/commit/d86c72aea43a1b31d3448a450defb52960b2dc5c))
- blvm-node: ci: use default crate features for test and coverage jobs ([50a956c1377f](https://github.com/BTCDecoded/blvm-node/commit/50a956c1377f0a824f57f6c5562a5f3cd672e1a6))
- blvm-node: chore(tests): fix miniscript empty check and silence default-feature warnings ([6c6bf6500a77](https://github.com/BTCDecoded/blvm-node/commit/6c6bf6500a774f8168f74e8e1f07f8c076df7545))
- blvm-node: ci: add libssl-dev, --locked, update audit ignores and docs ([5c8eb530fa72](https://github.com/BTCDecoded/blvm-node/commit/5c8eb530fa72b4270b774c6127c41ba1a2cd64d3))
- blvm-node: refactor: apply rustfmt formatting across IBD, storage, and test files ([2e7f73cbca59](https://github.com/BTCDecoded/blvm-node/commit/2e7f73cbca59571381f3aa8d34e20177c8b45474))
- blvm-node: ci: drop --locked from blvm-node builds (library-style, no Cargo.lock) ([83092ca3cde1](https://github.com/BTCDecoded/blvm-node/commit/83092ca3cde10431493a2da0e1e6549537ab5975))
- blvm-node: ci: use DPkg::Lock::Timeout=120 instead of apt lock polling script ([f6965ba3bb2e](https://github.com/BTCDecoded/blvm-node/commit/f6965ba3bb2edc07c2c97cbd5d964640ab8fbdd2))
- blvm-node: ci: wipe registry/src after cache restore to fix parallel-job corruption ([d20e03adc866](https://github.com/BTCDecoded/blvm-node/commit/d20e03adc866cd998f67a5cad07de5bd3fc9b1e0))
- blvm-node: ci: isolate CARGO_HOME per runner to prevent registry extraction races ([601a6d69c1d0](https://github.com/BTCDecoded/blvm-node/commit/601a6d69c1d0644f7ef434dd79cac522ec32e4d3))
- blvm-node: ci: fix CARGO_HOME isolation — use RUNNER_TEMP in a step, not workflow env ([57e316d6b33b](https://github.com/BTCDecoded/blvm-node/commit/57e316d6b33ba16a19b23f6695aba2bd79b822bc))
- blvm-node: ci: remove --locked from cargo doc (no Cargo.lock committed) ([e4b7d420ad6b](https://github.com/BTCDecoded/blvm-node/commit/e4b7d420ad6b5c45e8d81b1ee039268c22c3aa65))
- blvm-node: ci: clean fuzz/target before build to avoid stale dep-info errors ([9e53e03b0af4](https://github.com/BTCDecoded/blvm-node/commit/9e53e03b0af4f98e6d47240882478419b76e3dc6))
- blvm-node: ci: shared dev build cache; fix clippy -D warnings [skip docs] ([91099d5db5c4](https://github.com/BTCDecoded/blvm-node/commit/91099d5db5c494b44ce3cb983037eff4cbec2ccd))
- blvm-node: chore: optional fibre/reed-solomon crc32; reqwest behind governance; drop redb default ([19829dfd3e60](https://github.com/BTCDecoded/blvm-node/commit/19829dfd3e605cb411c8e91d157239ee49dcf488))
- blvm-node: ci: add [skip_docs_fuzz] to skip docs and fuzz on push ([a20aaa04372a](https://github.com/BTCDecoded/blvm-node/commit/a20aaa04372afa3dbd6437d9931b4b647c52dff7))
- blvm-node: ci: retry apt-get on lock contention; keep paired skip tags [skip_docs] [skip_fuzz] ([3794273a6c6d](https://github.com/BTCDecoded/blvm-node/commit/3794273a6c6d16e207ed47272a297b1f704e4c41))
- blvm-node: ci: disable incremental builds, add test binary cleanup and weekly disk sweep [skip_docs] [skip_fuzz] ([c628256313d1](https://github.com/BTCDecoded/blvm-node/commit/c628256313d1541f35fcabced6823043db97ff7c))
- blvm-node: ci: add disk usage dump steps for space debugging [skip_docs] [skip_fuzz] ([c4d1d3866de3](https://github.com/BTCDecoded/blvm-node/commit/c4d1d3866de33f8b5d74e9d0fdd9a365ee398c59))
- blvm-node: ci: teardown job deletes run dir after all jobs; drop mtime guard on stale dir cleanup [skip_docs] [skip_fuzz] ([3a5ba2bede7f](https://github.com/BTCDecoded/blvm-node/commit/3a5ba2bede7f447624212a264846140967ba1986))
- blvm-node: ci: emergency pre-flight cleanup in setup; cleanup workflow deletes all stale dirs [skip_docs] [skip_fuzz] ([115482fa2649](https://github.com/BTCDecoded/blvm-node/commit/115482fa26492eb17352a8b3aeb027102edb2a3f))
- blvm-node: ci: replace slow version-check loop with single crates.io API call [skip_tests] [skip_docs] [skip_fuzz] [skip_verify] ([0d81f90dc15f](https://github.com/BTCDecoded/blvm-node/commit/0d81f90dc15feb6891eed1f2464fa078e4320c4f))
- blvm-node: ci: skip build-dev when [skip_tests]; build job accepts build-dev skipped [skip_docs] [skip_fuzz] [skip_tests] [skip_verify] ([997ee225a44a](https://github.com/BTCDecoded/blvm-node/commit/997ee225a44a83af025253a22e1124652fd5bdfb))
- blvm-node: ci: drop release-mode test build; allow-dirty on publish dry-run [skip_docs] [skip_fuzz] [skip_tests] [skip_verify] ([195c0ba52556](https://github.com/BTCDecoded/blvm-node/commit/195c0ba52556dc19fc9ca960a65b89eb8de60ac4))
- blvm-node: ci: remove useless cache save from build job [skip_docs] [skip_fuzz] [skip_tests] [skip_verify] ([e7be74c0111a](https://github.com/BTCDecoded/blvm-node/commit/e7be74c0111a56a2f608eb5d7369dde4737cd789))
- blvm-node: migrate secp256k1 usages to blvm-secp256k1; drop C FFI dep ([23e30eca8459](https://github.com/BTCDecoded/blvm-node/commit/23e30eca845971e0631140e5543c8587cd0948fe))
- blvm-node: deps: make mimalloc/libmimalloc-sys optional; move getrandom to dev-deps ([fe2168a7549e](https://github.com/BTCDecoded/blvm-node/commit/fe2168a7549e402a167e49f0e1dc056ed765477c))
- blvm-node: refactor: move ge_from_pubkey_bytes to top-level imports in ban_list_signing ([4b72e99394a5](https://github.com/BTCDecoded/blvm-node/commit/4b72e99394a5b69d35e6bfbd30f57c9eb8c3a487))
- blvm-node: docs: align CONTRIBUTING lockfile guidance with .gitignore ([771290306af1](https://github.com/BTCDecoded/blvm-node/commit/771290306af1c8152d77ccc3cf6be0bed6349194))
- blvm-node: net: fix four minor hardening gaps ([550dd0f1cfcf](https://github.com/BTCDecoded/blvm-node/commit/550dd0f1cfcf5df20b2f98fd095efc12898a88b9))
- blvm-node: perf: reduce IBD peak RSS and prevent staged-delta memory spikes ([322a7b4def39](https://github.com/BTCDecoded/blvm-node/commit/322a7b4def39ea24077284937bd29c0104aa6083))
- blvm-node: docs: README, governance stubs, bench paths, testnet compose [skip_ci] [skip ci] ([7ca493b800fc](https://github.com/BTCDecoded/blvm-node/commit/7ca493b800fc18de013c9b9b222bf1d0799811da))
- blvm-node: refactor: remove in-process ZMQ; use blvm-zmq module ([2ef6cd0fb13f](https://github.com/BTCDecoded/blvm-node/commit/2ef6cd0fb13f129200587c6d2c3d45193893b122))
- blvm-node: chore: clippy -D warnings; align cargo audit with hickory ignores ([bd6f927c660d](https://github.com/BTCDecoded/blvm-node/commit/bd6f927c660d2379564b3728e42890b402e4369c))
- blvm-node: chore(ibd): log [IBD_RESUME] and warn on missing UTXO watermark ([c5158c3b5234](https://github.com/BTCDecoded/blvm-node/commit/c5158c3b5234c12455f125c4fcfba6495fea1813))
- blvm-node: chore: fix missing rpc_overrides field in ModuleManifest/ModuleMetadata test initializers ([349ad8553ed6](https://github.com/BTCDecoded/blvm-node/commit/349ad8553ed66d711d4f1f85f885e0bef22aa626))
- blvm-node: ci(verify): assume deps pre-installed on runner; drop sudo install ([50149118afd1](https://github.com/BTCDecoded/blvm-node/commit/50149118afd1dcb7ba3915f0e8567882afac7e8f))
- blvm-node: ci(fuzz): replace 2-shard matrix with single parallel job using xargs -P$(nproc) [skip ci] ([cdfa5b49c014](https://github.com/BTCDecoded/blvm-node/commit/cdfa5b49c014ed797f9ef41a11d0502dec2390ec))
- blvm-node: ci: merge fuzz-build into fuzz job ([3a3c74e52a77](https://github.com/BTCDecoded/blvm-node/commit/3a3c74e52a77f8a3716816bd083eeed21728ed12))
- blvm-node: ci: skip native dep installs when already present on runner ([475b403ccf25](https://github.com/BTCDecoded/blvm-node/commit/475b403ccf253198fee41539cd9926e608a8e9fe))
- blvm-node: ci(fuzz): skip missing binaries instead of failing hard ([d14466a18a8d](https://github.com/BTCDecoded/blvm-node/commit/d14466a18a8d7394c37a2861b345a3c92d60719b))
- blvm-node: ci: use lld to prevent OOM linker kills on large crate ([12074ad096d7](https://github.com/BTCDecoded/blvm-node/commit/12074ad096d71cdf2e67134e6b640ec999472770))
- blvm-node: ci: redirect all build/cache/tmp paths from /tmp to /mnt/data ([e6a2a9c6d25d](https://github.com/BTCDecoded/blvm-node/commit/e6a2a9c6d25df8259b910140282d0a1ec88f476d))
- blvm-node: ci: nest TMPDIR inside per-run build dir (no top-level /mnt/data perms) ([7c3d87f2fc28](https://github.com/BTCDecoded/blvm-node/commit/7c3d87f2fc28d879fc2fb45c51edf1eb2e9c2600))
- blvm-node: ci: move build/cache/tmp paths under /mnt/data/bitcoin (runner perms) ([1d83a28764db](https://github.com/BTCDecoded/blvm-node/commit/1d83a28764db59a34af22252dd08a453c7ae413a))
- blvm-node: ci: use workspace-relative paths for all build/cache/tmp dirs ([81117f9aacfd](https://github.com/BTCDecoded/blvm-node/commit/81117f9aacfd0002df5c06864bf09247cd45479e))
- blvm-node: ci: drop TMPDIR override, only CARGO_TARGET_DIR needed off /tmp ([424ac1fbb951](https://github.com/BTCDecoded/blvm-node/commit/424ac1fbb9515794a491956b62096e8a7e272a3a))
- blvm-node: ci: skip pacman installs if packages already present on runner ([274fa53e9716](https://github.com/BTCDecoded/blvm-node/commit/274fa53e97167e03a0ff918858bec46634a87407))
- blvm-node: ci: fix runner disk cleanup path + low-space aggressive prune ([baf83cfa97b5](https://github.com/BTCDecoded/blvm-node/commit/baf83cfa97b582c8d1c01f6f7eec9717a246746d))
- blvm-node: ci: harder disk eviction, per-run TMPDIR, prune runner diag logs ([f78451318fa5](https://github.com/BTCDecoded/blvm-node/commit/f78451318fa55168eff9875fe735e9a9f7746358))
- blvm-node: ci: align build root across runners and fix TMPDIR on pooled hosts ([67ec709085ba](https://github.com/BTCDecoded/blvm-node/commit/67ec709085ba9e720473569930f53ee4b972897f))
- blvm-node: ci(setup): mkdir BLVM_BUILD_TARGET/TMPDIR after checkout ([fc901c50d080](https://github.com/BTCDecoded/blvm-node/commit/fc901c50d080d4c925d5275c4e1773dcf529d8b1))
- blvm-node: test(ipc): harden module IPC client tests for slow CI [skip_docs] [skip_verify] [skip_fuzz] ([75c5cb3bcec5](https://github.com/BTCDecoded/blvm-node/commit/75c5cb3bcec58ca5b94fd3fab2891ade0a2d1dd6))
- blvm-node: test(ipc): fix client tests when TMPDIR is long (sockaddr_un limit) ([af90ca6d2e82](https://github.com/BTCDecoded/blvm-node/commit/af90ca6d2e828cc8383cca65551ea9852f61c31e))
- blvm-node: style: rustfmt module_ipc_client_tests ([4d905d03476a](https://github.com/BTCDecoded/blvm-node/commit/4d905d03476ae471f4e74445693e2ab06b772989))
- blvm-node: test(ipc): share socket harness for server tests (CI sockaddr_un path) ([74e07bd86c70](https://github.com/BTCDecoded/blvm-node/commit/74e07bd86c70589ccef327f6afd2406736eefa05))
- blvm-node: chore: tighten CI clippy for tests and clean up module KV + misc clippy ([0e08a47dc8f6](https://github.com/BTCDecoded/blvm-node/commit/0e08a47dc8f6fcfb3396fc82eaafe85060f21099))
- blvm-node: chore(ci): enforce fmt/clippy; expect blvm-fibre in default modules ([1ce51712df6d](https://github.com/BTCDecoded/blvm-node/commit/1ce51712df6d7f4bcbf659bc241f0e1a0fc25394))
- blvm-node: chore(release): bump to 0.1.10 ([bb0467b24ef7](https://github.com/BTCDecoded/blvm-node/commit/bb0467b24ef7900e96f9dfa22d9d5b2b7829762a))
- blvm-node: ci(release): derive next patch from max used version ([e92a932cf979](https://github.com/BTCDecoded/blvm-node/commit/e92a932cf979e0240e1ea5bcc0ecc6d5462a0372))
- blvm-node: docs: align guides and examples with NodeConfig and blvm operator CLI ([d6d0e76355d1](https://github.com/BTCDecoded/blvm-node/commit/d6d0e76355d1b5dc0695151f134822bd810528d9))
- blvm-node: ci: align coverage cache root with main CI; document BLVM_RUNNER_BUILD_ROOT ([7a6aa3c84afa](https://github.com/BTCDecoded/blvm-node/commit/7a6aa3c84afa3008b3dac4515eae347fa0288f58))
- blvm-node: ci: remove Build(dev,shared) step; promote test/clippy/docs to first tier [no ci] ([8924cebfd35e](https://github.com/BTCDecoded/blvm-node/commit/8924cebfd35e600719a1ca1c34c2ef6c88fffcb5))
- blvm-node: ci: trigger publish for NoServerCertVerification Debug fix ([4673dd8bc22b](https://github.com/BTCDecoded/blvm-node/commit/4673dd8bc22be9909f598c60da93bac6b81e6a9d))
- blvm-node: perf(ibd): drain prefetched map + default-off per-op MuHash during IBD (Phase 0-B, 0-D) ([84d1016665a2](https://github.com/BTCDecoded/blvm-node/commit/84d1016665a2279e56729dc5bf902ea74b07c8f1))
- blvm-node: ibd: WAN multi-peer work-stealing download ([4e293dfecd36](https://github.com/BTCDecoded/blvm-node/commit/4e293dfecd36b52a8a488c0d5ef5e3959adb5dcb))
- blvm-node: ibd: revert WAN multi-peer to opt-in; reduce fail timeout to 1s ([eddbe4b23f36](https://github.com/BTCDecoded/blvm-node/commit/eddbe4b23f3606a993f4b8b55146a78ff0bd2a88))
- blvm-node: ibd: fix WAN multi-peer — 1 worker/peer + peer blacklisting ([ec7134a05fac](https://github.com/BTCDecoded/blvm-node/commit/ec7134a05facbced38da92e549057dc8b8578a42))
- blvm-node: style: rustfmt calculate_checksum spec_locked attributes ([648070fc5e5b](https://github.com/BTCDecoded/blvm-node/commit/648070fc5e5bec6723962a9feb0d1d53629a4d09))
- blvm-node: chore(ci): add self-hosted runner spec-lock install script ([822023f71a14](https://github.com/BTCDecoded/blvm-node/commit/822023f71a14060440de8fdd20bcef4befa3726b))
- blvm-node: test: raise blvm-node line coverage toward ~44.5% gate ([b9858690df7c](https://github.com/BTCDecoded/blvm-node/commit/b9858690df7c38feb2310e522673a3626343916d))
- blvm-node: refactor(rpc): remove mesh-specific core RPC handlers ([35b1393ce05d](https://github.com/BTCDecoded/blvm-node/commit/35b1393ce05d53bf2cc444e146d87f5cdb532815))
- blvm-node: docs: remove product-specific references from mesh tests and comments ([1a1104c560ac](https://github.com/BTCDecoded/blvm-node/commit/1a1104c560ac5749980e78cff9edd6e27c71d4f0))
- blvm-node: ci: prefer mold linker and cap test link parallelism ([48af386f0f01](https://github.com/BTCDecoded/blvm-node/commit/48af386f0f011efb2efc54bbad8a9210ed57fb32))
- blvm-node: ci: serialize runs and isolate per-run target dirs ([c2d5b0f8a9fc](https://github.com/BTCDecoded/blvm-node/commit/c2d5b0f8a9fc8e0fbafdd57f18977beb06be8e24))
- blvm-node: ci: serialize heavy jobs and fix fuzz target path ([75c3e3a5f8bd](https://github.com/BTCDecoded/blvm-node/commit/75c3e3a5f8bd30e54e960a8c21994354f7769484))
- blvm-node: revert(ci): undo runner disk/serialization workflow experiments ([045b3ec238ee](https://github.com/BTCDecoded/blvm-node/commit/045b3ec238ee79a6a2cba3baedfb6084eb72f836))
- blvm-node: test(registry): expect short method name from route_method ([e43e660c716e](https://github.com/BTCDecoded/blvm-node/commit/e43e660c716e87ff2095d4185819aba9da00733b))
- blvm-node: ci(fuzz): install cargo-fuzz with +nightly to avoid stable MSRV mismatch ([02eb3b2ce325](https://github.com/BTCDecoded/blvm-node/commit/02eb3b2ce325a688be2cae01d8e21520c5391d01))
- blvm-node: test: shorten integration stress tests and skip coverage suites in default CI ([3a148a6079bd](https://github.com/BTCDecoded/blvm-node/commit/3a148a6079bd0c687481f052338ea615066a2488))
- blvm-node: test: seed mining RPC tests with 8 blocks instead of 2016 ([0db3aaea3560](https://github.com/BTCDecoded/blvm-node/commit/0db3aaea3560a7b2a27959050303a8d019a94d3a))
- blvm-node: ci: drop redundant heed3 test step [skip ci] ([88181bd7d1e5](https://github.com/BTCDecoded/blvm-node/commit/88181bd7d1e5c6fe5507ecf95e0715e8016d48d0))
- blvm-node: ci(release): push tags with GITHUB_TOKEN and workflows permission ([ba172c9e0f61](https://github.com/BTCDecoded/blvm-node/commit/ba172c9e0f61a13178241c6ec1dba9e76b17a5d9))
- blvm-node: ci(release): create tags via GitHub Release API, not git push ([708a9bf93f6c](https://github.com/BTCDecoded/blvm-node/commit/708a9bf93f6c345fe60890cc0dc52d77bdd509f3))
- blvm-node: Revert "ci(release): create tags via GitHub Release API, not git push" ([e711960d0aba](https://github.com/BTCDecoded/blvm-node/commit/e711960d0aba85a32d699356f09838f85fa6edd2))
- blvm-node: Revert "ci(release): push tags with GITHUB_TOKEN and workflows permission" ([8cd97531065d](https://github.com/BTCDecoded/blvm-node/commit/8cd97531065df148bd2c1b39b5ed69e21d931264))
- blvm-node: ci(release): push release tags with REPO_ACCESS_TOKEN ([af3c2b3f606a](https://github.com/BTCDecoded/blvm-node/commit/af3c2b3f606a6b6c36f531c64de183ce3a514250))
- blvm-node: ci(fuzz): verify and reinstall nightly rustc on isolated runners ([45a8c6397bba](https://github.com/BTCDecoded/blvm-node/commit/45a8c6397bbaff76e23ea274ffc1ff79f5557677))
- blvm-node: style: rustfmt filter_ibd_download_peers test ([0321be3172ef](https://github.com/BTCDecoded/blvm-node/commit/0321be3172efc6a4a0fbe73be0f406b0b4c9daa7))
- blvm-node: style: rustfmt block pipeline test isolation changes ([d098138e899b](https://github.com/BTCDecoded/blvm-node/commit/d098138e899b31100f818b28d165ead35571c390))
- blvm-node: docs: align regtest RPC default to 18443 [skip ci] ([9874306a64e1](https://github.com/BTCDecoded/blvm-node/commit/9874306a64e17615b44eb93f8599875d0249a983))
- blvm-node: chore: satisfy cargo fmt and clippy -D warnings on blvm-node ([e961d3d65c7d](https://github.com/BTCDecoded/blvm-node/commit/e961d3d65c7d827ff24d26ee0dfa732a8742dcce))
- blvm-node: peel: P2P addr/address_db and tiny IBD signal/sync/outbound ([27decf064129](https://github.com/BTCDecoded/blvm-node/commit/27decf064129759a0ce54f7d0f0cd9f84ce548bf))
- blvm-node: dens-keep-ibd: park parallel IBD and mixed P2P leftover ([1a16d6bb4d97](https://github.com/BTCDecoded/blvm-node/commit/1a16d6bb4d97ca92bb9d57b17748f92a0724e876))
- blvm-node: dens-keep-engine: park IBD engine, heed3, and ckpt ops leftover ([dead6ec60ffb](https://github.com/BTCDecoded/blvm-node/commit/dead6ec60ffbe6ab0778cdd6fa35db68a3c64d66))
- blvm-node: dens-keep: T4 IBD splits, ibd-dev gate, and fuzz CUDA opt-out. ([e9fe5389450b](https://github.com/BTCDecoded/blvm-node/commit/e9fe5389450ba555e6d0311426594ae1d85303bf))
- blvm-node: chore(ci): retrigger after moving container images to /mnt/bulk. ([7d6dd525fd30](https://github.com/BTCDecoded/blvm-node/commit/7d6dd525fd30a68230d4d33937a4a7ae16cd2a41))
- blvm-node: perf(ibd): window assigner, UTXO engine on-disk index, pipelined validator ([c0579ee04271](https://github.com/BTCDecoded/blvm-node/commit/c0579ee04271b9d8ebff2d4ecebadea242e43259))
- blvm-node: ibd: tip-sync thread off the orchestrator (R-362); exact sub-ms wall timers (R-363) ([69b3e591afdb](https://github.com/BTCDecoded/blvm-node/commit/69b3e591afdbf2ebe58d35114f9ac2e12eca235c))
- blvm-node: ibd: drop flag-off hash_fetch and lock the H+1 assigner ([038793b19e7c](https://github.com/BTCDecoded/blvm-node/commit/038793b19e7cbc78e9c037e18a3653d1ed063d7c))
- blvm-node: ibd: young fan-in and a checkpoint tee that snapshots before unlock ([c9d847e175e5](https://github.com/BTCDecoded/blvm-node/commit/c9d847e175e5cc13ee9f6fb469f6ad60fd38c163))
- blvm-node: test(ibd): serialize body-dup counter snapshots ([8af3db620af4](https://github.com/BTCDecoded/blvm-node/commit/8af3db620af4ef3606e95d4610f49918739e4668))
- blvm-node: chore(node): rustfmt leftover hunks ([95cf3334657b](https://github.com/BTCDecoded/blvm-node/commit/95cf3334657b65fe8842c12c00b578b96a751c67))
- blvm-node: chore(node): rustfmt the scored tree and clear clippy doc warnings ([f02fc09d66c3](https://github.com/BTCDecoded/blvm-node/commit/f02fc09d66c3e463a91d7c36ad9048f491862324))
- blvm-node: test(ibd): expect the scored front duplicate, not a one-block peel ([a7edd6843474](https://github.com/BTCDecoded/blvm-node/commit/a7edd6843474792443b45165f02b6b5f92874da5))
- blvm-node: test(ibd): serialize probe-table tests on the ibd lock ([d6af8ee31c25](https://github.com/BTCDecoded/blvm-node/commit/d6af8ee31c255fec456826a3b59e352ef14d1c60))
- blvm-node: test(signet): validate genesis before storing its header ([8038268289e1](https://github.com/BTCDecoded/blvm-node/commit/8038268289e19940ae69c4ddddde9a5ebb5c3758))
- blvm-node: style(node): format the difficulty-ancestor lookup ([9394bb11369f](https://github.com/BTCDecoded/blvm-node/commit/9394bb11369fdf97edfcda100614908cb6d69795))
- blvm-node: test(miner): index the genesis header before connecting a mined block ([d0a123e32af1](https://github.com/BTCDecoded/blvm-node/commit/d0a123e32af111a9673c741697bc6315c384c596))
- blvm-node: style(miner): wrap the genesis header store ([883499366529](https://github.com/BTCDecoded/blvm-node/commit/883499366529e55222db4c1aba096b280609d2f4))
- blvm-node: refactor(ibd): name the heaviest parallel IBD stages ([6221d9a10aa4](https://github.com/BTCDecoded/blvm-node/commit/6221d9a10aa4dae2ff1d90eca849d4f1eb639f80))
- blvm-node: ci: add early disk cleanup to Test and Fuzz jobs ([c069bb8341f0](https://github.com/BTCDecoded/blvm-node/commit/c069bb8341f0dca6995dc5b3d154c0c64270301c))
- blvm-node: perf(ibd): reuse append and cold-lookup buffers ([c99ba098c6e2](https://github.com/BTCDecoded/blvm-node/commit/c99ba098c6e20cbf28420cad88611766e794510a))
- blvm-node: test(mining): match getblocktemplate height and mainnet rules ([4898d8f29847](https://github.com/BTCDecoded/blvm-node/commit/4898d8f2984702d0678947e74f192ceb8f23df98))
- blvm-node: style: fix formatting ([d6490ecb98bb](https://github.com/BTCDecoded/blvm-node/commit/d6490ecb98bb909397f25bcba095007e9d3606bc))
- blvm-node: style: rustfmt the testnet4 and resume changes so CI fmt --check passes ([ed36bc3ad746](https://github.com/BTCDecoded/blvm-node/commit/ed36bc3ad746b3877d521c9f3173dc7836b48925))
- blvm-node: test(node): encode the ckpool submitblock coinbase for the chain height ([70fdb5f3dcdd](https://github.com/BTCDecoded/blvm-node/commit/70fdb5f3dcdde60841e1094df97de6b6aaa07c0c))
- blvm-node: test(node): signet genesis leaves the UTXO set empty ([00618edd4add](https://github.com/BTCDecoded/blvm-node/commit/00618edd4addc76c182ed74106a0bff524093259))
- blvm-node: ci: run the test suite with --features rocksdb ([b79ba28b089f](https://github.com/BTCDecoded/blvm-node/commit/b79ba28b089f5de5ca289b5c18744b1d1413c920))
- blvm-node: test(node): key a merged ban by address with port zero ([a6e32f43006a](https://github.com/BTCDecoded/blvm-node/commit/a6e32f43006a3f3adfe74155b2abd1dbb4ac54aa))
- blvm-node: test(node): expect the block template at the chain tip plus one ([dcbeafd19c52](https://github.com/BTCDecoded/blvm-node/commit/dcbeafd19c52ad3ffeee7919f20db823c3233814))
- blvm-node: test(node): look up the template transaction with the RPC hash ([5b9c905ecc53](https://github.com/BTCDecoded/blvm-node/commit/5b9c905ecc53b56d3b042b948c7c71ff9fb0b9c1))
- blvm-node: test(node): query address UTXOs with the address index on ([81e20b8e8826](https://github.com/BTCDecoded/blvm-node/commit/81e20b8e882609186dfb13d374bd26852ace9c86))
- blvm-node: test(node): submit a block this node already mined onto genesis ([39025912a410](https://github.com/BTCDecoded/blvm-node/commit/39025912a410146320815ae1a05c71702a3459c8))
- blvm-node: test(node): a dust output stays out of the mempool ([e0c755bcd60d](https://github.com/BTCDecoded/blvm-node/commit/e0c755bcd60d3f419f46f9c7e4f146b7a34afc7b))
- blvm-node: test(ibd): serialise h-slow GetData latch reset with rotate-once tests ([6147bf618694](https://github.com/BTCDecoded/blvm-node/commit/6147bf61869499552ce806ecc994bf9fd0151983))
- blvm-node: test(node): require the result the harness used to skip ([cfdd4dfc7b8e](https://github.com/BTCDecoded/blvm-node/commit/cfdd4dfc7b8e744fcdf61c7373e24fec854b04e2))
- blvm-node: ci(node): install the current spec-lock before verify ([8f4aba5fe46b](https://github.com/BTCDecoded/blvm-node/commit/8f4aba5fe46b5667080cc29b6e6c2bb5a701dbf6))
- blvm-node: chore: sync package version with crates.io (0.1.73); commit Release version bump ([c38baa9d609f](https://github.com/BTCDecoded/blvm-node/commit/c38baa9d609f86dd64b7dfa6c7d7857685081254))
- blvm-node: ci: run PR checks ([482e0ca33a2a](https://github.com/BTCDecoded/blvm-node/commit/482e0ca33a2a012b8a66c5bfc9197816dc44a829))
- blvm-node: test(payment): use utils::new_request_id instead of the removed uuid crate ([12c326440b4d](https://github.com/BTCDecoded/blvm-node/commit/12c326440b4def5261b1e93f671ce100604b3fe5))
- blvm-node: style: rustfmt import order in payment_rest_integration_tests ([62daa4aa8594](https://github.com/BTCDecoded/blvm-node/commit/62daa4aa8594a5a37dd259ec51ae5b252e7c1d65))
- blvm-node: test(node): give tip updates a parent chainwork ([d8c9be5b8b4a](https://github.com/BTCDecoded/blvm-node/commit/d8c9be5b8b4aa1ebb3d59c575be7dcbd6baf649e))
- blvm-node: test(node): seed parent chainwork before a fabricated tip ([3e372cdf77ad](https://github.com/BTCDecoded/blvm-node/commit/3e372cdf77adc51b3e7d3a9cac9bc743e604d90f))
- blvm-node: ci(node): let rustup install beside the distro rustc ([b4243cf08222](https://github.com/BTCDecoded/blvm-node/commit/b4243cf08222ce9b24fcf7b81549be7b16d8cda9))
- blvm-node: style(node): satisfy clippy on the payment and RPC edits ([d5a3fd9a7be3](https://github.com/BTCDecoded/blvm-node/commit/d5a3fd9a7be38b14a1a2abd091957621c94fae3b))
- blvm-node: test(node): allow a new file inside the module sandbox ([a925ed6686b9](https://github.com/BTCDecoded/blvm-node/commit/a925ed6686b97179b4d863f0b4c12739050dab07))
- blvm-node: test(node): an empty pool and a missing event manager are errors ([028c3c974862](https://github.com/BTCDecoded/blvm-node/commit/028c3c97486261e5446e4b8e3e4c7c94109cec63))
- blvm-node: test(node): pass payment txids in RPC display order ([1a23b845c21a](https://github.com/BTCDecoded/blvm-node/commit/1a23b845c21a3fc79c48a20b83e654eea9082a06))
- blvm-node: test(node): empty chain REST matches the index and tip locks ([892af064d841](https://github.com/BTCDecoded/blvm-node/commit/892af064d8415e4e8a65b9afb5cb0e4659469652))
- blvm-node: test(node): logging is active only at debug or trace ([b3c5344e5cb7](https://github.com/BTCDecoded/blvm-node/commit/b3c5344e5cb7cce23dc0024f9c2f1124c4391146))
- blvm-node: test(node): getblockcount without storage is an error ([824e00b9e634](https://github.com/BTCDecoded/blvm-node/commit/824e00b9e634b1266e3c7bb8762e0c09c6b72121))
- blvm-node: docs: match getblockchaininfo and getpruneinfo examples to the RPC objects. ([f82d8c4a5299](https://github.com/BTCDecoded/blvm-node/commit/f82d8c4a529981d4fd69f74f9a5593a5bd404f63))
- blvm-node: docs: stop calling the consensus mining functions formally verified. ([7ade033ea801](https://github.com/BTCDecoded/blvm-node/commit/7ade033ea801e3419ab1d24248fc37401e05a967))
- blvm-node: ci: guard Build job against low disk before restoring the target cache. ([da8ab260afde](https://github.com/BTCDecoded/blvm-node/commit/da8ab260afde1a720b8386834f65b4ebd2d055af))
- blvm-node: test(rpc): pin limiter no-banking while full and remainder drop on fill. ([b86f56aac1e9](https://github.com/BTCDecoded/blvm-node/commit/b86f56aac1e9822c27293be1d72970965e1e2563))
- blvm-node: test(rest): send a full vault config so the unvault test creates its vault. ([129ad0d87627](https://github.com/BTCDecoded/blvm-node/commit/129ad0d87627055654c793fdc1ce4e0d0017c8e6))
- blvm-node: style(node): format the hunt-lock sources ([73005d47e575](https://github.com/BTCDecoded/blvm-node/commit/73005d47e5754d34adaeed0426a7862c199c9d1f))
- blvm-node: ci: stop cleanup steps from deleting concurrent runs' build dirs. ([978bdb5a2a01](https://github.com/BTCDecoded/blvm-node/commit/978bdb5a2a01340ab9ddb76770debe322fca5387))
- blvm-node: test(node): finish the handshake before the block arrives ([42fc025aa116](https://github.com/BTCDecoded/blvm-node/commit/42fc025aa1166d3767b37662ff4d3b659dac705c))
- blvm-node: test(rpc): cover testnet3, signet and testnet4 in validateaddress network tests ([5f0f61cd34dc](https://github.com/BTCDecoded/blvm-node/commit/5f0f61cd34dc80d2442e048bd6c634e0c27b2e1f))
- blvm-node: merge: take main's submitblock no-tip check in mining.rs ([e7d41e2f88e4](https://github.com/BTCDecoded/blvm-node/commit/e7d41e2f88e498d2d1df375c81eeb99f42eb8544))
- blvm-node: style(node): format the uninitialized-chain assertion ([91c165524655](https://github.com/BTCDecoded/blvm-node/commit/91c1655246551a0a415e92defef5f84771098437))
- blvm-node: test(node): keep getblockchaininfo softforks coverage on an initialized regtest chain ([4ed680ff7cae](https://github.com/BTCDecoded/blvm-node/commit/4ed680ff7caeb9a5b5a55eb24328fc58908d14a2))
- blvm-node: Bump version to 0.1.79 for release [skip ci] ([e17062905f10](https://github.com/BTCDecoded/blvm-node/commit/e17062905f104093c53f77366bafb790cf22b6d1))
- blvm-node: Bump version to 0.1.80 for release [skip ci] ([19fe42d58ab5](https://github.com/BTCDecoded/blvm-node/commit/19fe42d58ab55a73c021806533b21447a98869bd))
- blvm-node: Move the payment state machine into blvm-payment. ([9cdcd299d421](https://github.com/BTCDecoded/blvm-node/commit/9cdcd299d421b4160831c59f691e0e07a1760a3f))
- blvm-node: Test assume_valid_hash display hex and byte arrays. ([22ef7c2ee7b2](https://github.com/BTCDecoded/blvm-node/commit/22ef7c2ee7b2d0095d974cdb3845b63415bc3b56))
- blvm-node: Bridge missing parent chainwork before advancing the tip. ([5039c6caead1](https://github.com/BTCDecoded/blvm-node/commit/5039c6caead16e7303ebf0ef2a2fab7861d43d23))
- blvm-node: Latch Shared when startup swap is under 15% free. ([a4b26fec6f85](https://github.com/BTCDecoded/blvm-node/commit/a4b26fec6f85e102d913056826a0508c06c96a19))
- blvm-node: Run cargo fmt on main after 22ef7c2 ([c8f32133ba87](https://github.com/BTCDecoded/blvm-node/commit/c8f32133ba871b27191fcffd135df124193b2fcb))
- blvm-node: Keep a caught-up node on the public tip. ([5340fac95c97](https://github.com/BTCDecoded/blvm-node/commit/5340fac95c97d0736f6f38cda470ce7aa809f914))
- blvm-node: style(node): cargo fmt after the tip and undo repair ([59367bae6051](https://github.com/BTCDecoded/blvm-node/commit/59367bae605169d369df6c5766137718a2f54a43))
- blvm-node: Bump version to 0.1.81 for release [skip ci] ([e9f256bfa430](https://github.com/BTCDecoded/blvm-node/commit/e9f256bfa4307e0c744dc396e97a794e91cbceee))
- blvm-node: Bump version to 0.1.83 for release [skip ci] ([378855788624](https://github.com/BTCDecoded/blvm-node/commit/378855788624e5511bd574a0045e77bc51a64011))
- blvm-node: style(node): wrap the covered-front assertion ([bf6d9eefb0bc](https://github.com/BTCDecoded/blvm-node/commit/bf6d9eefb0bc08a86fb0bf216b19089018295b6b))
- blvm-node: Store the checked mainnet assume-valid hash and bake production IBD defaults. ([0f9776e9b918](https://github.com/BTCDecoded/blvm-node/commit/0f9776e9b918efb25bdcd6278a1c5d51e0a6d036))
- blvm-node: style(node): format the mempool and template fixes ([74eb0a4c199d](https://github.com/BTCDecoded/blvm-node/commit/74eb0a4c199d7ea92e40d972affe49e2f2b5fe9a))
- blvm-node: Bump version to 0.1.84 for release [skip ci] ([58ea6d7a988a](https://github.com/BTCDecoded/blvm-node/commit/58ea6d7a988aa24e22579bc6c42846472faaa292))
- blvm-node: docs: count the 13 functions proved from the body ([d948b3f46ffe](https://github.com/BTCDecoded/blvm-node/commit/d948b3f46ffe8dedb2c26427057a2aa5658f9bc1))
- blvm-node: docs: call this crate the BLVM node and point links at the documentation host ([e2f5d1d3eb92](https://github.com/BTCDecoded/blvm-node/commit/e2f5d1d3eb9249ed755880180e94b4dab590c5b3))
- blvm-node: Bump version to 0.1.86 for release [skip ci] ([b1c1b79cf38a](https://github.com/BTCDecoded/blvm-node/commit/b1c1b79cf38a456605a3df5f38f9b8a34f925d4a))
- blvm-node: Bump version to 0.1.87 for release [skip ci] ([f1fb97c44366](https://github.com/BTCDecoded/blvm-node/commit/f1fb97c443662c35122e07376e83e80cfca977ce))
- blvm-node: Drop TidesDB and land the fenced storage boundary with the new wire paths. ([6dd5964a7761](https://github.com/BTCDecoded/blvm-node/commit/6dd5964a77618471fdc12375bda4d438c5ef833a))
- blvm-node: Advertise NODE_FIBRE from the loaded module and let WASM guests read blocks. ([f7bd23731e2c](https://github.com/BTCDecoded/blvm-node/commit/f7bd23731e2cfbd16db092b6df9ae45ecf385614))
- blvm-node: Keep spec-lock and the extra databases off the default node. ([90f890ff74a5](https://github.com/BTCDecoded/blvm-node/commit/90f890ff74a56a862145e2cb18f1fbd76eccef53))
- blvm-node: style: reflow network helpers and a header test ([cc06dad2d61f](https://github.com/BTCDecoded/blvm-node/commit/cc06dad2d61f3bae1890324db3d40cdda3c92e5b))
- blvm-node: revert(node): remove the bundled testnet3 map ahead of F21 ([7108c0f94671](https://github.com/BTCDecoded/blvm-node/commit/7108c0f94671ed5866a5be5074c0e480676ed0a1))
- blvm-node: revert(node): remove the bundled coin height check ahead of F33 ([7678f50d0852](https://github.com/BTCDecoded/blvm-node/commit/7678f50d085274d9b4e249451d67f1bd48d01bac))
- blvm-node: revert(node): restore the exact Failed commitment check ahead of F34 ([91268e74502f](https://github.com/BTCDecoded/blvm-node/commit/91268e74502faac8aa0d7ca5afc1f1834e09fd2f))
- blvm-node: test(node): fail when a matching witness list is cloned ([21469c0b7185](https://github.com/BTCDecoded/blvm-node/commit/21469c0b7185ecb77e5ec4c3e59fe99b6badb740))
- blvm-node: revert(node): split the tip update ahead of F2 ([538c59ddbd18](https://github.com/BTCDecoded/blvm-node/commit/538c59ddbd18e9a25473e9db7b245fabda8f989f))
- blvm-node: test(node): fail when the startup body log probes again ([0ebf82d7129e](https://github.com/BTCDecoded/blvm-node/commit/0ebf82d7129e421820d1373a1a4fd3bc4c17bbdb))
- blvm-node: revert(node): leave the custom tx index ahead of F5 ([5ca8f266fd2f](https://github.com/BTCDecoded/blvm-node/commit/5ca8f266fd2f3835f1fb17b314ddae7c1efc8207))
- blvm-node: style(node): fit the fork-choice entry signature ([cedc912f8788](https://github.com/BTCDecoded/blvm-node/commit/cedc912f8788d7dee5200520e419d6dca9b13c84))
- blvm-node: style(node): format the module, network, and fee estimator diffs CI rejects ([9865cfb05c5a](https://github.com/BTCDecoded/blvm-node/commit/9865cfb05c5ab1e94a241d8586d3482729ff3c34))
- blvm-node: test(node): store the snapshot header before loadtxoutset ([890e44a3b5ee](https://github.com/BTCDecoded/blvm-node/commit/890e44a3b5ee4304654b7ae7b6c7c4e70157c8fc))
- blvm-node: test(node): wait out the dandelion stem jitter window ([c1febb452eea](https://github.com/BTCDecoded/blvm-node/commit/c1febb452eea9872892f4b64577ee08fc7636069))
- blvm-node: test(node): wait out the dandelion jitter in the suite too ([0efeccd2e697](https://github.com/BTCDecoded/blvm-node/commit/0efeccd2e697b1d2393a210922d2debde93d7bc0))
- blvm-node: test(node): a module publishes ModuleEvent, not a chain event ([43ca3be402c4](https://github.com/BTCDecoded/blvm-node/commit/43ca3be402c4104fa35889501b10589e65c771dd))
- blvm-node: test(node): migrate the Core fixture into a directory inside it ([36fd3286bc48](https://github.com/BTCDecoded/blvm-node/commit/36fd3286bc4889aca760d4065f70b71547e774cc))
- blvm-node: Bump version to 0.1.88 for release [skip ci] ([b491aebbd1c9](https://github.com/BTCDecoded/blvm-node/commit/b491aebbd1c98b5fe475400748523608dc05a807))
- blvm-node: Bump version to 0.1.89 for release [skip ci] ([9c0a2d121657](https://github.com/BTCDecoded/blvm-node/commit/9c0a2d121657ccbcc7f1457570391647df02000c))
- blvm-node: Bump version to 0.1.90 for release [skip ci] ([4096a13abc85](https://github.com/BTCDecoded/blvm-node/commit/4096a13abc855063a906feb66acd7d5d21b6efcd))
- blvm-node: Drop the user-facing secp-gpu feature. ([e906796b94a2](https://github.com/BTCDecoded/blvm-node/commit/e906796b94a201183284c4b98866360d54f9bdf4))
- blvm-node: docs: match the mempool default and the ZMQ sequence body ([e0a4f8171101](https://github.com/BTCDecoded/blvm-node/commit/e0a4f817110163ede5d089c1717aff057fcae2e0))
- blvm-node: Bump version to 0.1.91 for release [skip ci] ([9aa36d2126a8](https://github.com/BTCDecoded/blvm-node/commit/9aa36d2126a87966d7e02053a70aa2649216553d))
- blvm-node: Bump version to 0.1.92 for release [skip ci] ([794cc2940a28](https://github.com/BTCDecoded/blvm-node/commit/794cc2940a28e300b0a745dbd774a5ab8fe5268e))
- blvm-node: refactor(node): move large test modules out of the implementation files ([a1c44b4083f4](https://github.com/BTCDecoded/blvm-node/commit/a1c44b4083f4b644b5ce91b252d01c41e19445c0))
- blvm-node: test(node): assert one existing reject from each public entry ([36bb40c7e9a3](https://github.com/BTCDecoded/blvm-node/commit/36bb40c7e9a3f805274fa7e1bda30d0a6c082560))
- blvm-node: test(node): rustfmt the moved test modules; bind the IPC test socket under /tmp ([7e1ff3700192](https://github.com/BTCDecoded/blvm-node/commit/7e1ff37001929b375830af9a849793f64b3f88f7))
- blvm-node: test(node): run the redb-off rejection test only when redb is off ([1fac4f106cbe](https://github.com/BTCDecoded/blvm-node/commit/1fac4f106cbee3fe555c30f8128a4a6665b10d47))
- blvm-node: Add a pull request template for the governance classification. ([61511f88935d](https://github.com/BTCDecoded/blvm-node/commit/61511f88935d4b01864234316fb6ca9c76c66baf))
- blvm-node: Ask the failure mode and the repository hazard on the pull request template. ([24400a7c6525](https://github.com/BTCDecoded/blvm-node/commit/24400a7c6525b93b1bf8a35d7f3e8e089d039642))
- blvm-node: Open the release version bump as a pull request. ([968dea6052df](https://github.com/BTCDecoded/blvm-node/commit/968dea6052dfab7cbbb6d556d281f887e2fdff2b))
- blvm-node: Fail the release when the version pull request is not opened. ([bed61dfd2a1f](https://github.com/BTCDecoded/blvm-node/commit/bed61dfd2a1fcf20a976484ab4f01a66002ff978))
- blvm-node: Open the release version bump as a pull request [skip ci] ([1ccbdf80811e](https://github.com/BTCDecoded/blvm-node/commit/1ccbdf80811ec842cffb9729bf45455f5131753e))
- blvm-node: Say what a green Z3 run accepts. ([b021363fee9f](https://github.com/BTCDecoded/blvm-node/commit/b021363fee9fb65eff632e145eb9ae1ed1f19223))
- blvm-node: test(node): capture the spawn log from the real spawn path ([6ccad88b7d58](https://github.com/BTCDecoded/blvm-node/commit/6ccad88b7d58c63582d9608b8b986519b4a6a6a0))
- blvm-node: style(node): satisfy rustc 1.91 clippy ([87f7624dcdea](https://github.com/BTCDecoded/blvm-node/commit/87f7624dcdea4dd53003037e6534dbbed09e2da0))
- blvm-node: test(node): reject a mismatched probe hash and more mempool previews ([d5ccc90f7775](https://github.com/BTCDecoded/blvm-node/commit/d5ccc90f77759420554f3e86aa223ee1b791cfff))
- blvm-node: docs(node): publish the vulnerability reporting policy ([0266e075ff76](https://github.com/BTCDecoded/blvm-node/commit/0266e075ff76a33b7e0d5b9561081a8f5654137e))
- blvm-node: style(node): wrap the mempool reject helper ([d83a17e78b17](https://github.com/BTCDecoded/blvm-node/commit/d83a17e78b17e70341b8d8019215861d5845e550))
- blvm-node: test(node): isolate the GC fence and the in-reorder flag ([5ee7751e1737](https://github.com/BTCDecoded/blvm-node/commit/5ee7751e1737ffe8f69a9ee0e5d2d3a5111d9405))
- blvm-node: ci(node): do not fail tests when the debug cache will not fit ([11b95027e7ac](https://github.com/BTCDecoded/blvm-node/commit/11b95027e7ac8f5db366c8ab41b8e90a55138de6))
- blvm-node: ci(node): verify with the current spec-lock ([fbf741c5d19a](https://github.com/BTCDecoded/blvm-node/commit/fbf741c5d19a0ac0d0ab7b37d3409ef1e1fbf808))
- blvm-node: build(node): add the minimal feature set ([a18de8953bd5](https://github.com/BTCDecoded/blvm-node/commit/a18de8953bd537223564012008259496c1b58b9b))
- blvm-node: ci(node): require a freeze marker on validation paths ([f9641f0c68eb](https://github.com/BTCDecoded/blvm-node/commit/f9641f0c68ebe79ea1268fbc2470baf036611495))
- blvm-node: docs(node): add the reporting policy and a reconstructed changelog ([41c775055455](https://github.com/BTCDecoded/blvm-node/commit/41c77505545525ddf354bd059b579c90e89cd159))
- blvm-node: ci(node): accept cargo-deny 0.20 advisory fields ([270ec7bb190f](https://github.com/BTCDecoded/blvm-node/commit/270ec7bb190f2f7164fa12c4308cc30ab5c3f744))
- blvm-node: test(node): use a generic name in the module rename fixture ([d42aba627986](https://github.com/BTCDecoded/blvm-node/commit/d42aba62798654f86e98f16d135ec27b3835dbe8))
- blvm-node: style(node): rustfmt the systemd notify helpers ([a36ceb98cdc5](https://github.com/BTCDecoded/blvm-node/commit/a36ceb98cdc56657592bb915b98dd35bc59a8e5f))
- blvm-node: style(node): satisfy clippy on the prune and autorepair paths ([8bbde15e8859](https://github.com/BTCDecoded/blvm-node/commit/8bbde15e88598c148a8adc5140e1e905aac56a46))
- blvm-node: style(node): collapse the duplicate-txid mempool check ([610b114b6b75](https://github.com/BTCDecoded/blvm-node/commit/610b114b6b7552ceaf3c7deab075f63091b636cb))
- blvm-node: style(node): rustfmt the mempool standardness checks ([ecbdfce23ef1](https://github.com/BTCDecoded/blvm-node/commit/ecbdfce23ef12a26a6f84ae5d2ae4e2b95f54657))
- blvm-node: style(node): rustfmt the shutdown and reconnect paths ([65bf5dcf6705](https://github.com/BTCDecoded/blvm-node/commit/65bf5dcf6705340d46f8cba9782f704b6a00bef4))
- blvm-node: style(node): clear the clippy warnings that blocked the crate publish ([eb4753d78e6c](https://github.com/BTCDecoded/blvm-node/commit/eb4753d78e6c71ae2d341368cd7082965bc5716c))
- blvm-node: ci(node): keep line tables instead of full debuginfo in CI builds ([5fc34c72c26d](https://github.com/BTCDecoded/blvm-node/commit/5fc34c72c26d12f6a6fb4695de06f84bf1e8ba3e))
- blvm-node: Bump version to 0.1.101 for release [skip ci] ([6a8da0a60dfa](https://github.com/BTCDecoded/blvm-node/commit/6a8da0a60dfa29563e4cb0bf722c36a12310fbbb))
- blvm-node: mempool: operator keys for OP_RETURN size, count, and scriptSig size (#46) ([ae62244c7973](https://github.com/BTCDecoded/blvm-node/commit/ae62244c79734f0f90ca392e6b1d30bd14256632))
- blvm-node: ci: pin cargo-deny and cargo-semver-checks to Rust 1.91-compatible versions ([9409126bf8af](https://github.com/BTCDecoded/blvm-node/commit/9409126bf8af17834b6afd89a1381fceb1e842f5))
- blvm-node: style(node): rustfmt the checkpoint interval and fence asserts (#66) ([971975bf69ca](https://github.com/BTCDecoded/blvm-node/commit/971975bf69ca1e7a1c7e339c674938dcf566416c))
- blvm-node: Bump version to 0.1.102 for release [skip ci] ([4b39f7fd6443](https://github.com/BTCDecoded/blvm-node/commit/4b39f7fd64439e347a3604120f34789a76054fc2))
- blvm-node: chore: commit Cargo.lock and drop stale audit suppressions (#64) ([151bca99222f](https://github.com/BTCDecoded/blvm-node/commit/151bca99222f9f178a8c78e1ae4cd5b91b8fae9b))
- blvm-node: style(node): rustfmt the engine tip and satisfy clippy ([5daab83a5df6](https://github.com/BTCDecoded/blvm-node/commit/5daab83a5df6ad16c33196d72728b5e120747d64))
- blvm-node: Bump version to 0.1.103 for release [skip ci] ([2633184ec9e6](https://github.com/BTCDecoded/blvm-node/commit/2633184ec9e6b224f84b67db7857ca1216899355))
- blvm-node: test: serialize GC-fence writers under serial(ibd) (#70) ([1bd26920b030](https://github.com/BTCDecoded/blvm-node/commit/1bd26920b030d0e045312eec6acbc59529e59a28))
- blvm-node: ci(node): cap parallel rustc jobs in Test, Clippy and Fuzz [skip release] (#71) ([45891488c9dd](https://github.com/BTCDecoded/blvm-node/commit/45891488c9dd29dd0df7bcdc86a7c2d3fca08c2b))
- blvm-node: ci(node): bump the root Cargo.lock entry in the release version bump [skip release] (#69) ([6af25e163c24](https://github.com/BTCDecoded/blvm-node/commit/6af25e163c24b7d8925ce16c732c69625007f17e))
- blvm-node: style(node): rustfmt the Landlock EBADFD regression ([fe12764e7f29](https://github.com/BTCDecoded/blvm-node/commit/fe12764e7f291b70f5efe39f6d8d2bf70205dac9))
- blvm-node: Bump version to 0.1.104 for release [skip ci] ([a822db682192](https://github.com/BTCDecoded/blvm-node/commit/a822db6821929838c0c1f6e834dab49dc73e64c2))
- blvm-node: Bump version to 0.1.105 for release [skip ci] ([b8a107065995](https://github.com/BTCDecoded/blvm-node/commit/b8a10706599541a2965afd399aa5006cc5c14958))
- blvm-node: Bump version to 0.1.106 for release [skip ci] ([72fd4a6ac9c9](https://github.com/BTCDecoded/blvm-node/commit/72fd4a6ac9c9e06391ccd1b0bce670bf7b95c391))
- blvm-node: refactor(node): share header hashing, short ids, and compact-size writes ([b6af88695876](https://github.com/BTCDecoded/blvm-node/commit/b6af88695876be5f8379c907c1321fc956e7d810))
- blvm-node: Bump version to 0.1.107 for release [skip ci] ([80b73a0eb040](https://github.com/BTCDecoded/blvm-node/commit/80b73a0eb0407659caea28eb55a2959470777b26))
- blvm-node: style(node): rustfmt header skip and presync release tests ([32e1064f20c0](https://github.com/BTCDecoded/blvm-node/commit/32e1064f20c00abf1794b18313ccc331149f24da))
- blvm-node: docs(node): state the assume-valid burial and production gate ([9bf34160613c](https://github.com/BTCDecoded/blvm-node/commit/9bf34160613c8e69ec8e492a1cfff59b7dc075c4))
- blvm-node: style(node): clear fmt and clippy warnings on the tip-SLA branch ([252754a670de](https://github.com/BTCDecoded/blvm-node/commit/252754a670deec0b89ddf3aa135663ef3cc36bbd))
- blvm-node: ci: give sccache a short unix socket path ([a2c672c7d315](https://github.com/BTCDecoded/blvm-node/commit/a2c672c7d315ec802bfb78f898bbb2ca6b4c3492))
- blvm-node: ci: give sccache a short unix socket path ([9cdc5f5a29ad](https://github.com/BTCDecoded/blvm-node/commit/9cdc5f5a29ad431ce9cc39194072f0a7158ac0e3))
- blvm-node: ci: give sccache a short unix socket path ([7fbb43278246](https://github.com/BTCDecoded/blvm-node/commit/7fbb432782463cfce016d8d7f855298d73d5ecfd))
- blvm-node: ci: keep sccache's startup socket under a short TMPDIR ([542436992a13](https://github.com/BTCDecoded/blvm-node/commit/542436992a139a45fa5fc5f83b9363ed56d9c1aa))
- blvm-node: ci: keep sccache's startup socket under a short TMPDIR ([2762e35b92e5](https://github.com/BTCDecoded/blvm-node/commit/2762e35b92e581c30269fc10361fa2356d49aa9c))
- blvm-node: ci: keep sccache's startup socket under a short TMPDIR ([1b67b8318f21](https://github.com/BTCDecoded/blvm-node/commit/1b67b8318f21b477db202d86485be2cbfb81a2e9))
- blvm-node: ci: pick the linker and temp dir on the compiling host ([742029749e27](https://github.com/BTCDecoded/blvm-node/commit/742029749e2794ea92431331b88a717982ff0b73))
- blvm-node: ci: pick the linker and temp dir on the compiling host ([d72fe92aac5f](https://github.com/BTCDecoded/blvm-node/commit/d72fe92aac5f8c00103a7e78b191e3016d8e667d))
- blvm-node: ci: pick the linker and temp dir on the compiling host ([9c04eadebb5d](https://github.com/BTCDecoded/blvm-node/commit/9c04eadebb5dc55cc5a879ef476827999de877f7))
- blvm-node: style(storage): satisfy rustc 1.91 clippy on the import path ([0ba270447e62](https://github.com/BTCDecoded/blvm-node/commit/0ba270447e625bdadd7f00058456721b46926a62))
- blvm-node: style(storage): satisfy rustc 1.91 clippy on the import path ([d8d157c5070f](https://github.com/BTCDecoded/blvm-node/commit/d8d157c5070fcd052bb58cbe8bc53e4da372ddc0))
- blvm-node: style(storage): satisfy rustc 1.91 clippy on the import path ([51ba8fc97f28](https://github.com/BTCDecoded/blvm-node/commit/51ba8fc97f2810d485b4337cb2bc323540db480e))
- blvm-node: test(storage): build the fdatasync counter on the runner ([5150fadb7746](https://github.com/BTCDecoded/blvm-node/commit/5150fadb7746601fdbe75d394f3d3dacb9d50169))
- blvm-node: test(storage): build the fdatasync counter on the runner ([8c11ba68b87a](https://github.com/BTCDecoded/blvm-node/commit/8c11ba68b87a7496607cf424e843bf0e8bdb7437))
- blvm-node: test(storage): build the fdatasync counter on the runner ([22603802f8ea](https://github.com/BTCDecoded/blvm-node/commit/22603802f8ea679a86c7d7e214fd7ab2d001fda6))
- blvm-node: test(rpc): give REST address fixtures a mainnet datadir ([08e2bf7e1394](https://github.com/BTCDecoded/blvm-node/commit/08e2bf7e1394c766cc5686e0b0a4fe87eb9e33d0))
- blvm-node: test(rpc): give REST address fixtures a mainnet datadir ([6d9e3a4a2f43](https://github.com/BTCDecoded/blvm-node/commit/6d9e3a4a2f43ab0e1b134d4503706946ab65d737))
- blvm-node: test(rpc): give REST address fixtures a mainnet datadir ([459711fccd62](https://github.com/BTCDecoded/blvm-node/commit/459711fccd629107484a6405c6956e1bc86979d6))
- blvm-node: style(node): format the OutputKV size assert ([4256829621d9](https://github.com/BTCDecoded/blvm-node/commit/4256829621d9b981c34008825f978accbf2aaf9a))
- blvm-node: test(node): drop unused imports and needless mut in tests ([06f49e35f8a7](https://github.com/BTCDecoded/blvm-node/commit/06f49e35f8a7a41658beccd9cfb99747d7963016))
- blvm-node: test(node): keep Arc available to the redb storage tests ([83f7c5260af0](https://github.com/BTCDecoded/blvm-node/commit/83f7c5260af00b1aaa2a2429018952ed975f1f8d))
- blvm-node: test(node): serialize Core storage env overrides ([2cc62f49129d](https://github.com/BTCDecoded/blvm-node/commit/2cc62f49129d266a9aeb810f749c0f2c968813dd))
- blvm-node: test(node): keep flush-path tip tests from resetting each other ([f22a1cd0f962](https://github.com/BTCDecoded/blvm-node/commit/f22a1cd0f962e37bc7305a332713bbc3a7a9694e))
- blvm-node: test(node): keep flush-path tip tests from resetting each other ([7f1a6d080ff0](https://github.com/BTCDecoded/blvm-node/commit/7f1a6d080ff0796d8f470b403c9f24f5d5c0ca34))
- blvm-node: perf(ibd): prune out-of-range compacted DiskSegments and stop view-RAM thrash ([4119b09f4b50](https://github.com/BTCDecoded/blvm-node/commit/4119b09f4b506be3a4abc4ca309dbfc72da4edbe))
- blvm-node: perf(ibd): range-normalize Directory buckets and use zero-copy io_uring slab ([55f5cad3a3de](https://github.com/BTCDecoded/blvm-node/commit/55f5cad3a3de3278c7d9a0f3642246983d4212c5))
- blvm-node: perf(ibd): coalesce same-page sorted reads in UtxoTable io_uring fetch ([03ce6c6aa983](https://github.com/BTCDecoded/blvm-node/commit/03ce6c6aa983eec7d5bd2df89eb19ecb671758c1))
- blvm-node: perf(ibd): apply incremental Phase 3 UTXO delta for small tip catch-ups ([0cfccd615f17](https://github.com/BTCDecoded/blvm-node/commit/0cfccd615f175ad545c7204e8d4ddca0f551d2d1))
- blvm-node: ci: rerun full CI after retarget to main ([e9a00c8710ec](https://github.com/BTCDecoded/blvm-node/commit/e9a00c8710ec90d883fdb1016478d4eef07d0de1))
- blvm-node: ci: rerun full CI after retarget to main ([5c5798dc3c9a](https://github.com/BTCDecoded/blvm-node/commit/5c5798dc3c9a369e6ee63da8595389df10438ea3))
- blvm-node: Bump version to 0.1.120 for release [skip ci] ([9780f6e9f3f9](https://github.com/BTCDecoded/blvm-node/commit/9780f6e9f3f944a7019c1278dd987d5d9bd370e9))
- blvm-node: ci: record the published version on main ([441e641aaf28](https://github.com/BTCDecoded/blvm-node/commit/441e641aaf28947e480259b009d70c949f90dad4))
- blvm-node: ci: retrigger checks for the version-landing workflow ([c0c111ea1443](https://github.com/BTCDecoded/blvm-node/commit/c0c111ea1443bb2a99e44f1206f7d636430976de))
- blvm-node: perf(ibd): cut tip-hole stalls, view-RAM preads, drain probes, and serial append (#122) ([22ac530ac7fa](https://github.com/BTCDecoded/blvm-node/commit/22ac530ac7fa185c0cefa0b4cd59f36858139f37))
- blvm-node: perf(ibd): adaptive near-tip hedging, serial indexed MemoryRun queries, and hot DiskIndex residency (#123) ([5ba0dc47c578](https://github.com/BTCDecoded/blvm-node/commit/5ba0dc47c57874453b8cc4c02fd4eb238088b4c1))
- blvm-node: perf(ibd): eliminate hot-path smaps mmap_lock freezes and bound historical undo writes (#125) ([6bebae7350a1](https://github.com/BTCDecoded/blvm-node/commit/6bebae7350a141fadfecc130da7360fcc862bce2))
- blvm-node: perf(ibd): hedge full stalled tiles up to +512 and use 50ms genesis gap poll (#124) ([bddd9e07d94a](https://github.com/BTCDecoded/blvm-node/commit/bddd9e07d94a1c429c300b8d780b119c2a4ccd48))
- blvm-node: perf(ibd): fix DiskIndex orphaned cold-run compaction and add MemoryRun bloom prefetch (#126) ([cb6d8532c5ca](https://github.com/BTCDecoded/blvm-node/commit/cb6d8532c5ca08b3a9fddb2cc1bd2bd5df284e13))
- blvm-node: perf(ibd): cut duplicate wire waste, fix DiskIndex multi-base compaction, and widen Phase 3 sort tier ([21bb3f5e2eb5](https://github.com/BTCDecoded/blvm-node/commit/21bb3f5e2eb56180c4be244c5f251a4acb1c2435))
- blvm-node: perf(ibd): deep disk staging, presorted MemoryAge[0] append, non-blocking dispatch, 0-GC DiskIndex skip, pre-tip ckpt ([e87da540aa12](https://github.com/BTCDecoded/blvm-node/commit/e87da540aa12b9621b445ae6dbbd295330fc5564))
- blvm-node: perf(ibd): inject deep-staged blockstore batches before coordinator timer_park ([e0f0cdafb3c1](https://github.com/BTCDecoded/blvm-node/commit/e0f0cdafb3c1b3b5e7ccd7e105c6114f5a23005b))
- blvm-node: ci: merge the release version bump through a pull request ([283f6bdc66d4](https://github.com/BTCDecoded/blvm-node/commit/283f6bdc66d41f83020e57a7ccdde77442b6aa32))
- blvm-node: perf(ibd): pack OutputKV to 48B, mmap hot segment bodies, and widen fast-peer tiles + runway hedge ([b2ea5d92b54d](https://github.com/BTCDecoded/blvm-node/commit/b2ea5d92b54d7a15a0769d9107e2516a37002980))
- blvm-node: perf(ibd): compact utxo flat table, parallel bloom, zero-copy pass2, tighter hot compaction ([c8254634f7ec](https://github.com/BTCDecoded/blvm-node/commit/c8254634f7ecaee382179c695147aeb93176119e))
- blvm-node: perf(ibd): isolate data.mdb madvise from mmap segments, warm hot segments, add store-ahead feeder ([ea0358b8edaa](https://github.com/BTCDecoded/blvm-node/commit/ea0358b8edaa393b9c16d5ea7b44e33e1012d1fb))
- blvm-node: perf(ibd): default HotBody::Heap, cross-segment io_uring batch, adaptive tip-hole rescue ([e880b0f62700](https://github.com/BTCDecoded/blvm-node/commit/e880b0f6270097d358f158e2e2f08e6ee3d97daa))
- blvm-node: ci: stop stripping spaces the release script already lost ([8bac30d68ff9](https://github.com/BTCDecoded/blvm-node/commit/8bac30d68ff9481a2b0b8e3a88aeac69f2d50e9b))
- blvm-node: perf(ibd): fix os_reserve cap, default pipeline_depth, skip redundant engine MuHash, quiet hot logs, fast at-cap tip rescue ([b7381d5990c3](https://github.com/BTCDecoded/blvm-node/commit/b7381d5990c3bda5e1b81d8d80d3a4e6b3a24096))
- blvm-node: perf(ibd): wave 8 proven-hole hedging, parallel MemoryAge[0] accel, zero-copy spend lookup ([00c2174789bb](https://github.com/BTCDecoded/blvm-node/commit/00c2174789bb45311768f5b1fccfa4afa9ae5553))
- blvm-node: perf(ibd): wave 9 roster-median slow/stall calibration and 25% bench cap ([3254d015c19c](https://github.com/BTCDecoded/blvm-node/commit/3254d015c19c9186f4d56f5eeb7fa0096f51724c))
- blvm-node: perf(ibd): wave 10 bound stall/dup caps, pause deep_ahead on tip hole, evict far-ahead reorder on local gap ([54237896b138](https://github.com/BTCDecoded/blvm-node/commit/54237896b1389be2fb24985976a8bf4f1c9eb015))
- blvm-node: perf(ibd): parallel pread in heed3 copy_key_range and eliminate coordinator/store-ahead race ([ffa23889d155](https://github.com/BTCDecoded/blvm-node/commit/ffa23889d155f6b93003657aeae2a6efedb83037))
- blvm-node: perf(ibd): decouple deep-stage disk staging from max_ahead cliff and rate-limit Elevated step-downs ([168d6cfc60da](https://github.com/BTCDecoded/blvm-node/commit/168d6cfc60da7339bdab90da12c2e8bfe4ad3d68))
- blvm-node: style(node): format the UTXO snapshot serving changes ([05bb3761551f](https://github.com/BTCDecoded/blvm-node/commit/05bb3761551f1e769961c5745cf34d5a7e0bbc56))
- blvm-node: perf(ibd): evict consumed overflow block pages via POSIX_FADV_DONTNEED after copy_key_range pread ([c99eb06588c3](https://github.com/BTCDecoded/blvm-node/commit/c99eb06588c32938ec163c818d77391f3c856806))
- blvm-node: perf(ibd): bar chronic-failure peers from tip rescues and stop fresh-done STALL_DUP spin-loop ([394cb486e28f](https://github.com/BTCDecoded/blvm-node/commit/394cb486e28f041d22737dbe0743569096a8ce91))
- blvm-node: test(node): derive min_node_version fixture from crate version ([0169257749e1](https://github.com/BTCDecoded/blvm-node/commit/0169257749e12d6e34211c07a83eec9f95c88981))
- blvm-node: build: keep sibling crates on the 0.1 line ([e2cd63dd8bb3](https://github.com/BTCDecoded/blvm-node/commit/e2cd63dd8bb32c98ce2146086dfb4e92a44819b1))
- blvm-node: perf(ibd): incremental Critical hot-pin trim + live meminfo OOM guard (Wave 16) ([4d921babfb0f](https://github.com/BTCDecoded/blvm-node/commit/4d921babfb0fdd6995e04726ac7de517ba89f7e4))
- blvm-node: test(node): refuse a UTXO set when storage has no chain ([a627492da91b](https://github.com/BTCDecoded/blvm-node/commit/a627492da91bf59d84f4207e1cbc58d23c72695a))
- blvm-node: perf(ibd): FIFO hot-pin rotation at anon headroom + fix compaction double-count (Wave 17) ([38aeb59fb548](https://github.com/BTCDecoded/blvm-node/commit/38aeb59fb548fc0567025f712ac7ff65fbe60f17))
- blvm-node: Compile the memory snapshot on Windows (#130) ([fa1e644ed1e4](https://github.com/BTCDecoded/blvm-node/commit/fa1e644ed1e4735121a9521b18107a3ea7981393))
- blvm-node: perf(ibd): bound block-pipeline RAM across persist_lane, reorder, late_body, and weak-RAM queues (Wave 18) ([31ac8b199e60](https://github.com/BTCDecoded/blvm-node/commit/31ac8b199e6071ffc7b30a11e77e3b3a35b61054))
- blvm-node: perf(ibd): eliminate 112 KiB merkle-root heap spike and fix jemalloc decay ctl ([3a2e665e747e](https://github.com/BTCDecoded/blvm-node/commit/3a2e665e747ee5483ea1f4164d79509ae4eeb441))
- blvm-node: perf(ibd): yield disk compaction and use read-only TeeScan on shutdown export ([5d38d10c72d6](https://github.com/BTCDecoded/blvm-node/commit/5d38d10c72d6fdc02ff1d89b32788b3591757fe5))
- blvm-node: style(ibd): rustfmt IBD performance and memory changes ([2980061995fa](https://github.com/BTCDecoded/blvm-node/commit/2980061995faebac5bdc37eac6ab462bad226967))
- blvm-node: chore(ibd): satisfy clippy clamp and boolean simplification lints ([49adc99cf320](https://github.com/BTCDecoded/blvm-node/commit/49adc99cf3205e528428b61b77c76ea7c2745f34))
- blvm-node: test(ibd): serialize Wave 21 DiskIndex tests under ibd lock ([753c423bfb20](https://github.com/BTCDecoded/blvm-node/commit/753c423bfb20ef5bbaeb8633bd8f833e1c9bdd61))
- blvm-node: test(node): shrink the default CI suite ([c8295da59d9f](https://github.com/BTCDecoded/blvm-node/commit/c8295da59d9f30eb9d0c3611e5b750753500970d))
- blvm-node: ci: stop the runner from SIGKILLing parallel compiles ([928e8163e25b](https://github.com/BTCDecoded/blvm-node/commit/928e8163e25bb95d6d3c34f8ba897985084335c4))
- blvm-node: ci: cap the release build at two cargo jobs ([11dc8a8a9cc1](https://github.com/BTCDecoded/blvm-node/commit/11dc8a8a9cc1c58aa77756c3c11b524295d97542))
- blvm-node: Bump version to 0.3.1 for release [skip ci] ([107c1c7c877a](https://github.com/BTCDecoded/blvm-node/commit/107c1c7c877a129b75be30a0730d69d7cac08554))
- blvm-node: ci: keep the Test and Fuzz cargo caches off tmpfs ([ec0623f2bffd](https://github.com/BTCDecoded/blvm-node/commit/ec0623f2bffdd8edaf68534a94bfc12fbc3888ae))
- blvm-node: Bump version to 0.3.2 for release [skip ci] ([f098d95d7b6a](https://github.com/BTCDecoded/blvm-node/commit/f098d95d7b6a2f554922ea833f090b02dcb29b24))
- blvm-node: perf(ibd): bound IBD memory footprint for 4-8 GiB weak hardware ([05439fff7b02](https://github.com/BTCDecoded/blvm-node/commit/05439fff7b02acfc05a25e78ba2d7e3515bb2897))
- blvm-node: Bump version to 0.3.3 for release [skip ci] ([d3f22f539bea](https://github.com/BTCDecoded/blvm-node/commit/d3f22f539beae0d441c39be0ff4c27821fdde1de))
- blvm-node: perf(ibd): replace static weak-hardware clamps with dynamic controls ([601f5fd771fe](https://github.com/BTCDecoded/blvm-node/commit/601f5fd771feb575cabbb34ab4c1ade37632882f))
- blvm-node: Bump version to 0.3.4 for release [skip ci] ([bccbb66a8bd4](https://github.com/BTCDecoded/blvm-node/commit/bccbb66a8bd431f86d5c9d846c94d648e0802fb5))
- blvm-node: Bump version to 0.3.5 for release [skip ci] ([5bccb16beded](https://github.com/BTCDecoded/blvm-node/commit/5bccb16bededd27d6d612bb360a403b76d0c9195))
- blvm-node: Bump version to 0.3.6 for release [skip ci] ([1b7052457ff0](https://github.com/BTCDecoded/blvm-node/commit/1b7052457ff05c51fe49cf2fed387028fc140d5d))
- blvm-node: Bump version to 0.3.8 for release [skip ci] ([91045b45e516](https://github.com/BTCDecoded/blvm-node/commit/91045b45e516939e1f541e8a58589e81072cf8cc))
- blvm-node: build: lock blvm-consensus to published 0.1.93 ([b36b707488fa](https://github.com/BTCDecoded/blvm-node/commit/b36b707488fa9d636251f74ce0b43d11dfcb1495))
- blvm-node: Bump version to 0.3.9 for release [skip ci] ([b27fbfffd3be](https://github.com/BTCDecoded/blvm-node/commit/b27fbfffd3beff2f94a1d11f4419e64f73331a0e))
- blvm-node: Bump version to 0.3.10 for release [skip ci] ([5f9f0a72ae10](https://github.com/BTCDecoded/blvm-node/commit/5f9f0a72ae1013d4857989df4b7248ed33f2d5ac))
- blvm-node: Bump version to 0.3.11 for release [skip ci] ([5c200f137ce7](https://github.com/BTCDecoded/blvm-node/commit/5c200f137ce738e81db77bb593adba258860a502))
- blvm-node: Bump version to 0.3.12 for release [skip ci] ([8cf7f7dbdfbe](https://github.com/BTCDecoded/blvm-node/commit/8cf7f7dbdfbeb2b6f4e636606a81708f5512ff81))
- blvm-node: Bump version to 0.3.13 for release [skip ci] ([fb7d9fa370da](https://github.com/BTCDecoded/blvm-node/commit/fb7d9fa370da477469065902dc250550e3e00581))
- blvm-node: test(rpc): match all-features coverage fixtures to current node behavior ([6dee04c7a518](https://github.com/BTCDecoded/blvm-node/commit/6dee04c7a518899323f4d84bdbef6a33ff69fdc5))
- blvm-node: Bump version to 0.3.14 for release [skip ci] ([e84b2fde09f3](https://github.com/BTCDecoded/blvm-node/commit/e84b2fde09f3c38492b82a46d4752b0853f9b139))
- blvm-node: perf(ibd): pass unresolved indices through disk lookup loop ([daf2da2082db](https://github.com/BTCDecoded/blvm-node/commit/daf2da2082dbc99d5ca2bc7adbce53d481d00037))
- blvm-node: perf(ibd): zero-copy wire txid hashing, prep handoff, and stale comment cleanup (P6/H2) ([6993a26f9e29](https://github.com/BTCDecoded/blvm-node/commit/6993a26f9e2959211a819c442030160a275baaa0))
- blvm-node: perf(ibd): inline UTXO in OutputDetail and feature-gate allocation counters ([f2594360603b](https://github.com/BTCDecoded/blvm-node/commit/f2594360603bd1d6282056782576a581d123ed66))
- blvm-node: Bump version to 0.3.15 for release [skip ci] ([ae0b241799d6](https://github.com/BTCDecoded/blvm-node/commit/ae0b241799d6d4541a362aa91af3b81017c3f210))
- blvm-node: perf(ibd): map-free sorted spend lookup, OnceLock env cache, and hoisted BIP30 setup (P5/H1/Row 9) ([ca6eddb1ca41](https://github.com/BTCDecoded/blvm-node/commit/ca6eddb1ca41beefed8cdd67e62d405863f2610e))
- blvm-node: perf(ibd): wire P7 Phase A FlatBlock into IBD prep and MuHash ([0ad40f957972](https://github.com/BTCDecoded/blvm-node/commit/0ad40f957972ee6342e292ae2ff3b7935f4ba1a0))
- blvm-node: Bump version to 0.3.17 for release [skip ci] ([525be775635a](https://github.com/BTCDecoded/blvm-node/commit/525be775635a192b355f0144a636d2938f2655ce))
- blvm-node: Bump version to 0.3.20 for release [skip ci] ([bc0c99779657](https://github.com/BTCDecoded/blvm-node/commit/bc0c99779657bd8b65fce8481e7bc50831764f48))
- blvm-node: Bump version to 0.3.21 for release [skip ci] ([4659d4213ca7](https://github.com/BTCDecoded/blvm-node/commit/4659d4213ca7b55257265f487ee88d1932489fb6))
- blvm-node: Bump version to 0.3.22 for release [skip ci] ([657bf8f2877e](https://github.com/BTCDecoded/blvm-node/commit/657bf8f2877e9942e4a5e8df95b837853687dc68))
- blvm-node: Bump version to 0.3.23 for release [skip ci] ([c8787481aa58](https://github.com/BTCDecoded/blvm-node/commit/c8787481aa5869c0198d2c29bd4805d9b6e6e91c))
- blvm-node: refactor(ibd): migrate legacy export seeds into commit mode and drop periodic export thread ([24577ce92ccb](https://github.com/BTCDecoded/blvm-node/commit/24577ce92ccba4d77b5a0de328e2195f5ec36c6c))
- blvm-node: test(ibd): update reliability invariant for commit-mode seed migration ([00e9dcd04ccb](https://github.com/BTCDecoded/blvm-node/commit/00e9dcd04ccb809bb252ee157d838d744fb66e3b))
- blvm-node: Bump version to 0.3.25 for release [skip ci] ([68d7e6b1b37f](https://github.com/BTCDecoded/blvm-node/commit/68d7e6b1b37f30380890356499abcef9d4b996f8))
- blvm-node: Bump version to 0.3.28 for release [skip ci] ([9a42aacb56f1](https://github.com/BTCDecoded/blvm-node/commit/9a42aacb56f1013e78779d1f42d9f13f73f52931))
- blvm-node: chore(ibd): lock blvm-primitives 0.1.46 and drop 0.1.45 txid fallback (#193) ([584c24cb65c0](https://github.com/BTCDecoded/blvm-node/commit/584c24cb65c0b631a9e69e089cb2d0eb27f9e62e))
- blvm-node: Bump version to 0.3.29 for release [skip ci] ([ea9115c34a90](https://github.com/BTCDecoded/blvm-node/commit/ea9115c34a9066ada8bd574decc3a6ef3c7a90bc))
- blvm-node: test(ci): serialize concurrent Landlock FD and IBD-session tests (#195) ([f082a61bb718](https://github.com/BTCDecoded/blvm-node/commit/f082a61bb7182d4222eca8445fb227249970ef72))
- blvm-node: Bump version to 0.3.30 for release [skip ci] ([64c875618366](https://github.com/BTCDecoded/blvm-node/commit/64c875618366bb4db927689568908ae31dd1c532))
- blvm-node: docs(ibd): add P7 Phase B zero-copy block validation design note (#199) ([1a53ff41b64b](https://github.com/BTCDecoded/blvm-node/commit/1a53ff41b64b5bb77fb2bd67b49f5201c35f6536))
- blvm-node: docs(ibd): add formal models and exhaustive checker for commit-slot and frontier protocols (#200) ([96dedb54931b](https://github.com/BTCDecoded/blvm-node/commit/96dedb54931b20d43010d30cbe64759ef571b58b))
- blvm-node: Bump version to 0.3.31 for release [skip ci] ([67c81d62742b](https://github.com/BTCDecoded/blvm-node/commit/67c81d62742b2172552c3934decfe5d84607e6a5))
- blvm-node: test(ibd-engine): add differential reference model, fuzz target, and fix commit-WAL rollback on erase_since ([e5ce601119da](https://github.com/BTCDecoded/blvm-node/commit/e5ce601119da1a169844cf46af20beaaf94277ef))
- blvm-node: refactor(ibd): delete legacy validation/fill paths and cut 202 BLVM_* knobs (Item 12) (#202) ([dfe6f05ac595](https://github.com/BTCDecoded/blvm-node/commit/dfe6f05ac59532fc26b48409d3fa1d707740774b))
- blvm-node: refactor(ibd): split run_validation_loop into named stage modules ([6ccf7b39d554](https://github.com/BTCDecoded/blvm-node/commit/6ccf7b39d554cd6975d4c670e68f4856586a13b3))
- blvm-node: test(ibd-engine): add 220-cycle power-loss commit harness and fix segment fsync + pre-seal recovery ([5f9893ebfc72](https://github.com/BTCDecoded/blvm-node/commit/5f9893ebfc72ee2eec59ab3f7a3232ece5efd28c))
- blvm-node: test(ibd): point shutdown flush check at validation_loop_parts/shutdown.rs ([c1bf82edaae6](https://github.com/BTCDecoded/blvm-node/commit/c1bf82edaae675ab074387d830600222b396848c))
- blvm-node: Bump version to 0.3.33 for release [skip ci] ([b42cc189fd58](https://github.com/BTCDecoded/blvm-node/commit/b42cc189fd58f51a2720b6452494aa7b25e3a84e))
- blvm-node: Bump version to 0.3.35 for release [skip ci] ([d905e3af5b01](https://github.com/BTCDecoded/blvm-node/commit/d905e3af5b01c8cb6a6af0ee5ac2b62e65978875))
- blvm-node: test(ibd): serialize tip-gap atomic tests and index mainnet rev files ([f512b8ea324f](https://github.com/BTCDecoded/blvm-node/commit/f512b8ea324f2507a6836b167091d29bb3f0bdc8))
- blvm-node: Bump version to 0.3.37 for release [skip ci] ([7f1a4e82c6de](https://github.com/BTCDecoded/blvm-node/commit/7f1a4e82c6ded15892b5ec04001a3314081ada96))
- blvm-node: Bump version to 0.3.38 for release [skip ci] ([a0684d48b08d](https://github.com/BTCDecoded/blvm-node/commit/a0684d48b08dfdfcee50ac7733b0a6a5541ac2ce))
- blvm-node: Bump version to 0.3.39 for release [skip ci] ([a215bc5b652b](https://github.com/BTCDecoded/blvm-node/commit/a215bc5b652b24afdc18c6d4aa0a745ca78ca766))
- blvm-node: perf(ibd): accelerate flat-file CRC32 with SIMD and remove O(N^2) address table scans (#216) ([df5e95c3b312](https://github.com/BTCDecoded/blvm-node/commit/df5e95c3b312cc9594d4eaa10fe1d8e0cc84edbf))
- blvm-node: docs(ibd): add IBD architecture design record and clean stale comments (#217) ([7a662175308c](https://github.com/BTCDecoded/blvm-node/commit/7a662175308c40f0ce1301c733281b05e39da606))
- blvm-node: Bump version to 0.3.40 for release [skip ci] ([bcf3d85d1c3e](https://github.com/BTCDecoded/blvm-node/commit/bcf3d85d1c3e080557fabc08f20da05cf2404910))
- blvm-node: perf(ibd): offload P9 ram_index retirement off serial validation orchestrator (#220) ([6936fd2a1614](https://github.com/BTCDecoded/blvm-node/commit/6936fd2a16143fe9e7553594b5305c0334a499ed))
- blvm-node: Bump version to 0.3.41 for release [skip ci] ([ad3f84fc4b68](https://github.com/BTCDecoded/blvm-node/commit/ad3f84fc4b6827054bcc69cb716e47cfe0bd323e))
- blvm-node: perf(ibd): skip undo/delta allocations below undo horizon and bump secp256k1/consensus locks (#221) ([ab2e6fbdfea4](https://github.com/BTCDecoded/blvm-node/commit/ab2e6fbdfea4f93f61a46a2ef2ed6bd8c86029df))
- blvm-node: Bump version to 0.3.42 for release [skip ci] ([7a3e28888f72](https://github.com/BTCDecoded/blvm-node/commit/7a3e28888f721ad5165867272b19b617a77663fe))
- blvm-node: Bump version to 0.3.43 for release [skip ci] ([28cea66a008a](https://github.com/BTCDecoded/blvm-node/commit/28cea66a008a104dff95058c5a110dce23146162))
- blvm-node: docs: drop sled as a live storage backend ([2a644a12c2f2](https://github.com/BTCDecoded/blvm-node/commit/2a644a12c2f21968d7131d9d0b70f22b894b130a))
- blvm-node: Bump version to 0.3.44 for release [skip ci] ([d4240ca0924a](https://github.com/BTCDecoded/blvm-node/commit/d4240ca0924ac4edfa38e87face8f7bb025998f4))
- blvm-node: style(modules): satisfy rustfmt and clippy on the load fixes ([861ad5cafe87](https://github.com/BTCDecoded/blvm-node/commit/861ad5cafe87e92ec2fca91a6b39138c7d7d2db6))
- blvm-node: Bump version to 0.3.45 for release [skip ci] ([15bbed01cf7e](https://github.com/BTCDecoded/blvm-node/commit/15bbed01cf7e7949b35683d4ed6b30c3d020ffbb))
- blvm-node: chore(deps): lock consensus 0.1.102 and current crates.io crates ([6bd476a89ce3](https://github.com/BTCDecoded/blvm-node/commit/6bd476a89ce3cee7b3f55251c3ead99e941227f9))
- blvm-node: Bump version to 0.3.46 for release [skip ci] ([2dc81c4a64f7](https://github.com/BTCDecoded/blvm-node/commit/2dc81c4a64f7a44bee1a1c5996b9a4dd0e40af0f))
- blvm-node: chore(deps): lock consensus 0.1.103 and secp521r1 0.1.2 ([4325848a6e05](https://github.com/BTCDecoded/blvm-node/commit/4325848a6e057b6a8c4f38b2553d00a7d5ba5886))
- blvm-node: Bump version to 0.3.49 for release [skip ci] ([d10ac30a22ad](https://github.com/BTCDecoded/blvm-node/commit/d10ac30a22ad4eaba6073979e4fd5b09cf746a77))
- blvm-node: Bump version to 0.3.50 for release [skip ci] ([d749c4370243](https://github.com/BTCDecoded/blvm-node/commit/d749c43702437a31ef93c1143d086084a21e6cd0))
- blvm-node: Bump version to 0.3.51 for release [skip ci] ([57c18bae7429](https://github.com/BTCDecoded/blvm-node/commit/57c18bae7429db59bc7308de13f282838591cda4))
- blvm-node: test(rpc): disconnect a real peer in the addnode smoke test ([884adc85d853](https://github.com/BTCDecoded/blvm-node/commit/884adc85d853d38e3282292b649083bb2973a99b))
- blvm-node: Bump version to 0.3.53 for release [skip ci] ([4181eb1db769](https://github.com/BTCDecoded/blvm-node/commit/4181eb1db769dd7f350fba2c3b0d6654eb693ea8))
- blvm-node: Bump version to 0.3.54 for release [skip ci] ([612df1b63ea7](https://github.com/BTCDecoded/blvm-node/commit/612df1b63ea78d8efba6a7e357de9dfbeb8cedb6))
- blvm-node: Bump version to 0.3.55 for release [skip ci] ([d1c6cf837a18](https://github.com/BTCDecoded/blvm-node/commit/d1c6cf837a1852476caac2b314fe262b6c47682e))
- blvm-node: Bump version to 0.3.56 for release [skip ci] ([e67130a3cdaf](https://github.com/BTCDecoded/blvm-node/commit/e67130a3cdafd8c24c06f74c25220a91cc9e4313))
- blvm-node: Bump version to 0.3.57 for release [skip ci] ([f1080edc84ba](https://github.com/BTCDecoded/blvm-node/commit/f1080edc84ba4a878cfb87eb83cd47240dbd69b9))
- blvm-node: Bump version to 0.3.58 for release [skip ci] ([31226e572153](https://github.com/BTCDecoded/blvm-node/commit/31226e572153aacde3b0c3c22ba363b4eb7dcec3))
- blvm-node: chore(deps): lock protocol 0.1.68 and consensus 0.1.108 (#257) ([662f66d17ab7](https://github.com/BTCDecoded/blvm-node/commit/662f66d17ab7ac0d2ba14773bd8278d60f971bf5))
- blvm-node: Bump version to 0.3.60 for release [skip ci] ([77aea828ea3b](https://github.com/BTCDecoded/blvm-node/commit/77aea828ea3b86d011472b9421583b3adee2a313))
- blvm-node: Bump version to 0.3.61 for release [skip ci] ([1a15f2617481](https://github.com/BTCDecoded/blvm-node/commit/1a15f2617481d2e39a88dc006236986837bf4e90))
- blvm-consensus: style(script): rustfmt tapscript-c2 changes ([e0aad49258cc](https://github.com/BTCDecoded/blvm-consensus/commit/e0aad49258cce3fef342be3753cd509c975ffa10))
- blvm-protocol: Bump version to 0.1.63 for release [skip ci] ([3dbe22f2cc16](https://github.com/BTCDecoded/blvm-protocol/commit/3dbe22f2cc164050d648eebf63db7fa6bafbefd1))
- blvm-protocol: Bump version to 0.1.64 for release [skip ci] ([8e6884c7851a](https://github.com/BTCDecoded/blvm-protocol/commit/8e6884c7851aaf03c50878549f751400c2abe665))
- blvm-protocol: Bump version to 0.1.65 for release [skip ci] ([8066b45e6319](https://github.com/BTCDecoded/blvm-protocol/commit/8066b45e6319d53075cb0dc1b9272441ac69a21c))
- blvm-protocol: Bump version to 0.1.66 for release [skip ci] ([0d3ad5bb61e1](https://github.com/BTCDecoded/blvm-protocol/commit/0d3ad5bb61e10cef444a64a819e140de06d10400))
- blvm-protocol: Bump version to 0.1.67 for release [skip ci] ([3182fc89a14d](https://github.com/BTCDecoded/blvm-protocol/commit/3182fc89a14d9e5492e847ba64752ac0c89d8908))
- blvm-protocol: Bump version to 0.1.68 for release [skip ci] ([e2d9c631daaa](https://github.com/BTCDecoded/blvm-protocol/commit/e2d9c631daaa35c7cc12b35526a4cf258b097932))

## [0.3.0-rc.13] - 2026-12-24

Previous tag: v0.3.0-rc.12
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

- fix(cli): keep config set replacements at mode 0600 ([f3cfab7b7d63](https://github.com/BTCDecoded/blvm/commit/f3cfab7b7d63738e5e33e3e144f03bc20e66b518))

### Internal

- None in this range.

## [0.3.0-rc.12] - 2026-12-23

Previous tag: v0.3.0-rc.11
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

- fix(cli): create config temp files with mode 0600 ([1586ec8882d0](https://github.com/BTCDecoded/blvm/commit/1586ec8882d0b75c72e9ce8ef64091887a1a8cc9))

### Internal

- None in this range.

## [0.3.0-rc.11] - 2026-12-23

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

- docs(release): accumulate the v0.3.0-rc.10 notes section ([88e6a7886d64](https://github.com/BTCDecoded/blvm/commit/88e6a7886d64ac7b12d6d866ba9fc2e9598b8826))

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
