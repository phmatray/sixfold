# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/). Entries from 0.1.0 on are written by
release-please from Conventional Commits.

## [1.17.1](https://github.com/phmatray/sixfold/compare/v1.17.0...v1.17.1) (2026-12-30)


### Fixed

* **cards:** rename nine French card and attack names chosen by the owner ([#654](https://github.com/phmatray/sixfold/issues/654)) ([3ed2c23](https://github.com/phmatray/sixfold/commit/3ed2c2304aa3d0ce726d43145718687ff5dba782))
* **web:** clear the clipped and broken text the read-through found ([#655](https://github.com/phmatray/sixfold/issues/655)) ([aa721b3](https://github.com/phmatray/sixfold/commit/aa721b3b6a4016185d6c0425fdbb63db2b0c2e65))
* **world:** settle the world wording left by the read-through ([#656](https://github.com/phmatray/sixfold/issues/656)) ([e901288](https://github.com/phmatray/sixfold/commit/e9012885ed62d979cf206f423d76277e029043ba))

## [1.17.0](https://github.com/phmatray/sixfold/compare/v1.16.0...v1.17.0) (2026-12-29)


### Added

* **world:** the first Gauntlet's lists carry Crossroads cards ([#642](https://github.com/phmatray/sixfold/issues/642)) ([33eb221](https://github.com/phmatray/sixfold/commit/33eb2218cdc5d6f75329efba8e758ca994113176))


### Fixed

* **cards:** settle the card wording left by the read-through ([#649](https://github.com/phmatray/sixfold/issues/649)) ([eabd435](https://github.com/phmatray/sixfold/commit/eabd435d42fc8af4061af7080767f83455ac3901))
* **meta:** the last objective line holds for either Gauntlet ([#652](https://github.com/phmatray/sixfold/issues/652)) ([1a8d301](https://github.com/phmatray/sixfold/commit/1a8d301d7c1119fefc0d0a532af88c618e476e55))
* **web:** the 2.0 design audit of every screen and the world ([#646](https://github.com/phmatray/sixfold/issues/646)) ([accefd9](https://github.com/phmatray/sixfold/commit/accefd9c8e173f6599df77e54c1af011fbaeaf76))
* **web:** the Gauntlet lines name the ladder concerned ([#650](https://github.com/phmatray/sixfold/issues/650)) ([f9127ca](https://github.com/phmatray/sixfold/commit/f9127caa584482e4c0191ee58ce34c0409ee036a))
* **web:** the result screen names Gauntlet II when it is the ladder cleared ([#643](https://github.com/phmatray/sixfold/issues/643)) ([64a0fa2](https://github.com/phmatray/sixfold/commit/64a0fa2ac912eacc6181b09af570b20b67c853d2))


### Documentation

* **balance:** the Deep Seals sweeps, and a seal stone offers the Sleeper duel ([#641](https://github.com/phmatray/sixfold/issues/641)) ([5590995](https://github.com/phmatray/sixfold/commit/5590995352f0750d2af377ed873a29dcae5a28c2)), refs [#313](https://github.com/phmatray/sixfold/issues/313)

## [1.16.0](https://github.com/phmatray/sixfold/compare/v1.15.0...v1.16.0) (2026-12-29)


### Added

* **e2e:** the full run from a new game to the post-game, on every platform and offline ([#626](https://github.com/phmatray/sixfold/issues/626)) ([e3564e1](https://github.com/phmatray/sixfold/commit/e3564e120d92e933951a28458467ae0bfe0c0ab5))
* **web:** the Sleepers get portraits and a loss line that points to their seal stone ([#625](https://github.com/phmatray/sixfold/issues/625)) ([19e0ffa](https://github.com/phmatray/sixfold/commit/19e0ffa652d402f458b0af9fd5b978601ecd79ef))
* **world:** Crossroads balance sweeps for the Open campaign ([#577](https://github.com/phmatray/sixfold/issues/577)) ([b662f77](https://github.com/phmatray/sixfold/commit/b662f77f12c38bc9f20360aae37b0210febfb71a))
* **world:** seal-shard finds, rematch lists and Gauntlet II ([#624](https://github.com/phmatray/sixfold/issues/624)) ([2125ebe](https://github.com/phmatray/sixfold/commit/2125ebed35fe89335440ec6b0c75179602031e8f))


### Fixed

* **e2e:** the charted-map spec enters from the title reliably on WebKit ([#617](https://github.com/phmatray/sixfold/issues/617)) ([fe698ea](https://github.com/phmatray/sixfold/commit/fe698eaf8d4879aae4cfae00799bc0c8e97a1daf)), refs [#620](https://github.com/phmatray/sixfold/issues/620)
* **e2e:** three world specs pass without a retry ([#632](https://github.com/phmatray/sixfold/issues/632)) ([621cf00](https://github.com/phmatray/sixfold/commit/621cf00ce1ca5c3050402d8d503561bfbde9a63f))
* **web:** the 2.0 English and French read-through ([#634](https://github.com/phmatray/sixfold/issues/634)) ([ede0228](https://github.com/phmatray/sixfold/commit/ede02283750535d370f7a48404b80a9c04bed545))
* **world:** pin N8AO's transparencyAware so contact shading no longer depends on load order ([#635](https://github.com/phmatray/sixfold/issues/635)) ([33b3e2d](https://github.com/phmatray/sixfold/commit/33b3e2df7635e5a13c3473c692177f5bc3a0b546))


### Changed

* clear the shellcheck findings in ci.yml ([#614](https://github.com/phmatray/sixfold/issues/614)) ([c238363](https://github.com/phmatray/sixfold/commit/c238363962390417426b85c5e06682016c8d42ef))
* drop a useless echo in desktop.yml ([#618](https://github.com/phmatray/sixfold/issues/618)) ([bc7b544](https://github.com/phmatray/sixfold/commit/bc7b544d48e3dab1b714e299377492967502c3a9))
* **gates:** make three more gates fail closed ([#623](https://github.com/phmatray/sixfold/issues/623)) ([4f4dcb3](https://github.com/phmatray/sixfold/commit/4f4dcb3cc18a971be6df03e52f942fdf0bac4bfe))
* make the grep and notice gates fail closed ([#619](https://github.com/phmatray/sixfold/issues/619)) ([af5a71b](https://github.com/phmatray/sixfold/commit/af5a71b529a41a93b206cc5b116ce1d9b0461aed))


### Documentation

* ENGINE_API.md names the Holo Rare's real rule ([#613](https://github.com/phmatray/sixfold/issues/613)) ([4dc6d7a](https://github.com/phmatray/sixfold/commit/4dc6d7a869caa22b3aa02d4b73da2bb1e7d3ba7c))
* **press:** a press kit with original screenshots and EN/FR descriptions ([#631](https://github.com/phmatray/sixfold/issues/631)) ([1423e81](https://github.com/phmatray/sixfold/commit/1423e811b6f4351c47d40182613f95d4495332f9))

## [1.15.0](https://github.com/phmatray/sixfold/compare/v1.14.0...v1.15.0) (2026-12-29)


### Added

* **cards:** art, bestiary sheets and the look-ahead sheet ([#553](https://github.com/phmatray/sixfold/issues/553)) ([8bf610b](https://github.com/phmatray/sixfold/commit/8bf610bbb64510fb421cc52cb98df9274f0f1c08))
* **cards:** Crossroads' bestiary and illustrations ([#562](https://github.com/phmatray/sixfold/issues/562)) ([b342f33](https://github.com/phmatray/sixfold/commit/b342f33fca180f48d6cd220965ff18777b0c4370))
* **cards:** Crossroads' coloured Hexons, Wayfarers and continuations ([#555](https://github.com/phmatray/sixfold/issues/555)) ([84a1187](https://github.com/phmatray/sixfold/commit/84a118762992ad3ea874d6506886c94059cbdb52))
* **cards:** Crossroads' Neutral Hexons and the set breakdown test ([#552](https://github.com/phmatray/sixfold/issues/552)) ([7f32a1a](https://github.com/phmatray/sixfold/commit/7f32a1a107f2314cee71095c2d99bccd436cc8e6))
* **cards:** Crossroads' trainers and special energies ([#557](https://github.com/phmatray/sixfold/issues/557)) ([58f101a](https://github.com/phmatray/sixfold/commit/58f101adb9da439f1d1c89c641f8ab1ae4b0671e))
* **cards:** Deep Seals' bestiary and illustrations ([#568](https://github.com/phmatray/sixfold/issues/568)) ([4035824](https://github.com/phmatray/sixfold/commit/4035824b298dec3af8c44bb1623bb2e565384abb))
* **cards:** Deep Seals' Hexons, trainers and energies ([#565](https://github.com/phmatray/sixfold/issues/565)) ([e21330f](https://github.com/phmatray/sixfold/commit/e21330f46b9a6ec65f100e13031493b37ab0428b))
* **cards:** eight new cards for the base set, with booster odds and balance ([#545](https://github.com/phmatray/sixfold/issues/545)) ([7681794](https://github.com/phmatray/sixfold/commit/76817949098b91c70898bb8bd0626c9c8910c05e))
* **cards:** seal shards, the ancient lines and the Deep Seals breakdown test ([#561](https://github.com/phmatray/sixfold/issues/561)) ([3faa813](https://github.com/phmatray/sixfold/commit/3faa81397c6682f353b9156f9099357e19c97614))
* **cards:** the six Sleepers ([#564](https://github.com/phmatray/sixfold/issues/564)) ([4324cdd](https://github.com/phmatray/sixfold/commit/4324cddd25dfb6aba5d167352edc6d6ad6aa5334))
* **cards:** two trainer effects, back to the Bench and look ahead ([#541](https://github.com/phmatray/sixfold/issues/541)) ([56961f1](https://github.com/phmatray/sixfold/commit/56961f18a8932d2c3058cd7c9795597a920c600e))
* **e2e:** a long-session check for memory growth and slowdown ([#549](https://github.com/phmatray/sixfold/issues/549)) ([485339d](https://github.com/phmatray/sixfold/commit/485339d63bfcbc52ac048ccc40238073956e2f18))
* **e2e:** a script that captures every screen and the world in English and French ([#542](https://github.com/phmatray/sixfold/issues/542)) ([942c0d3](https://github.com/phmatray/sixfold/commit/942c0d3bd75ae2b95db3959d1d72e69e9a4686a5))
* **e2e:** capture the trailer takes at native 4K ([#586](https://github.com/phmatray/sixfold/issues/586)) ([59a18ba](https://github.com/phmatray/sixfold/commit/59a18ba9ca0b871a43940e62a2137346a5082da1))
* **e2e:** the screens script shoots the Collection screen too ([#547](https://github.com/phmatray/sixfold/issues/547)) ([540bff5](https://github.com/phmatray/sixfold/commit/540bff501f3a1485497f0d5b4d05bea14e332f45))
* **engine:** damage and energy movers, hand reveal, power hush ([#524](https://github.com/phmatray/sixfold/issues/524)) ([dd8bd74](https://github.com/phmatray/sixfold/commit/dd8bd74fce1e5effd3edc78e7b2e8f1c32564332))
* **engine:** the AI plays around locks, walls and wards ([#533](https://github.com/phmatray/sixfold/issues/533)) ([7a39194](https://github.com/phmatray/sixfold/commit/7a39194635029e1156f0bd9875e200decb808c83))
* **engine:** three Deep Seals special energies ([#528](https://github.com/phmatray/sixfold/issues/528)) ([c73f958](https://github.com/phmatray/sixfold/commit/c73f9586072ccc91f28d6705fd906ff2f2d267be))
* **meta:** a franchise-name deny-list check and the 2.0 rights record ([#530](https://github.com/phmatray/sixfold/issues/530)) ([97ea0cb](https://github.com/phmatray/sixfold/commit/97ea0cb65f6d78ab2061a7d6b527e19ce4cf3bfc))
* **web:** revealed hand and move pickers in the duel ([#529](https://github.com/phmatray/sixfold/issues/529)) ([df53987](https://github.com/phmatray/sixfold/commit/df5398765710c00944741b2daa2361c4ca27d73c))
* **world:** Crossroads deck-builder lists and a set filter ([#575](https://github.com/phmatray/sixfold/issues/575)) ([f37f1a9](https://github.com/phmatray/sixfold/commit/f37f1a9e708e0d609258a3cf4de36e30e4064def))
* **world:** hints and a deeper log run for the field-puzzle prototype ([#526](https://github.com/phmatray/sixfold/issues/526)) ([f65b3f0](https://github.com/phmatray/sixfold/commit/f65b3f08db38c05024150eedf08f4216d53a35ca))
* **world:** introduce Crossroads through Rook, the shop and the books ([#588](https://github.com/phmatray/sixfold/issues/588)) ([4670683](https://github.com/phmatray/sixfold/commit/4670683511f412bb66387de785fd9be0ecad97dc))
* **world:** rival and Rook lists for the Open campaign ([#570](https://github.com/phmatray/sixfold/issues/570)) ([f3f99d4](https://github.com/phmatray/sixfold/commit/f3f99d41cd1a1f24776c2e2f487d323be25d0bf0))
* **world:** the Crossroads pack and regional singles ([#566](https://github.com/phmatray/sixfold/issues/566)) ([f3f8956](https://github.com/phmatray/sixfold/commit/f3f89566f99706a015682dc7b255b0976aa7f919))
* **world:** the Deep Seals pack ([#576](https://github.com/phmatray/sixfold/issues/576)) ([486eec6](https://github.com/phmatray/sixfold/commit/486eec6b24502b6ac90ca4d46e0429b9d2becd3f))
* **world:** the Sleepers quest ([#596](https://github.com/phmatray/sixfold/issues/596)) ([bcef1a6](https://github.com/phmatray/sixfold/commit/bcef1a6ee6cfc2d6844ecfbb635acd3187f46d7c))


### Fixed

* **ai:** halve defender-directed effects under coin-flip prevention ([#520](https://github.com/phmatray/sixfold/issues/520)) ([ea7ce4c](https://github.com/phmatray/sixfold/commit/ea7ce4c8eef38c05c11916fa58cd3a81e33aa58e))
* **ai:** halve queued-effect value under coin-flip prevention ([#508](https://github.com/phmatray/sixfold/issues/508)) ([84bb172](https://github.com/phmatray/sixfold/commit/84bb17227ed66a1dc784e88c9efd99caeb06c10e))
* **ai:** sum every AddPerHeads effect in the damage estimate ([#414](https://github.com/phmatray/sixfold/issues/414)) ([b6f54cf](https://github.com/phmatray/sixfold/commit/b6f54cf3de948d74d575cfb9d6ad6485ae720d46))
* **ai:** the AddPerHeads estimate no longer overflows ([#600](https://github.com/phmatray/sixfold/issues/600)) ([5f62faf](https://github.com/phmatray/sixfold/commit/5f62faf6a4c816c418a9c33046750b476f29a098))
* **ai:** value a road call by the Bench it fills ([#560](https://github.com/phmatray/sixfold/issues/560)) ([6595a79](https://github.com/phmatray/sixfold/commit/6595a799d9b86828b5ab811e2e227f103f9e9a63))
* **ai:** weigh every effect of a Gear before playing it ([#572](https://github.com/phmatray/sixfold/issues/572)) ([24e6179](https://github.com/phmatray/sixfold/commit/24e617971816f8f9db80019f12961f361723f52e))
* **ai:** weigh the Stone drawback before attaching a Stone-weak energy ([#539](https://github.com/phmatray/sixfold/issues/539)) ([a4f64f3](https://github.com/phmatray/sixfold/commit/a4f64f3fc66aeff121c05859832ed996998c2b04))
* **cards:** Padded Gloves keep their reduction, and the AI plays them when it matters ([#580](https://github.com/phmatray/sixfold/issues/580)) ([8d351ae](https://github.com/phmatray/sixfold/commit/8d351aec35902f490bc094ccc482b91b4ba22385))
* **cards:** the auto-builder and the AI start a line from a seal shard ([#574](https://github.com/phmatray/sixfold/issues/574)) ([cc41946](https://github.com/phmatray/sixfold/commit/cc41946bd1f465136a4271a70419fd2e5f5f147c))
* **cards:** the auto-builder follows only awakenings the deck can pay ([#558](https://github.com/phmatray/sixfold/issues/558)) ([5cd56b2](https://github.com/phmatray/sixfold/commit/5cd56b2efb13732c05b68ed146a1ca0febbf2531))
* **e2e:** a world shot waits for its spot and camera ([#584](https://github.com/phmatray/sixfold/issues/584)) ([f46f011](https://github.com/phmatray/sixfold/commit/f46f01183b1806b13eba17374009fb28adba2813))
* **e2e:** one screenshot script for every region, its output git-ignored ([#579](https://github.com/phmatray/sixfold/issues/579)) ([ff1b926](https://github.com/phmatray/sixfold/commit/ff1b926ac863352bb5e04633a40de9f872c3569a))
* **e2e:** the binder take records one backdrop ([#597](https://github.com/phmatray/sixfold/issues/597)) ([bf26456](https://github.com/phmatray/sixfold/commit/bf264561041aa795835ce2df2a430deba2fb41b1))
* **e2e:** the binder take scrolls its page ([#594](https://github.com/phmatray/sixfold/issues/594)) ([6bd0360](https://github.com/phmatray/sixfold/commit/6bd03601e9e2aa7920c5d46b2955d200d372443e))
* **e2e:** the boat clip and the trailer render work on macOS ([#540](https://github.com/phmatray/sixfold/issues/540)) ([7672b20](https://github.com/phmatray/sixfold/commit/7672b20ffb5375d2595fba6d522efa5cadccc5ba))
* **e2e:** the mashing-Enter test holds the clock between presses ([#609](https://github.com/phmatray/sixfold/issues/609)) ([f26b200](https://github.com/phmatray/sixfold/commit/f26b2007ac90bee4d0ce06168d717a44fc06b3e0))
* **e2e:** world-ld-pass honours its out-dir without --maps ([#496](https://github.com/phmatray/sixfold/issues/496)) ([#504](https://github.com/phmatray/sixfold/issues/504)) ([b1e56df](https://github.com/phmatray/sixfold/commit/b1e56dfd29478f8c3977f19a193b7274e4a054f6))
* **e2e:** world-ld-pass refuses a duplicate --maps and a second URL ([#522](https://github.com/phmatray/sixfold/issues/522)) ([7e7cb7c](https://github.com/phmatray/sixfold/commit/7e7cb7cf8b62891bc428480d807361c03dd6e455))
* **engine:** a shield Gear no longer switches off the holder's reduction Power ([#583](https://github.com/phmatray/sixfold/issues/583)) ([65c7abe](https://github.com/phmatray/sixfold/commit/65c7abe092908a31d68f269072e4bd0e01bf0722))
* **engine:** refuse a Trade with no possible swap ([#578](https://github.com/phmatray/sixfold/issues/578)) ([c797195](https://github.com/phmatray/sixfold/commit/c797195641692004de951fd5d44456c9adb389f2))
* **meta:** the deny-list covers all shipped web text, and the vendored licences are recorded ([#536](https://github.com/phmatray/sixfold/issues/536)) ([d24939d](https://github.com/phmatray/sixfold/commit/d24939d900b391f58f1b9bb23e4e83896795b45c))
* **meta:** the playtest field holds every rival list, and the bestiary names Rook's cards ([#573](https://github.com/phmatray/sixfold/issues/573)) ([6831d5c](https://github.com/phmatray/sixfold/commit/6831d5c321d3b5b5f5875d704f328af43b49c4a1))
* **web:** a long session no longer grows the JS heap ([#585](https://github.com/phmatray/sixfold/issues/585)) ([ba40b3b](https://github.com/phmatray/sixfold/commit/ba40b3becd2074425a289dc768032ee12868a06a))
* **web:** E closes a note, and a locked way is not always a door ([#503](https://github.com/phmatray/sixfold/issues/503)) ([c567d08](https://github.com/phmatray/sixfold/commit/c567d087d156bfca3929662c58973bd93329ce86)), refs [#465](https://github.com/phmatray/sixfold/issues/465)
* **web:** keep "Open it now" on the shop counter ([#598](https://github.com/phmatray/sixfold/issues/598)) ([57391d6](https://github.com/phmatray/sixfold/commit/57391d6599831c4b22c98f6549ac00b688716dff))
* **web:** make the shop's status line readable on parchment sheets ([#604](https://github.com/phmatray/sixfold/issues/604)) ([a29b34c](https://github.com/phmatray/sixfold/commit/a29b34cc8f35437254e73f9194bbf990ef6df486))
* **web:** show a Stone-weak energy's extra weakness on the board ([#534](https://github.com/phmatray/sixfold/issues/534)) ([9baffef](https://github.com/phmatray/sixfold/commit/9baffefefb9e3890d517aa0db8facb08abe799b1))
* **web:** the desktop world map's names keep apart ([#525](https://github.com/phmatray/sixfold/issues/525)) ([77ddbd0](https://github.com/phmatray/sixfold/commit/77ddbd0ee918ac295cdafb0e3f33fb4f971d27e6))
* **web:** the map cache keeps no left map's built scene ([#591](https://github.com/phmatray/sixfold/issues/591)) ([2b29b87](https://github.com/phmatray/sixfold/commit/2b29b87846e636e93708e30208d0f7acad25691b))
* **web:** the MIT notices of the Theatre.js core bundle ship with it ([#538](https://github.com/phmatray/sixfold/issues/538)) ([cd11f39](https://github.com/phmatray/sixfold/commit/cd11f392bdbe2a1f7883ff378ea4a06484eb5b5c))
* **web:** the phone Collection pager shows the whole page total ([#551](https://github.com/phmatray/sixfold/issues/551)) ([7d209d9](https://github.com/phmatray/sixfold/commit/7d209d98503c4d4e755676c9fe7a0d667ddd43b4))
* **web:** the world map's drop mark reads as a ledge and says where it leads ([#519](https://github.com/phmatray/sixfold/issues/519)) ([8cedfb1](https://github.com/phmatray/sixfold/commit/8cedfb10752c1555a4d265542eebe0fd0ca1659b))
* **web:** the world map's names and panning hold on macOS WebKit ([#593](https://github.com/phmatray/sixfold/issues/593)) ([6616d3c](https://github.com/phmatray/sixfold/commit/6616d3c70385c658206047c8e35437e875dedf52))
* **world:** a walk planned mid-step ends where asked ([#521](https://github.com/phmatray/sixfold/issues/521)) ([d25cbb6](https://github.com/phmatray/sixfold/commit/d25cbb663a3ee06fe6f242e8647bc2dfd721d217))
* **world:** a walk that arrives at a seat no longer sits the hero down ([#523](https://github.com/phmatray/sixfold/issues/523)) ([8220d4d](https://github.com/phmatray/sixfold/commit/8220d4dae6e67ab08d16e6ab3ce1b1a425415a41))
* **world:** check-maps floods same-map doors back and counts warp people as ways out ([#611](https://github.com/phmatray/sixfold/issues/611)) ([8604be3](https://github.com/phmatray/sixfold/commit/8604be338d2707eaf59186df52f4cfcfefc8abfc))
* **world:** check-maps holds hour gates to the way-out rule ([#605](https://github.com/phmatray/sixfold/issues/605)) ([19b382c](https://github.com/phmatray/sixfold/commit/19b382c1b5f0f18432031461cf1fc01fdb06add3))
* **world:** check-maps ignores shut doors as ways out ([#608](https://github.com/phmatray/sixfold/issues/608)) ([6547b22](https://github.com/phmatray/sixfold/commit/6547b2265e2f455ac5fa057167a7985780dd430d))
* **world:** check-maps samples gates' hour windows too ([#601](https://github.com/phmatray/sixfold/issues/601)) ([3d7b075](https://github.com/phmatray/sixfold/commit/3d7b075215ff9febbc1c8156eef89d73493645d5))
* **world:** check-maps seals a route under the gates that are shut too ([#511](https://github.com/phmatray/sixfold/issues/511)) ([d20b342](https://github.com/phmatray/sixfold/commit/d20b342ab3f7700c04442a8f22e3e80e9930fc88))
* **world:** gate rings clear of names, and the panned chart re-centres ([#510](https://github.com/phmatray/sixfold/issues/510)) ([9b23440](https://github.com/phmatray/sixfold/commit/9b23440f3a6b0c45d338ce0b149e355c5ee54d1c))
* **world:** reduced motion holds the reveal's landmark, not its end ([#515](https://github.com/phmatray/sixfold/issues/515)) ([5b5a190](https://github.com/phmatray/sixfold/commit/5b5a190f66cfd18bbee296d2b087831de90dfbb5))
* **world:** refuse an NPC on a warp landing tile ([#458](https://github.com/phmatray/sixfold/issues/458)) ([#507](https://github.com/phmatray/sixfold/issues/507)) ([4f5556c](https://github.com/phmatray/sixfold/commit/4f5556cf8df2555dc71d72fb31977a071ae686f0))
* **world:** soften the night lantern patch seen through the hero dither ([#516](https://github.com/phmatray/sixfold/issues/516)) ([db1ad6b](https://github.com/phmatray/sixfold/commit/db1ad6bb2dcbe7f70cbcca1377d63a82f4b52306))


### Changed

* **e2e:** give the [#341](https://github.com/phmatray/sixfold/issues/341) world-map journey room on WebKit ([#527](https://github.com/phmatray/sixfold/issues/527)) ([d8011c4](https://github.com/phmatray/sixfold/commit/d8011c41ff6ad5606c5b40bcbbd3fbc22390e473))
* **tools:** one Blender build loop shared by the region and dressing drivers ([#543](https://github.com/phmatray/sixfold/issues/543)) ([6b0b475](https://github.com/phmatray/sixfold/commit/6b0b475f550e2801fafa8f0adf3d150d5e779434))

## [1.14.0](https://github.com/phmatray/sixfold/compare/v1.13.0...v1.14.0) (2026-12-28)


### Added

* **cards:** distinct marks for the four special energies ([#408](https://github.com/phmatray/sixfold/issues/408)) ([#421](https://github.com/phmatray/sixfold/issues/421)) ([77f722a](https://github.com/phmatray/sixfold/commit/77f722a140f30db2a9fcf83378105fe3d3544be9))
* **cards:** set marks and Rare Basics in packs ([#131](https://github.com/phmatray/sixfold/issues/131)) ([#397](https://github.com/phmatray/sixfold/issues/397)) ([5ec28c3](https://github.com/phmatray/sixfold/commit/5ec28c3700a1ebb04026adb8443ab628d74979d6))
* **e2e:** a trailer QA check for length, size, fps, loudness and flashes ([#417](https://github.com/phmatray/sixfold/issues/417)) ([de03250](https://github.com/phmatray/sixfold/commit/de0325078b6a91a377b17535bdcb4e96d2adf6d3))
* **e2e:** one screencast recorder shared by life-clips and the trailer, streaming frames to disk ([#374](https://github.com/phmatray/sixfold/issues/374)) ([#398](https://github.com/phmatray/sixfold/issues/398)) ([b8d9849](https://github.com/phmatray/sixfold/commit/b8d9849c78525e41848651d5c1cfb3ed19909868))
* **e2e:** the trailer cut in Remotion, read from the storyboard ([#378](https://github.com/phmatray/sixfold/issues/378)) ([#440](https://github.com/phmatray/sixfold/issues/440)) ([ef8abf8](https://github.com/phmatray/sixfold/commit/ef8abf82baadbff1e26eb7bcffac7f97658f259a))
* **e2e:** the trailer masters and the storyboard tuned to them ([#498](https://github.com/phmatray/sixfold/issues/498)) ([a45a7be](https://github.com/phmatray/sixfold/commit/a45a7be32b399346a71521a59a32fa7ad8bb2a9a))
* **e2e:** the trailer storyboard as data, held to 60 seconds by a node test ([#373](https://github.com/phmatray/sixfold/issues/373)) ([#394](https://github.com/phmatray/sixfold/issues/394)) ([aaf9e9a](https://github.com/phmatray/sixfold/commit/aaf9e9a0de679833bd5b6ec71a7734490f23711d))
* **e2e:** the trailer's music and sound, recorded from the game's own synth ([#377](https://github.com/phmatray/sixfold/issues/377)) ([#437](https://github.com/phmatray/sixfold/issues/437)) ([da16047](https://github.com/phmatray/sixfold/commit/da16047c672013e90101c693cb89b5bd5272baf2))
* **e2e:** trailer takes of the journey: meadow, inn upstairs, Marlo's and Sable's entrances ([#379](https://github.com/phmatray/sixfold/issues/379)) ([e77bf53](https://github.com/phmatray/sixfold/commit/e77bf5312bef8a5a0a62e06cd92fd37d536ae899))
* **e2e:** trailer takes of the title, a duel, a booster reveal and the binder ([#376](https://github.com/phmatray/sixfold/issues/376)) ([#429](https://github.com/phmatray/sixfold/issues/429)) ([e7c70b6](https://github.com/phmatray/sixfold/commit/e7c70b6fba0f30a8e3fbefe28bed1093eb050622))
* **engine:** a one-per-deck rule for lock cards ([#299](https://github.com/phmatray/sixfold/issues/299)) ([#438](https://github.com/phmatray/sixfold/issues/438)) ([a6bd5a0](https://github.com/phmatray/sixfold/commit/a6bd5a0891d27dc3f9dc57ad80d8e1e50c58a8f6))
* **engine:** bench-counting attacks and bench-from-deck ([#282](https://github.com/phmatray/sixfold/issues/282)) ([#422](https://github.com/phmatray/sixfold/issues/422)) ([da0dba0](https://github.com/phmatray/sixfold/commit/da0dba0ad1111db885bd070242808415361142a1))
* **engine:** branching lines in the deck doctor and the AI ([#436](https://github.com/phmatray/sixfold/issues/436)) ([84561a5](https://github.com/phmatray/sixfold/commit/84561a598d4ce0e5c797129c8ec89a63a2d58b1e))
* **engine:** four one-unit special energies ([#283](https://github.com/phmatray/sixfold/issues/283)) ([#405](https://github.com/phmatray/sixfold/issues/405)) ([1bf5049](https://github.com/phmatray/sixfold/commit/1bf5049b5ee6323126e3dfbd8e32e78b5dc1b068))
* **engine:** trade, pick-up and comeback draw trainers ([#284](https://github.com/phmatray/sixfold/issues/284)) ([44ba29a](https://github.com/phmatray/sixfold/commit/44ba29a740f0608c5ac343a1675c0d3c253ac542))
* **engine:** trade, pick-up and comeback draw trainers ([#284](https://github.com/phmatray/sixfold/issues/284)) ([#424](https://github.com/phmatray/sixfold/issues/424)) ([44ba29a](https://github.com/phmatray/sixfold/commit/44ba29a740f0608c5ac343a1675c0d3c253ac542))
* **tools:** a placement DSL that checks every prop has a reason to stand where it does ([#243](https://github.com/phmatray/sixfold/issues/243)) ([94a70d2](https://github.com/phmatray/sixfold/commit/94a70d29b04abad229a9953fb360f53702e5e971))
* **tools:** make check-maps v2 the default for every outdoor map ([#272](https://github.com/phmatray/sixfold/issues/272)) ([#355](https://github.com/phmatray/sixfold/issues/355)) ([62202d7](https://github.com/phmatray/sixfold/commit/62202d7130346684b3e06fe57c69dffa5bc3adbd))
* **web:** duel prompts for the Crossroads choices ([#286](https://github.com/phmatray/sixfold/issues/286)) ([#427](https://github.com/phmatray/sixfold/issues/427)) ([e9e8aba](https://github.com/phmatray/sixfold/commit/e9e8aba527638604e08c3abd25bce4f0fcc15a4b))
* **world:** a field-puzzle prototype (depot, rime cave, log run) ([#346](https://github.com/phmatray/sixfold/issues/346)) ([9aa2c7c](https://github.com/phmatray/sixfold/commit/9aa2c7ce1f061034dd23d37596206781b2436d9c))
* **world:** a headless level-design overlay pass over every outdoor map ([#366](https://github.com/phmatray/sixfold/issues/366)) ([#426](https://github.com/phmatray/sixfold/issues/426)) ([de8d077](https://github.com/phmatray/sixfold/commit/de8d077bbc0328a6fc89b029f2deebc98d21f8d3))
* **world:** a reveal shot says its place's name and aims at its landmark ([#381](https://github.com/phmatray/sixfold/issues/381)) ([#409](https://github.com/phmatray/sixfold/issues/409)) ([a758eae](https://github.com/phmatray/sixfold/commit/a758eae4b49ed86b155c3d681c26b539809392e2))
* **world:** a whole-world phone-night frame script and a live light count ([#358](https://github.com/phmatray/sixfold/issues/358)) ([#418](https://github.com/phmatray/sixfold/issues/418)) ([9fa867d](https://github.com/phmatray/sixfold/commit/9fa867dfcf5b4e8193611e7912d3ae12766faa6e))
* **world:** an advanced whole-world save for the five-pass playtest ([#357](https://github.com/phmatray/sixfold/issues/357)) ([#411](https://github.com/phmatray/sixfold/issues/411)) ([1a081fd](https://github.com/phmatray/sixfold/commit/1a081fd8ca4ede751fc6237b51f789c654a0bc56))
* **world:** Anvilstead reveals its headframe on the first visit ([#385](https://github.com/phmatray/sixfold/issues/385)) ([#446](https://github.com/phmatray/sixfold/issues/446)) ([de900d7](https://github.com/phmatray/sixfold/commit/de900d7b1f9b12eda4f81b67e947ecc2f9f66eed))
* **world:** Brightwell Square reveals its fountain on the first visit ([#388](https://github.com/phmatray/sixfold/issues/388)) ([#463](https://github.com/phmatray/sixfold/issues/463)) ([0ff4746](https://github.com/phmatray/sixfold/commit/0ff4746ccfa44a3ecf272f12aff8c722248f0404))
* **world:** five-pass test and review of the Dream maps ([#273](https://github.com/phmatray/sixfold/issues/273)) ([#464](https://github.com/phmatray/sixfold/issues/464)) ([8fa6092](https://github.com/phmatray/sixfold/commit/8fa6092aa56e6caa556ffb5c9d7d0d8d996a5c65))
* **world:** Gullhaven reveals its lighthouse on the first visit ([#386](https://github.com/phmatray/sixfold/issues/386)) ([#457](https://github.com/phmatray/sixfold/issues/457)) ([1712edf](https://github.com/phmatray/sixfold/commit/1712edf52106435bf4710b5baf3dcd0cf501638a))
* **world:** hold a shot's keyframe in a debug build and capture every reveal ([#382](https://github.com/phmatray/sixfold/issues/382)) ([1fc3f43](https://github.com/phmatray/sixfold/commit/1fc3f43b1aa4bd813e6fceaf3deff8d36feb20d6))
* **world:** hold a shot's keyframe in a debug build and capture every reveal ([#382](https://github.com/phmatray/sixfold/issues/382)) ([#396](https://github.com/phmatray/sixfold/issues/396)) ([1fc3f43](https://github.com/phmatray/sixfold/commit/1fc3f43b1aa4bd813e6fceaf3deff8d36feb20d6))
* **world:** Lanternmere reveals its lake house on the first visit ([#387](https://github.com/phmatray/sixfold/issues/387)) ([#459](https://github.com/phmatray/sixfold/issues/459)) ([4835176](https://github.com/phmatray/sixfold/commit/4835176c96c4b108c9e15f2814f4c7c39b8804d1))
* **world:** Rootholm reveals its treehouse on the first visit ([#384](https://github.com/phmatray/sixfold/issues/384)) ([#439](https://github.com/phmatray/sixfold/issues/439)) ([587884a](https://github.com/phmatray/sixfold/commit/587884a12214b5146534eb5ed5f6b3b243b95a9f))
* **world:** sit on a seat by walking into it, whatever way it faces ([#345](https://github.com/phmatray/sixfold/issues/345)) ([#347](https://github.com/phmatray/sixfold/issues/347)) ([2c82c66](https://github.com/phmatray/sixfold/commit/2c82c66687ced1a26aa98f177ce736f024aa9f6a))
* **world:** Stormwatch reveals its observatory on the first visit ([#383](https://github.com/phmatray/sixfold/issues/383)) ([#430](https://github.com/phmatray/sixfold/issues/430)) ([caa88ab](https://github.com/phmatray/sixfold/commit/caa88ab7dbd8e43371b4058c7f32b27b1d8e88c1))
* **world:** the Dream maps (Hushwillow Lane, Lanternmere, Moonwell Garden) to the Fernhollow standard ([#271](https://github.com/phmatray/sixfold/issues/271)) ([#348](https://github.com/phmatray/sixfold/issues/348)) ([446fe16](https://github.com/phmatray/sixfold/commit/446fe167cb4386ef4190af8a90a8d6963cacf08f))
* **world:** the meadow reveals its windmill on the first walk in after the intro ([#389](https://github.com/phmatray/sixfold/issues/389)) ([#471](https://github.com/phmatray/sixfold/issues/471)) ([5fc3c39](https://github.com/phmatray/sixfold/commit/5fc3c397d70a99f66c351d7a2bd18bcb2a364326))


### Fixed

* **ai:** estimate applies the any-colour special energy's -10 ([#407](https://github.com/phmatray/sixfold/issues/407)) ([#412](https://github.com/phmatray/sixfold/issues/412)) ([ccd34a0](https://github.com/phmatray/sixfold/commit/ccd34a098aa8b73d947315d3594350341de09df3))
* **ai:** estimate applies the defender's coin-flip prevention ([#413](https://github.com/phmatray/sixfold/issues/413)) ([#416](https://github.com/phmatray/sixfold/issues/416)) ([d828e45](https://github.com/phmatray/sixfold/commit/d828e45ffefa09c6c3148ec3db2427a4c34ecea4))
* **cards:** resistance errata and real prices for dormant mechanics ([#130](https://github.com/phmatray/sixfold/issues/130)) ([#354](https://github.com/phmatray/sixfold/issues/354)) ([be41ca2](https://github.com/phmatray/sixfold/commit/be41ca2312e2d799f521b02bece15e2649bb38d1))
* **e2e:** leave no partial frames or output when the screencast recorder fails ([#402](https://github.com/phmatray/sixfold/issues/402)) ([#404](https://github.com/phmatray/sixfold/issues/404)) ([419783e](https://github.com/phmatray/sixfold/commit/419783e7f3243b9bcb63f039a388bb530a4628c9))
* **e2e:** reveal shots wait for the drawn pitch to settle ([#447](https://github.com/phmatray/sixfold/issues/447)) ([#453](https://github.com/phmatray/sixfold/issues/453)) ([1a9a17c](https://github.com/phmatray/sixfold/commit/1a9a17c3e66ed92e70d71d01f71e82c2f36a83b2))
* **e2e:** shots specs wait on drawn frames, not seconds, on a starved CI runner ([#425](https://github.com/phmatray/sixfold/issues/425)) ([7cbfe94](https://github.com/phmatray/sixfold/commit/7cbfe94dd18971d19873186d9273eddc723a0d1b))
* **e2e:** trailer takes hide the Skip button, the Saved note and toasts ([#449](https://github.com/phmatray/sixfold/issues/449)) ([#450](https://github.com/phmatray/sixfold/issues/450)) ([1a94082](https://github.com/phmatray/sixfold/commit/1a940828b095466d4a699f2b322d624a7dd1a920))
* **engine:** keep the AI and budget shield scales apart by name ([#393](https://github.com/phmatray/sixfold/issues/393)) ([#419](https://github.com/phmatray/sixfold/issues/419)) ([a917307](https://github.com/phmatray/sixfold/commit/a917307d88a8f25215195a1c66a6809542031d9b))
* **meta:** cap each card name at its max_copies ([#441](https://github.com/phmatray/sixfold/issues/441)) ([#443](https://github.com/phmatray/sixfold/issues/443)) ([58db496](https://github.com/phmatray/sixfold/commit/58db4967f267d78f584653774b4efbe2cc563a40))
* **tools:** check-maps holds a shot+wake reveal to its place caption ([#423](https://github.com/phmatray/sixfold/issues/423)) ([2fe07a8](https://github.com/phmatray/sixfold/commit/2fe07a8afe696adab83c181ea144ec0e96349a87))
* **tools:** the placement fix planner keeps twins, spots and except ([#351](https://github.com/phmatray/sixfold/issues/351)) ([#406](https://github.com/phmatray/sixfold/issues/406)) ([3cba5a4](https://github.com/phmatray/sixfold/commit/3cba5a41124007548a1afea49db80e14ce97a3d4))
* **web:** E on a talk's last line only closes it ([#479](https://github.com/phmatray/sixfold/issues/479)) ([#489](https://github.com/phmatray/sixfold/issues/489)) ([b1555ad](https://github.com/phmatray/sixfold/commit/b1555ad0943947a6e8d5f256e69c627f5c29968d))
* **web:** frame badge shows each special energy's own mark ([#428](https://github.com/phmatray/sixfold/issues/428)) ([#433](https://github.com/phmatray/sixfold/issues/433)) ([d008394](https://github.com/phmatray/sixfold/commit/d008394948c202de399af835389820870df24604))
* **web:** the journal's next line wraps as one sentence ([#480](https://github.com/phmatray/sixfold/issues/480)) ([#495](https://github.com/phmatray/sixfold/issues/495)) ([9d11cb8](https://github.com/phmatray/sixfold/commit/9d11cb8a2cf4f9ce958b2ffc53c0d3259fbb0bf1))
* **web:** the world map's gate marks have a key ([#478](https://github.com/phmatray/sixfold/issues/478)) ([#487](https://github.com/phmatray/sixfold/issues/487)) ([ca7c276](https://github.com/phmatray/sixfold/commit/ca7c276b52f58fd7b1d5a5b377f30a5317abf2a5))
* **world:** a reduced-motion shot is live only once its pose loads ([#435](https://github.com/phmatray/sixfold/issues/435)) ([d2d26ca](https://github.com/phmatray/sixfold/commit/d2d26cab50b42bcfdca4fb44af6bae3258bbd73d))
* **world:** a reveal shot is drawn before the scene goes on ([#466](https://github.com/phmatray/sixfold/issues/466)) ([#468](https://github.com/phmatray/sixfold/issues/468)) ([f3cda3b](https://github.com/phmatray/sixfold/commit/f3cda3bd5a0d55d216c0ff62f3436d1aabebca11))
* **world:** a superseded shot hold never lands, and the capture releases its hold on failure ([#382](https://github.com/phmatray/sixfold/issues/382)) ([1fc3f43](https://github.com/phmatray/sixfold/commit/1fc3f43b1aa4bd813e6fceaf3deff8d36feb20d6))
* **world:** blank frame after a map re-entry, stale area name, sealed start tile ([#338](https://github.com/phmatray/sixfold/issues/338)) ([#448](https://github.com/phmatray/sixfold/issues/448)) ([a7a6fe8](https://github.com/phmatray/sixfold/commit/a7a6fe8927941b95c497a9cc2b7a3c6d5f4e7130))
* **world:** every person stands on a dark sole, not a white rectangle ([#340](https://github.com/phmatray/sixfold/issues/340)) ([#451](https://github.com/phmatray/sixfold/issues/451)) ([c7e334e](https://github.com/phmatray/sixfold/commit/c7e334e7f923a8cac6845a9217d46d1e5ca3f1a2))
* **world:** leaving the Smugglers' Nook lands by its cave mouth ([#452](https://github.com/phmatray/sixfold/issues/452)) ([#455](https://github.com/phmatray/sixfold/issues/455)) ([e8a00ec](https://github.com/phmatray/sixfold/commit/e8a00eca925ade0b2f3a99a25394e1e83f1c5874))
* **world:** Lou points the right way to each boat ([#482](https://github.com/phmatray/sixfold/issues/482)) ([#490](https://github.com/phmatray/sixfold/issues/490)) ([d2ff9e1](https://github.com/phmatray/sixfold/commit/d2ff9e1069012dcecca76d274f3e23e35a84c347))
* **world:** releasing a held shot hands the camera back like a shot's end ([#401](https://github.com/phmatray/sixfold/issues/401)) ([1fc3f43](https://github.com/phmatray/sixfold/commit/1fc3f43b1aa4bd813e6fceaf3deff8d36feb20d6))
* **world:** the charted world map is readable on a phone ([#341](https://github.com/phmatray/sixfold/issues/341)) ([#460](https://github.com/phmatray/sixfold/issues/460)) ([f9468e8](https://github.com/phmatray/sixfold/commit/f9468e816311361fc08a1ee7a67342f2e5831995))
* **world:** the Gullhaven jetty reaches both ferry gangways ([#472](https://github.com/phmatray/sixfold/issues/472)) ([#473](https://github.com/phmatray/sixfold/issues/473)) ([3bf0b51](https://github.com/phmatray/sixfold/commit/3bf0b51c2284e25b94ec91af694d11057cf4eecb))
* **world:** the hedge gap's prompt reads as a sentence ([#481](https://github.com/phmatray/sixfold/issues/481)) ([#491](https://github.com/phmatray/sixfold/issues/491)) ([54a3c69](https://github.com/phmatray/sixfold/commit/54a3c69f81d4181dc74f15a6459b8872aa0ef656))
* **world:** the Hub and Grove five-pass hesitations ([#337](https://github.com/phmatray/sixfold/issues/337)) ([#456](https://github.com/phmatray/sixfold/issues/456)) ([b28d9ec](https://github.com/phmatray/sixfold/commit/b28d9ec1083dbe10c1db81d4e0c98b414737b481))
* **world:** the Hushwillow Lane ford sign and shrine ledge ([#476](https://github.com/phmatray/sixfold/issues/476)) ([#484](https://github.com/phmatray/sixfold/issues/484)) ([d2c4748](https://github.com/phmatray/sixfold/commit/d2c47484c2e1f5dce1e25362f2e1e69e4e66cfc8))
* **world:** the meadow's shared hesitation spots name what is seen and clear the walk ([#475](https://github.com/phmatray/sixfold/issues/475)) ([#483](https://github.com/phmatray/sixfold/issues/483)) ([f095f85](https://github.com/phmatray/sixfold/commit/f095f8566e990591eda8df1d00aa889ffb4d39f6))
* **world:** the square's bench is off the walk ([#477](https://github.com/phmatray/sixfold/issues/477)) ([#486](https://github.com/phmatray/sixfold/issues/486)) ([46bc965](https://github.com/phmatray/sixfold/commit/46bc9652a4ee4dd3768abd35e503fdf8888704b8))
* **world:** the whole-world A–J audit and the final phone-night table ([#362](https://github.com/phmatray/sixfold/issues/362)) ([#497](https://github.com/phmatray/sixfold/issues/497)) ([54c31dd](https://github.com/phmatray/sixfold/commit/54c31dd287ffb403950aa0385df99cc7aa676bcb))


### Changed

* bound and retry the WebKit install so a hung apt mirror cannot cancel a shard ([#431](https://github.com/phmatray/sixfold/issues/431)) ([6ac1246](https://github.com/phmatray/sixfold/commit/6ac1246b6c0cf81b5fd7757bcbabcdf19e33943d))
* cache WebKit's apt packages so a slow mirror can't fail a browser shard ([#454](https://github.com/phmatray/sixfold/issues/454)) ([eb72271](https://github.com/phmatray/sixfold/commit/eb722714414f71e1e571a1bcb0a3a959e3f9acb5))
* **desktop:** extract Trunk with PowerShell, Git Bash lost unzip ([#392](https://github.com/phmatray/sixfold/issues/392)) ([b51fbe2](https://github.com/phmatray/sixfold/commit/b51fbe22154386d22c39f78d7600ca959a89892b))
* steady the routines, drop and WebKit packs journeys ([#237](https://github.com/phmatray/sixfold/issues/237)) ([#356](https://github.com/phmatray/sixfold/issues/356)) ([0d3318d](https://github.com/phmatray/sixfold/commit/0d3318d54db5bf1d724ef4278b88bc9022f33151))


### Documentation

* name the debug tooling in CLAUDE.md ([#364](https://github.com/phmatray/sixfold/issues/364)) ([9e60dc6](https://github.com/phmatray/sixfold/commit/9e60dc671b7e25f6017f1667a74ab3aa8fbdf9c0))
* **world:** the whole world's level design is signed off ([#501](https://github.com/phmatray/sixfold/issues/501)) ([ad02566](https://github.com/phmatray/sixfold/commit/ad025665cc0f89e097ec4b11546b23657d46a025))
* **world:** the whole-world playtest on a new save ([#359](https://github.com/phmatray/sixfold/issues/359)) ([#469](https://github.com/phmatray/sixfold/issues/469)) ([970eedf](https://github.com/phmatray/sixfold/commit/970eedf05083eab8a61326c6cfb9b26c77978a07))
* **world:** the whole-world playtest on an advanced save ([#360](https://github.com/phmatray/sixfold/issues/360)) ([#470](https://github.com/phmatray/sixfold/issues/470)) ([61232f1](https://github.com/phmatray/sixfold/commit/61232f1fcb8046ff3a193fc6045a7e5a83c7fa06))
* **world:** the whole-world playtest's shared spots and perf overruns, each filed as a fix ([#361](https://github.com/phmatray/sixfold/issues/361)) ([#474](https://github.com/phmatray/sixfold/issues/474)) ([b3e35cd](https://github.com/phmatray/sixfold/commit/b3e35cd5a9320322780457a1f1708d5485ce528f))

## [1.13.0](https://github.com/phmatray/sixfold/compare/v1.12.0...v1.13.0) (2026-11-02)


### Added

* **world:** a shot cue in the engine, guarded by check-maps ([#255](https://github.com/phmatray/sixfold/issues/255)) ([2d48998](https://github.com/phmatray/sixfold/commit/2d489981a611bd1452ace28aea086eec8e0a6215))
* **world:** author camera shots with Theatre Studio in debug builds, and the authoring guide ([#269](https://github.com/phmatray/sixfold/issues/269)) ([4d352e2](https://github.com/phmatray/sixfold/commit/4d352e25819f5cb714e5ba6b524f8ec9fd00800f))
* **world:** five-pass test and review of the Ember and Stone maps ([#264](https://github.com/phmatray/sixfold/issues/264)) ([346a858](https://github.com/phmatray/sixfold/commit/346a8587e430f6184bee02f5b25cd79c6e950cdf))
* **world:** five-pass test and review of the Hub and Grove maps ([#259](https://github.com/phmatray/sixfold/issues/259)) ([4978d28](https://github.com/phmatray/sixfold/commit/4978d28297d32c97a888616b95def5042a997ad6))
* **world:** five-pass test and review of the Tide and Storm maps ([#268](https://github.com/phmatray/sixfold/issues/268)) ([f79396e](https://github.com/phmatray/sixfold/commit/f79396ebd73d0ad0c14a80af441704108cff5030))
* **world:** the Ember maps (quarry, Cinderwick, Kilnmouth) to the Fernhollow standard ([#261](https://github.com/phmatray/sixfold/issues/261)) ([0bc6079](https://github.com/phmatray/sixfold/commit/0bc6079aa436623297e0b08d893afc930c50063c))
* **world:** the Grove maps (Rootholm, Elder Ring) to the Fernhollow standard ([#258](https://github.com/phmatray/sixfold/issues/258)) ([4e48c47](https://github.com/phmatray/sixfold/commit/4e48c47932f068d7f81303f5e3fc45d45aa62559))
* **world:** the Hub maps (meadow, Brightwell Square) to the Fernhollow standard ([#257](https://github.com/phmatray/sixfold/issues/257)) ([c0b60cf](https://github.com/phmatray/sixfold/commit/c0b60cf5ff8998383bd83a6f32f450c69fbe5fea))
* **world:** the shot player, and Cinderwick's reveal as the first authored shot ([#262](https://github.com/phmatray/sixfold/issues/262)) ([27aa42e](https://github.com/phmatray/sixfold/commit/27aa42ed0b3d80d1b368b1f31e2716c97b43196e))
* **world:** the Stone maps (Undermine, Scree Pass, Anvilstead, Bastion) to the Fernhollow standard ([#263](https://github.com/phmatray/sixfold/issues/263)) ([c7c38d4](https://github.com/phmatray/sixfold/commit/c7c38d4926a31c13c8c43be181598402d1ade7ea))
* **world:** the Storm maps (Downs, Stormwatch, Rodspire) to the Fernhollow standard ([#267](https://github.com/phmatray/sixfold/issues/267)) ([5974e01](https://github.com/phmatray/sixfold/commit/5974e011e146d2fc1e9ebb0a3eabd80e6f9dc433))
* **world:** the Tide maps (seaside, Gullhaven, Bellflats) to the Fernhollow standard ([#266](https://github.com/phmatray/sixfold/issues/266)) ([561195a](https://github.com/phmatray/sixfold/commit/561195a6510b39088cc7b27c44ddaa4fc95816a9))
* **world:** vendor Theatre.js core and settle how Studio drives it ([#254](https://github.com/phmatray/sixfold/issues/254)) ([98b8633](https://github.com/phmatray/sixfold/commit/98b863308b331ee257c9c5816f25829fb5d9996b))


### Fixed

* **ai:** Hard beats Normal in every mirror, Dream Veil included ([#315](https://github.com/phmatray/sixfold/issues/315)) ([e463cbc](https://github.com/phmatray/sixfold/commit/e463cbc405570c31405cd9faf3826d1bf51665b8))
* **ai:** Hard beats Normal in the mirrors again (refit after the [#45](https://github.com/phmatray/sixfold/issues/45) rules) ([#232](https://github.com/phmatray/sixfold/issues/232)) ([27bcb1c](https://github.com/phmatray/sixfold/commit/27bcb1cd5555519035b9db2a0a55eff7db5416e8))
* the 1.13 design audit ([#343](https://github.com/phmatray/sixfold/issues/343)) ([ce3b55a](https://github.com/phmatray/sixfold/commit/ce3b55aa1360ef21018d82469bba4797dcfaef0a))
* **web:** the secret hum is silenced whenever the world unmounts ([#229](https://github.com/phmatray/sixfold/issues/229)) ([f649aa2](https://github.com/phmatray/sixfold/commit/f649aa2d0a78cb88d647fa36716a609f61f7aab5))
* **world:** a challenge card ignores the Enter that ended the duelist's lines ([#241](https://github.com/phmatray/sixfold/issues/241)) ([32b4216](https://github.com/phmatray/sixfold/commit/32b4216ccfb4be06a142380c25d77c2265f37d6e))
* **world:** put the map's shortcut and drop marks under their place's name, and say what they mean ([#274](https://github.com/phmatray/sixfold/issues/274)) ([1b17dc9](https://github.com/phmatray/sixfold/commit/1b17dc9eb8041456c52869f87a5131d83ad0e6e6))
* **world:** the camera eases back from a shot over several frames at any frame rate ([#332](https://github.com/phmatray/sixfold/issues/332)) ([d88cb74](https://github.com/phmatray/sixfold/commit/d88cb7472856c67bf8f24cf42e2813275bbe0546))
* **world:** the first goal says where Tobin is ([#252](https://github.com/phmatray/sixfold/issues/252)) ([99f6391](https://github.com/phmatray/sixfold/commit/99f63915422c107c253e38baf911be1d548726b1)), closes [#242](https://github.com/phmatray/sixfold/issues/242)
* **world:** the Moonwell arch and the Lanternmere lake house lose their crescents ([#342](https://github.com/phmatray/sixfold/issues/342)) ([8168123](https://github.com/phmatray/sixfold/commit/8168123c2081a92a1bd9d495dc4f42179dc4f798))
* **world:** the secret clues point at the right place ([#228](https://github.com/phmatray/sixfold/issues/228)) ([6c796e1](https://github.com/phmatray/sixfold/commit/6c796e1c9ada760258142c25becbdf2240e72ff6))


### Changed

* **engine:** split the game around the duel into a sixfold-meta crate ([#244](https://github.com/phmatray/sixfold/issues/244)) ([dd9a5b1](https://github.com/phmatray/sixfold/commit/dd9a5b15b555b4b691737a99e3f23cda84c22478))
* run the browser tests on six machines, and the web build beside the lint ([#246](https://github.com/phmatray/sixfold/issues/246)) ([2600b24](https://github.com/phmatray/sixfold/commit/2600b24c8f9fb82f272fad40c1aa681d8474597b))
* **web:** take the effect reading, the item table and four sheets out of WorldScreen ([#251](https://github.com/phmatray/sixfold/issues/251)) ([2dbd06b](https://github.com/phmatray/sixfold/commit/2dbd06b50cab2e24a5e6a0148e7d4910c43f8159))
* **world:** take the camera math, the HUD and tile picking out of world.js ([#245](https://github.com/phmatray/sixfold/issues/245)) ([8a511f4](https://github.com/phmatray/sixfold/commit/8a511f4c11010c51f4dd8e22f832a0e46e87e6a5))


### Documentation

* **world:** re-measure the campaign for the two secret duelists ([#230](https://github.com/phmatray/sixfold/issues/230)) ([d7aea0c](https://github.com/phmatray/sixfold/commit/d7aea0c7ec79d5dbf5f2325be319cc9f7f33ba3f))

## [1.12.0](https://github.com/phmatray/sixfold/compare/v1.11.0...v1.12.0) (2026-11-01)


### Added

* **world:** a post-processing pass — tone mapping, ambient occlusion, bloom and a colour grade ([#225](https://github.com/phmatray/sixfold/issues/225)) ([#227](https://github.com/phmatray/sixfold/issues/227)) ([10b31bf](https://github.com/phmatray/sixfold/commit/10b31bf2a9efd03bdf72ed76ac70dbc68897639a))
* **world:** biome transitions on every border ([#118](https://github.com/phmatray/sixfold/issues/118)) ([#215](https://github.com/phmatray/sixfold/issues/215)) ([c626147](https://github.com/phmatray/sixfold/commit/c626147840854ac8a9a60a00f111b86e823a5862))
* **world:** loops, shortcuts and an honest world map ([#117](https://github.com/phmatray/sixfold/issues/117)) ([#216](https://github.com/phmatray/sixfold/issues/216)) ([ea44f28](https://github.com/phmatray/sixfold/commit/ea44f28ff950caa65310c1854cb158aeba5d07b6))
* **world:** secrets ([#116](https://github.com/phmatray/sixfold/issues/116)) ([#222](https://github.com/phmatray/sixfold/issues/222)) ([02fa7de](https://github.com/phmatray/sixfold/commit/02fa7de52bb13c93f22dff851c9b03c864d49d7d))
* **world:** ten dressing props built in Blender ([#233](https://github.com/phmatray/sixfold/issues/233)) ([#234](https://github.com/phmatray/sixfold/issues/234)) ([91928a6](https://github.com/phmatray/sixfold/commit/91928a65463a99eaf2a74b3b1807611f3eaca31a))


### Fixed

* the 1.12 design audit ([#239](https://github.com/phmatray/sixfold/issues/239)) ([178a51c](https://github.com/phmatray/sixfold/commit/178a51cb0281ea7126f924d88bba3afecd9c45e0))
* **world:** switching EN/FR in Options keeps the menu open ([#212](https://github.com/phmatray/sixfold/issues/212)) ([#217](https://github.com/phmatray/sixfold/issues/217)) ([c61bfcb](https://github.com/phmatray/sixfold/commit/c61bfcbb60b0160effd1780a2257c72603847cdd))
* **world:** the beds upstairs at an inn are in frame on a phone ([#213](https://github.com/phmatray/sixfold/issues/213)) ([#218](https://github.com/phmatray/sixfold/issues/218)) ([930afb9](https://github.com/phmatray/sixfold/commit/930afb9683830ee3ef1bc6a4ef3845c615b5d091))


### Documentation

* **roadmap:** 1.13 takes the open issues the roadmap was missing ([#235](https://github.com/phmatray/sixfold/issues/235)) ([def74fe](https://github.com/phmatray/sixfold/commit/def74fe14df9ad142b087fc086651ac6e2c41662))

## [1.11.0](https://github.com/phmatray/sixfold/compare/v1.10.0...v1.11.0) (2026-10-28)


### Added

* **desktop:** a desktop app with Tauri, ready for a Steam beta ([#185](https://github.com/phmatray/sixfold/issues/185)) ([#186](https://github.com/phmatray/sixfold/issues/186)) ([ef7040a](https://github.com/phmatray/sixfold/commit/ef7040a05d285c9a23df993e3ee04686cdcced58))
* **duel:** a world duel won with packs offers Open it now ([#208](https://github.com/phmatray/sixfold/issues/208)) ([80a7e04](https://github.com/phmatray/sixfold/commit/80a7e04971ea69816cc97f43c8ff2705fd67fe43))
* **world:** ambient life and micro-events ([#115](https://github.com/phmatray/sixfold/issues/115)) ([#182](https://github.com/phmatray/sixfold/issues/182)) ([890e5d6](https://github.com/phmatray/sixfold/commit/890e5d65f795d10da78d26d523bd428b5c0323a9))
* **world:** Blender-built critter, bird and boat models replace the placeholders ([#189](https://github.com/phmatray/sixfold/issues/189)) ([#203](https://github.com/phmatray/sixfold/issues/203)) ([8c26097](https://github.com/phmatray/sixfold/commit/8c260976aa8669467464357ecca07e2e65d3505f))
* **world:** every inn has an upstairs with its beds ([#193](https://github.com/phmatray/sixfold/issues/193)) ([#199](https://github.com/phmatray/sixfold/issues/199)) ([9adbf24](https://github.com/phmatray/sixfold/commit/9adbf24a0917247347377485b6c06726cd1962a8))
* **world:** NPC routines ([#113](https://github.com/phmatray/sixfold/issues/113)) ([#181](https://github.com/phmatray/sixfold/issues/181)) ([db9228c](https://github.com/phmatray/sixfold/commit/db9228ccf674becd9b09e17e769dfcad3eec3454))
* **world:** open your packs from the world, without going back to the title ([#194](https://github.com/phmatray/sixfold/issues/194)) ([#202](https://github.com/phmatray/sixfold/issues/202)) ([ac33a4e](https://github.com/phmatray/sixfold/commit/ac33a4ed99b90868d5557077bddd3634044406ee))
* **world:** reactions and persistence ([#114](https://github.com/phmatray/sixfold/issues/114)) ([#188](https://github.com/phmatray/sixfold/issues/188)) ([8c7809d](https://github.com/phmatray/sixfold/commit/8c7809dab34ca766aec9d74e7d7aaa71cf9ed579))
* **world:** three camera angles to choose from ([#148](https://github.com/phmatray/sixfold/issues/148)) ([#180](https://github.com/phmatray/sixfold/issues/180)) ([16f5130](https://github.com/phmatray/sixfold/commit/16f51303483363b4499b166179166f8713de6990))


### Fixed

* **cards:** a revealed card no longer shows through its turned-away side in WebKit ([#205](https://github.com/phmatray/sixfold/issues/205)) ([#207](https://github.com/phmatray/sixfold/issues/207)) ([d48f6ed](https://github.com/phmatray/sixfold/commit/d48f6ed7e9223c7a8270ced033a924239cc8c67a))
* **cards:** nothing on a card face spills past its edge ([#195](https://github.com/phmatray/sixfold/issues/195)) ([14b9a68](https://github.com/phmatray/sixfold/commit/14b9a68057ec32be473edda132306aa5f88007e1))
* the 1.11 design audit ([#211](https://github.com/phmatray/sixfold/issues/211)) ([b94a2e2](https://github.com/phmatray/sixfold/commit/b94a2e23eca614c782f0d956f774e71b88ade53d))
* **title:** the way back to the title no longer freezes the page on a software renderer ([#214](https://github.com/phmatray/sixfold/issues/214)) ([4f8cdc4](https://github.com/phmatray/sixfold/commit/4f8cdc4b78279eb34803ffc405521de596b79243))
* **ui:** achievements wear a faceted hex, not a six-pointed star, and are called Succès ([#197](https://github.com/phmatray/sixfold/issues/197)) ([53f253d](https://github.com/phmatray/sixfold/commit/53f253d5ca1894e5f6c691f8a51fce137110f802))
* **ui:** the inn's rest panel reads, and its counter shows its packs and singles ([#196](https://github.com/phmatray/sixfold/issues/196)) ([92f054b](https://github.com/phmatray/sixfold/commit/92f054b7a5e981d6e56da367408b69129a1a7347))
* **ui:** the title's signboards hold still and say their whole line ([#198](https://github.com/phmatray/sixfold/issues/198)) ([2df156a](https://github.com/phmatray/sixfold/commit/2df156af23f80c6778e6a5791a626e7e918eec5d))
* **world:** one owner for the camera angle, and no C/R3 binding clash ([#191](https://github.com/phmatray/sixfold/issues/191)) ([a15ca9b](https://github.com/phmatray/sixfold/commit/a15ca9b06002608972d09900daebd391df5a0aeb))
* **world:** the seal-duel arc's last polish ([#201](https://github.com/phmatray/sixfold/issues/201)) ([186a161](https://github.com/phmatray/sixfold/commit/186a16151569eb435c01033d528260e5eb3911e4))


### Performance

* **world:** hold a 16.7 ms frame with 6 routine walkers ([#187](https://github.com/phmatray/sixfold/issues/187)) ([#200](https://github.com/phmatray/sixfold/issues/200)) ([720fbe7](https://github.com/phmatray/sixfold/commit/720fbe7bb02b4f7e2843623a1f2706da83b2d2cf))


### Changed

* **cards:** Trainer cards become Gear (Objet), and nobody in Sixfold is a trainer ([#192](https://github.com/phmatray/sixfold/issues/192)) ([#204](https://github.com/phmatray/sixfold/issues/204)) ([7af3ed7](https://github.com/phmatray/sixfold/commit/7af3ed702e4a13f402366c9e26cec23767ed55df))


### Documentation

* refresh the README for 1.10, with a banner and screenshots ([#178](https://github.com/phmatray/sixfold/issues/178)) ([4dbcf5a](https://github.com/phmatray/sixfold/commit/4dbcf5a91f42d355dbf1dbfaf72e3bad5ebcf1bf))

## [1.10.0](https://github.com/phmatray/sixfold/compare/v1.9.1...v1.10.0) (2026-10-28)


### Added

* **campaign:** a seal keeper accepts only once you've beaten enough of their region's duelists ([#150](https://github.com/phmatray/sixfold/issues/150)) ([#169](https://github.com/phmatray/sixfold/issues/169)) ([8a4945f](https://github.com/phmatray/sixfold/commit/8a4945f6b3d528396111427623fa4759f9b0dd4d))
* **duel:** a seal duel looks like one ([#151](https://github.com/phmatray/sixfold/issues/151)) ([#168](https://github.com/phmatray/sixfold/issues/168)) ([9524bc6](https://github.com/phmatray/sixfold/commit/9524bc693f3944bea7d1b1e582a209303a1dcf88))
* **tools:** check-maps v2 — blocking and advisory level-design checks ([#110](https://github.com/phmatray/sixfold/issues/110)) ([#164](https://github.com/phmatray/sixfold/issues/164)) ([409958b](https://github.com/phmatray/sixfold/commit/409958bd8847bf688f69b4420ab75a5b361f30aa))
* **tools:** world debug overlays ([#111](https://github.com/phmatray/sixfold/issues/111)) ([#165](https://github.com/phmatray/sixfold/issues/165)) ([238e0a0](https://github.com/phmatray/sixfold/commit/238e0a0c4415b3de322491c5f8dc087ad73fc7c3))
* **world:** an arrival and an entrance at every seal site ([#152](https://github.com/phmatray/sixfold/issues/152)) ([#171](https://github.com/phmatray/sixfold/issues/171)) ([a14f983](https://github.com/phmatray/sixfold/commit/a14f983d57cac55fca3efdd53f2c4964b293b308))
* **world:** Fernhollow Trail, the reference map ([#112](https://github.com/phmatray/sixfold/issues/112)) ([#170](https://github.com/phmatray/sixfold/issues/170)) ([cbaa825](https://github.com/phmatray/sixfold/commit/cbaa82518ae29436bf1be5d65e8cdbda0e2e70f8))
* **world:** the seal is won on stage, and a defeat is met with respect ([#153](https://github.com/phmatray/sixfold/issues/153)) ([#172](https://github.com/phmatray/sixfold/issues/172)) ([7d7548d](https://github.com/phmatray/sixfold/commit/7d7548d4c6cde995c1ae715dcb9c8f73779ed7c9))
* **world:** the six seal keepers stand at their seal sites ([#149](https://github.com/phmatray/sixfold/issues/149)) ([#163](https://github.com/phmatray/sixfold/issues/163)) ([00925d3](https://github.com/phmatray/sixfold/commit/00925d3f779d4265d4145e69c980c9bcb15d964a))
* **world:** the Warden's duel is the grandest ([#154](https://github.com/phmatray/sixfold/issues/154)) ([#173](https://github.com/phmatray/sixfold/issues/173)) ([0242683](https://github.com/phmatray/sixfold/commit/024268321dbf9463d91ce66c64e75eb006d873e1))


### Fixed

* the 1.10 design audit ([#175](https://github.com/phmatray/sixfold/issues/175)) ([bf7930e](https://github.com/phmatray/sixfold/commit/bf7930ebf3d917fd38f713661344c27cfd8e020b))
* **world:** an arrow pressed while a door fades in is no longer lost ([#174](https://github.com/phmatray/sixfold/issues/174)) ([862a27b](https://github.com/phmatray/sixfold/commit/862a27b68be91a980ce24a9fb9ebc6b65e21ca59))
* **world:** the first talk on a map no longer freezes while the speaker's bust is drawn ([#159](https://github.com/phmatray/sixfold/issues/159)) ([#167](https://github.com/phmatray/sixfold/issues/167)) ([da83a28](https://github.com/phmatray/sixfold/commit/da83a285a0f52946da1038e211d08cfb8fc493f5))
* **world:** the seal-duel staging, polished to an independent critique ([#155](https://github.com/phmatray/sixfold/issues/155)) ([#176](https://github.com/phmatray/sixfold/issues/176)) ([7c7c035](https://github.com/phmatray/sixfold/commit/7c7c0351466a2d824bd9b2f06f1b8ad82f227cfc))

## [1.9.1](https://github.com/phmatray/sixfold/compare/v1.9.0...v1.9.1) (2026-10-27)


### Fixed

* **world:** tap to walk is an option on touch screens, the on-screen arrows by default ([#160](https://github.com/phmatray/sixfold/issues/160)) ([47e28d8](https://github.com/phmatray/sixfold/commit/47e28d82da9f4a93c1596e1329042b3673260947))

## [1.9.0](https://github.com/phmatray/sixfold/compare/v1.8.0...v1.9.0) (2026-10-27)


### Added

* a logo for Sixfold ([#128](https://github.com/phmatray/sixfold/issues/128)) ([c4a990f](https://github.com/phmatray/sixfold/commit/c4a990fb4cb4d18c28810c088ec42ab014beb378))
* **a11y:** readable, high-contrast, screen-reader-friendly ([#70](https://github.com/phmatray/sixfold/issues/70)) ([#94](https://github.com/phmatray/sixfold/issues/94)) ([4d38132](https://github.com/phmatray/sixfold/commit/4d3813284e64b59138c444fff8c3d207effa04d6))
* **decks:** a deck builder with an auto mode, suggestions and unlockable decks ([#102](https://github.com/phmatray/sixfold/issues/102)) ([#103](https://github.com/phmatray/sixfold/issues/103)) ([3cf7484](https://github.com/phmatray/sixfold/commit/3cf7484eb144ec1d5c0631202e02f2e641cead3b))
* **ui:** a title that shows the world, and game-like menus ([#101](https://github.com/phmatray/sixfold/issues/101)) ([ac568a4](https://github.com/phmatray/sixfold/commit/ac568a48ecf59ddcd404c5dd4562a158ee6fc356))
* **ui:** screen transitions and one visual grammar ([#60](https://github.com/phmatray/sixfold/issues/60)) ([#96](https://github.com/phmatray/sixfold/issues/96)) ([ba2f169](https://github.com/phmatray/sixfold/commit/ba2f16947d3ed9a203c4703aa472eca512926616))
* **world:** a challenge panel that stays in the world ([#108](https://github.com/phmatray/sixfold/issues/108)) ([93e32bb](https://github.com/phmatray/sixfold/commit/93e32bbad7a032a1941fa27e4de34ec14e499864))
* **world:** books you can take from the shelves to read about the rules and the world ([#104](https://github.com/phmatray/sixfold/issues/104)) ([#106](https://github.com/phmatray/sixfold/issues/106)) ([1e9e4a6](https://github.com/phmatray/sixfold/commit/1e9e4a67314a65e13153c2579a31b84a4ee00750))
* **world:** doors that open on every building, and model fixes ([#126](https://github.com/phmatray/sixfold/issues/126)) ([e2db937](https://github.com/phmatray/sixfold/commit/e2db9371f934922b921a1b60562295b3bd80dbc3))
* **world:** sit on benches and chairs ([#107](https://github.com/phmatray/sixfold/issues/107)) ([275552d](https://github.com/phmatray/sixfold/commit/275552df390ca559b0a14e12144e2d58cc9a3da3))


### Fixed

* 1.9 design audit and stable browser tests ([#138](https://github.com/phmatray/sixfold/issues/138)) ([9503417](https://github.com/phmatray/sixfold/commit/950341740701565c0db6836896f59c397e91f7ae))
* **world:** the hero climbs porch steps instead of walking through them ([#109](https://github.com/phmatray/sixfold/issues/109)) ([6fa7931](https://github.com/phmatray/sixfold/commit/6fa7931e368511345f9c38f2fd8e95cbb6df3a21))


### Changed

* run the web crate's tests ([#156](https://github.com/phmatray/sixfold/issues/156)) ([105401d](https://github.com/phmatray/sixfold/commit/105401d25d3a9d40569ae841c08dda78513b4fb5))


### Documentation

* Deep Seals moves to 1.17, before 2.0 ([#139](https://github.com/phmatray/sixfold/issues/139)) ([e444003](https://github.com/phmatray/sixfold/commit/e44400389be5155744c58891b017d75b6bcd0398))
* level-design guide and the world roadmap (1.10 to 1.14) ([#125](https://github.com/phmatray/sixfold/issues/125)) ([94ea881](https://github.com/phmatray/sixfold/commit/94ea881b1b225da2126182fccc372ea534271a29))
* refresh the roadmap (1.9 to 2.0) ([#157](https://github.com/phmatray/sixfold/issues/157)) ([5b9290a](https://github.com/phmatray/sixfold/commit/5b9290a539a61a56bfb66c786567054c8d907c60))
* set design analysis and two expansions ([#127](https://github.com/phmatray/sixfold/issues/127)) ([349f50c](https://github.com/phmatray/sixfold/commit/349f50cb08cf419a17e2211b7fd18eba3e595072))

## [1.8.0](https://github.com/phmatray/sixfold/compare/v1.7.0...v1.8.0) (2026-10-26)


### Added

* a final victory sequence and staged credits ([#67](https://github.com/phmatray/sixfold/issues/67)) ([#93](https://github.com/phmatray/sixfold/issues/93)) ([21e59cc](https://github.com/phmatray/sixfold/commit/21e59cc0fb6bc131cccbeb099151bf89e1322f49))
* **duel:** juice — hit-stop, damage stamps, prize flight and feedback sounds ([#61](https://github.com/phmatray/sixfold/issues/61)) ([#92](https://github.com/phmatray/sixfold/issues/92)) ([a117dcc](https://github.com/phmatray/sixfold/commit/a117dcc161b76ca2c75f6b6843cf88ea6c196c0f))


### Fixed

* 1.8 design audit — duel juice, finale and credits ([#99](https://github.com/phmatray/sixfold/issues/99)) ([be715de](https://github.com/phmatray/sixfold/commit/be715de1743df5b52765c2a28a896a84b8181d75))

## [1.7.0](https://github.com/phmatray/sixfold/compare/v1.6.0...v1.7.0) (2026-10-26)


### Added

* **cards:** a binder worth completing and better pack openings ([#68](https://github.com/phmatray/sixfold/issues/68)) ([#80](https://github.com/phmatray/sixfold/issues/80)) ([7584944](https://github.com/phmatray/sixfold/commit/758494462490df62b8fc3d7713e8fa30b18b9799))
* gamepad support ([#69](https://github.com/phmatray/sixfold/issues/69)) ([#86](https://github.com/phmatray/sixfold/issues/86)) ([932a5fb](https://github.com/phmatray/sixfold/commit/932a5fbb79ca6e4b3e6d6fd49f346dc8cf82c38e))
* **story:** Rook and the seventh face ([#64](https://github.com/phmatray/sixfold/issues/64)) ([#90](https://github.com/phmatray/sixfold/issues/90)) ([e92bd61](https://github.com/phmatray/sixfold/commit/e92bd61162b9d63bd2d0ad422ab899f8abee50ae))


### Fixed

* 1.7 design audit — Rook's story, binder and packs, gamepad prompts ([#97](https://github.com/phmatray/sixfold/issues/97)) ([7d20b72](https://github.com/phmatray/sixfold/commit/7d20b72ac95a6faa9f3700a4721faa0ab2fe2c26))

## [1.6.0](https://github.com/phmatray/sixfold/compare/v1.5.0...v1.6.0) (2026-10-26)


### Added

* **duel:** a redesigned duel screen ([#48](https://github.com/phmatray/sixfold/issues/48)) ([55f86ee](https://github.com/phmatray/sixfold/commit/55f86eecfba039b6ed5fee4d2327a9f6a37841bc))
* **title:** a studio splash and a living title screen ([#66](https://github.com/phmatray/sixfold/issues/66)) ([#82](https://github.com/phmatray/sixfold/issues/82)) ([c6626df](https://github.com/phmatray/sixfold/commit/c6626dfa7fe3c8c3e26907c6c26dd09cb7628b2d))
* **world:** cutscene scripts ([#63](https://github.com/phmatray/sixfold/issues/63)) ([#85](https://github.com/phmatray/sixfold/issues/85)) ([d714307](https://github.com/phmatray/sixfold/commit/d714307641a2b4e640c7c90eeed1d6f0dfa40f9e))


### Fixed

* 1.6 design audit and loose ends ([#55](https://github.com/phmatray/sixfold/issues/55)) ([#89](https://github.com/phmatray/sixfold/issues/89)) ([e79ec11](https://github.com/phmatray/sixfold/commit/e79ec11e810d0580cd307989275dad6233a8cb63))

## [1.5.0](https://github.com/phmatray/sixfold/compare/v1.4.0...v1.5.0) (2026-10-26)


### Added

* **audio:** a soundscape per region and music for rivals and bosses ([#71](https://github.com/phmatray/sixfold/issues/71)) ([#81](https://github.com/phmatray/sixfold/issues/81)) ([316f1ec](https://github.com/phmatray/sixfold/commit/316f1ec2253308db42c4348daee7ed9e92e911d7))
* stats and achievements ([#65](https://github.com/phmatray/sixfold/issues/65)) ([#79](https://github.com/phmatray/sixfold/issues/79)) ([6086ad9](https://github.com/phmatray/sixfold/commit/6086ad935508ae2284a00737c614e8645ae49e69))
* **world:** dialogue polish, current objective and clear unlocks ([#62](https://github.com/phmatray/sixfold/issues/62)) ([#78](https://github.com/phmatray/sixfold/issues/78)) ([d37b494](https://github.com/phmatray/sixfold/commit/d37b4940849447a22660d58fda623f98fad3acf6))


### Fixed

* **ui:** 1.5 design audit — dialogue, objective, records, audio settings ([#87](https://github.com/phmatray/sixfold/issues/87)) ([0577c48](https://github.com/phmatray/sixfold/commit/0577c486bcc95db1c19385d56b8a879b2f60c78c))

## [1.4.0](https://github.com/phmatray/sixfold/compare/v1.3.0...v1.4.0) (2026-10-26)


### Added

* play fully offline from a fresh install, with a loading screen ([#57](https://github.com/phmatray/sixfold/issues/57)) ([#77](https://github.com/phmatray/sixfold/issues/77)) ([7c6acdc](https://github.com/phmatray/sixfold/commit/7c6acdc02808efe0eb8d4eef2339e585a2643fe0))
* **saves:** survive corruption and test every migration ([#58](https://github.com/phmatray/sixfold/issues/58)) ([#76](https://github.com/phmatray/sixfold/issues/76)) ([7fb140b](https://github.com/phmatray/sixfold/commit/7fb140bd7c06f7f87329df32b9c7f5e9765a6c79))
* **ui:** an in-game menu ([#56](https://github.com/phmatray/sixfold/issues/56)) ([#75](https://github.com/phmatray/sixfold/issues/75)) ([35190eb](https://github.com/phmatray/sixfold/commit/35190eb79f740ee0a2fe56870f8be003e6ca48ec))


### Fixed

* **ui:** 1.4 design audit — in-game menu, save recovery, loading ([#83](https://github.com/phmatray/sixfold/issues/83)) ([3ebda7c](https://github.com/phmatray/sixfold/commit/3ebda7ca20fa7535a527402748354c32d92750f4))


### Documentation

* roadmap 1.4 to 2.0 and a release every 3 PRs ([#73](https://github.com/phmatray/sixfold/issues/73)) ([a04270d](https://github.com/phmatray/sixfold/commit/a04270d5a8e87d94be29d5d88b410b846cbb5aa4))

## [1.3.0](https://github.com/phmatray/sixfold/compare/v1.2.0...v1.3.0) (2026-10-25)


### Added

* **balance:** first-turn rule, one retreat a turn, value budget and card pass ([#45](https://github.com/phmatray/sixfold/issues/45)) ([5762327](https://github.com/phmatray/sixfold/commit/5762327f263aa223f2a96fd7dd39743c3e790e8d))
* call creatures Hexons and evolution Awakening ([#38](https://github.com/phmatray/sixfold/issues/38)) ([12c5249](https://github.com/phmatray/sixfold/commit/12c5249be7f6bbe429a398ade8d6c33071697e31))
* **cards:** Hexon lore and redesigned illustrations ([#43](https://github.com/phmatray/sixfold/issues/43)) ([2e1fd50](https://github.com/phmatray/sixfold/commit/2e1fd501f3ba6d877dc11df8beee1bef08ee10c9))
* **content:** Ember and Storm ([#37](https://github.com/phmatray/sixfold/issues/37)) ([e51a373](https://github.com/phmatray/sixfold/commit/e51a373ad1feb9e792e60932184b60318e1aaaaa))
* **content:** Grove and Stone ([#53](https://github.com/phmatray/sixfold/issues/53)) ([08c51e4](https://github.com/phmatray/sixfold/commit/08c51e40d41c489b5b192ef091b58fdedb35d681))
* **content:** Tide and Dream ([#40](https://github.com/phmatray/sixfold/issues/40)) ([1b5d2e5](https://github.com/phmatray/sixfold/commit/1b5d2e55872f38d4ecf35c7e9ba7d3b52b7c634a))
* name the seven types after the faces of the world ([#52](https://github.com/phmatray/sixfold/issues/52)) ([ee092c2](https://github.com/phmatray/sixfold/commit/ee092c2e102d4f6e2b81c54f0e59e36259b2aad4))
* **packs:** designed boosters, slot odds, holo foil and pack opening ([#39](https://github.com/phmatray/sixfold/issues/39)) ([458c816](https://github.com/phmatray/sixfold/commit/458c81632ef723df6de5f604018554521b38c5ff))
* **world:** a lift you can ride, on a proper scaffold ([#51](https://github.com/phmatray/sixfold/issues/51)) ([a7d539d](https://github.com/phmatray/sixfold/commit/a7d539d177e4b31ccaba005351eab054bb35cc42))
* **world:** day and night, gates, world map and fast travel ([#34](https://github.com/phmatray/sixfold/issues/34)) ([fbdeb61](https://github.com/phmatray/sixfold/commit/fbdeb61abb438536786b3cf7f3edb183fcba783c))
* **world:** fireflies mark finds instead of a blinking light ([#49](https://github.com/phmatray/sixfold/issues/49)) ([1dd6bc9](https://github.com/phmatray/sixfold/commit/1dd6bc961a5b7dd368a62d00221c262a83b38584))
* **world:** glowing mushrooms light caves, never street lamps ([#42](https://github.com/phmatray/sixfold/issues/42)) ([c01c8c1](https://github.com/phmatray/sixfold/commit/c01c8c1594931b89f758fbb9b8c71f90c3de372a))
* **world:** grass clumps instead of crossed planes ([#50](https://github.com/phmatray/sixfold/issues/50)) ([290d9e8](https://github.com/phmatray/sixfold/commit/290d9e8f478a277c18401c1acaa49fc7c52a45bc))
* **world:** organic terrain instead of block cliffs ([#44](https://github.com/phmatray/sixfold/issues/44)) ([f7e64c3](https://github.com/phmatray/sixfold/commit/f7e64c387ea2d20b29fcf71052d1f795bfd3642d))
* **world:** painted-figurine hero, NPCs and rivals ([#46](https://github.com/phmatray/sixfold/issues/46)) ([759e3e4](https://github.com/phmatray/sixfold/commit/759e3e43e0268fddc06e62b8c1f6622f7ab54bf8))
* **world:** placement rules and checks ([#41](https://github.com/phmatray/sixfold/issues/41)) ([fa73a59](https://github.com/phmatray/sixfold/commit/fa73a59d124b0a63d94f8f886c6805e017fc1b54))


### Fixed

* **cards:** reinvent the Colorless Hexons ([#47](https://github.com/phmatray/sixfold/issues/47)) ([72d0f9b](https://github.com/phmatray/sixfold/commit/72d0f9b60306d9dcc88d4a4b36a789bdfc52e011))
* **cards:** show the whole illustration on full cards ([#36](https://github.com/phmatray/sixfold/issues/36)) ([353eb9e](https://github.com/phmatray/sixfold/commit/353eb9e63e6d9af5aa17c2956344cfb23af18a43))
* **world:** re-lay every map to the world rules ([#54](https://github.com/phmatray/sixfold/issues/54)) ([9a81e22](https://github.com/phmatray/sixfold/commit/9a81e22ed50019b2795af587e6e653bcd3cb6c0c))

## [1.2.0](https://github.com/phmatray/sixfold/compare/v1.1.0...v1.2.0) (2026-10-25)


### Added

* **content:** duelists, finds, quests and six houses ([#32](https://github.com/phmatray/sixfold/issues/32)) ([1dd51f9](https://github.com/phmatray/sixfold/commit/1dd51f9bef72c0c0b0ef71450d7df3ac34b62a9a))
* **engine:** facets, shops, route duelists and rival styles ([#28](https://github.com/phmatray/sixfold/issues/28)) ([be82f18](https://github.com/phmatray/sixfold/commit/be82f18e0d6e0a0bb1791973e84f5d1dc7f73985))
* **world:** line of sight, finds and houses ([#31](https://github.com/phmatray/sixfold/issues/31)) ([78c8b70](https://github.com/phmatray/sixfold/commit/78c8b70cf5428ef586f3f11d0fc747895d3e90d1))


### Fixed

* **ui:** 1.2 design audit — phone board fit, full inspector, interior camera, clinic look, French pass ([#33](https://github.com/phmatray/sixfold/issues/33)) ([8739fdc](https://github.com/phmatray/sixfold/commit/8739fdc9dff280872c79f158690a71df8ddf1b56))


### Changed

* **world:** split world.js into modules ([#29](https://github.com/phmatray/sixfold/issues/29)) ([3867cd3](https://github.com/phmatray/sixfold/commit/3867cd34cef50c4c3f075e47f18af6ac46a56c20))

## [1.1.0](https://github.com/phmatray/sixfold/compare/v1.0.0...v1.1.0) (2026-10-25)


### Added

* **cards:** a real card face with illustrations, attacks and foil ([#25](https://github.com/phmatray/sixfold/issues/25)) ([2ee8b9b](https://github.com/phmatray/sixfold/commit/2ee8b9b55e5c1bb7fcfc6abebd255c0f80805383))
* **cards:** painted illustrations for all 110 cards ([#26](https://github.com/phmatray/sixfold/issues/26)) ([7b2912a](https://github.com/phmatray/sixfold/commit/7b2912a5e5c8bd861e82a71d9be18c37947fe320))
* **i18n:** play in French or English ([#23](https://github.com/phmatray/sixfold/issues/23)) ([f96e214](https://github.com/phmatray/sixfold/commit/f96e2145620946653e2f5f30969f13d9a68a873a))
* **tutorial:** a guided first duel and a Continue button ([#24](https://github.com/phmatray/sixfold/issues/24)) ([b37986b](https://github.com/phmatray/sixfold/commit/b37986be690845f61511aed28ecc6b7c43d2cc98))


### Fixed

* **mobile:** no page zoom or text selection, tap to interact, calmer running ([#21](https://github.com/phmatray/sixfold/issues/21)) ([cccd47f](https://github.com/phmatray/sixfold/commit/cccd47f24091a3bfad6b1f950f0861ee76a37e8f))
* **ui:** 1.1 design audit — phone board fit, full hand, retreat lesson, atomic world cache ([#27](https://github.com/phmatray/sixfold/issues/27)) ([e3f52e1](https://github.com/phmatray/sixfold/commit/e3f52e1ff7f51df56a6887d0856e18e12096476c))

## [1.0.0](https://github.com/phmatray/sixfold/compare/v0.9.0...v1.0.0) (2026-10-24)


### Added

* final polish for the 1.0 release ([#18](https://github.com/phmatray/sixfold/issues/18)) ([2c7eac5](https://github.com/phmatray/sixfold/commit/2c7eac5afe9700f1a46ce878aa1cc78093bdb11d))

## [0.9.0](https://github.com/phmatray/sixfold/compare/v0.8.0...v0.9.0) (2026-10-24)


### Added

* **endgame:** credits, a post-game Gauntlet, daily duels, promo cards and a balance pass ([#16](https://github.com/phmatray/sixfold/issues/16)) ([55e95e1](https://github.com/phmatray/sixfold/commit/55e95e10bc39eeb23d7662092b0fb09e18465c68))

## [0.8.0](https://github.com/phmatray/sixfold/compare/v0.7.0...v0.8.0) (2026-10-24)


### Added

* **polish:** save slots, offline play, a Hard AI and an accessibility pass ([#14](https://github.com/phmatray/sixfold/issues/14)) ([f8285c2](https://github.com/phmatray/sixfold/commit/f8285c2c47f0961d5dfe1a8536ccc375549b2ce5))

## [0.7.0](https://github.com/phmatray/sixfold/compare/v0.6.0...v0.7.0) (2026-10-24)


### Added

* **world:** open four themed areas around the meadow with side quests ([#12](https://github.com/phmatray/sixfold/issues/12)) ([850d5e8](https://github.com/phmatray/sixfold/commit/850d5e8eb7b995e063931f905bb493b35a2527a6))

## [0.6.0](https://github.com/phmatray/sixfold/compare/v0.5.0...v0.6.0) (2026-10-24)


### Added

* **campaign:** duel six rivals and the Hex Warden from the world for seals and packs ([#10](https://github.com/phmatray/sixfold/issues/10)) ([b9bc313](https://github.com/phmatray/sixfold/commit/b9bc313a847285e406a953cf306d137ca59a12dd))

## [0.5.0](https://github.com/phmatray/sixfold/compare/v0.4.0...v0.5.0) (2026-10-24)


### Added

* **audio:** add original synthesised music and sound effects ([#8](https://github.com/phmatray/sixfold/issues/8)) ([cbaeee1](https://github.com/phmatray/sixfold/commit/cbaeee14f0e8d03fb898972e02e584055f07d306))

## [0.4.0](https://github.com/phmatray/sixfold/compare/v0.3.0...v0.4.0) (2026-10-24)


### Added

* **cards:** grow the set to 103 original cards with four new decks and a starter ([#6](https://github.com/phmatray/sixfold/issues/6)) ([17c4313](https://github.com/phmatray/sixfold/commit/17c43130d667db61c3384727fc920157f5e028e2))

## [0.3.0](https://github.com/phmatray/sixfold/compare/v0.2.0...v0.3.0) (2026-10-24)


### Added

* collect cards, open booster packs and build your own decks ([#4](https://github.com/phmatray/sixfold/issues/4)) ([ac39bf9](https://github.com/phmatray/sixfold/commit/ac39bf99319a8273e516349f9e48ae1621f617bc))

## [0.2.0](https://github.com/phmatray/sixfold/compare/v0.1.0...v0.2.0) (2026-10-24)


### Added

* **world:** explore a 3D overworld with an enterable duel hall, NPCs and running shoes ([#2](https://github.com/phmatray/sixfold/issues/2)) ([b7782af](https://github.com/phmatray/sixfold/commit/b7782afd0edc888b570aa906c03966218fb5c99d))

## [0.1.0](https://github.com/phmatray/sixfold/releases/tag/v0.1.0) (2026-10-24)

### Added

- Rules engine in pure Rust: setup and mulligans, turn structure, energy, retreat, special
  conditions, damage with weakness and resistance, evolution, knock-outs, prizes and sudden death,
  trainers, powers and the effect framework, deck validation. Every rule of `docs/RULES.md` is
  covered by a named unit test (241 tests).
- An original card set and two balanced prebuilt decks.
- An AI opponent (Easy and Normal).
- A Leptos/WebAssembly match UI: board, hand, interactive turn, conditions and prizes, coin flips,
  battle log, card inspector, animations; desktop and phone layouts.
