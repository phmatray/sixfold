# Whole-world playtest, summary (#361)

Reads [`world-new-save.md`](world-new-save.md) (142 rows) and [`world-advanced-save.md`](world-advanced-save.md)
(81 rows) together: 223 rows. Part of #124.

How the rows were grouped:

- A **shared spot** is two or more personas hesitating (confusion, wrong turn, backtrack or pause) on one map within
  3 tiles; neighbouring rows chain. A delight is not a hesitation and never makes a spot.
- A persona is one of the five passes: novice, observer, explorer, rusher, returning. Both logs' observers are one.
- A row is named `new:<line>` or `adv:<line>`, its line number in that log.
- Rows marked on the world map or the journal sit on whatever tile the hero stood on, so a shared spot can hold two
  causes; each names its own issue.

## Shared spots

| map | tile | personas | what they did | fix issue | rows |
|---|---|---|---|---|---|
| overworld | (23,12)–(25,15) | observer, returning | The observer stopped dead behind the lamp post west of the shop and its glow hid the hero. The returning player read a Next line that says nothing about the field items and went to the chart for gate marks. | #475 (the walk), #478 (the marks) | new:60, adv:174 |
| overworld | (25,25)–(28,29) | novice, observer, returning, rusher | The novice did not know which thing the waymark is, and read the Next line split into columns. The observer read Tobin's "waited all morning" at dusk. The rusher was stopped by Tobin (the intended challenge). The returning player could not read the boot and ship marks. | #475 (clue, Tobin's line), #478 (marks); the columns are #480 | new:26, new:31, new:62, adv:146, adv:175 |
| hushlane | (2,9)–(2,11) | returning, rusher | The rusher could not find the way down from the shrine ledge. The returning player walked toward the boot mark into a dead end below it. | #476 | adv:149, adv:177 |
| hushlane | (13,8)–(14,9) | observer, rusher | The observer saw no name banner, could not read the chart's icon and was challenged by Iver twice. The rusher could not see how the outer lands join, then gave up looking for the ford the sign puts to the west. | #476 (ford sign), #478 (icon). Justified: the banner shows on arrival and fades; a duelist in sight challenges until duelled; unvisited lands stay uncharted by design | new:70, new:71, new:84, adv:107, adv:148 |
| square | (29,19) | returning, rusher | Both walked into the bench and sat down without meaning to. | #477 | adv:147, adv:176 |

The fix issues are #475, #476, #477 and #478 (the last is the chart's legend, a screen shared by every map and no map's data), each a sub-issue of #124 and a blocker of the audit (#362).

Filed from single hesitations, as ordinary issues: #479 (E on a talk's last line reopens it, reproduced on
`61232f1`), #480 (the journal's Next line in columns), #481 ("Look at crawl out under the hedge") and #482 (Lou's left
and right). Already open before this summary: #461 (the chart's rings and icons), #472 with PR #473 (the sealed
Gullhaven jetty).

## Single hesitations

Every row outside a shared spot, delights included, in log order.

| persona | map | tile | verdict | row |
|---|---|---|---|---|
| novice | overworld | (30,15) | justified: a delight, not a hesitation | new:27 |
| novice | overworld | (38,26) | filed as #475 | new:28 |
| novice | square | (26,0) | justified: the novice saw that another area had begun and turned back on their own; the duel-table clue is #475 | new:29 |
| novice | overworld | (25,27) | justified: a delight, not a hesitation | new:30 |
| novice | woodland | (52,12) | justified: a delight, not a hesitation | new:32 |
| novice | woodland | (46,9) | justified: a delight, not a hesitation | new:33 |
| novice | rootholm | (29,5) | justified: a delight, not a hesitation | new:34 |
| novice | elder_ring | (21,19) | filed as #481 | new:35 |
| novice | elder_ring | (25,15) | justified: a delight, not a hesitation | new:36 |
| novice | elder_ring | (23,16) | justified: a delight, not a hesitation | new:37 |
| novice | elder_ring | (23,16) | justified: a delight, not a hesitation | new:38 |
| novice | elder_ring | (22,17) | justified: the novice found the answer at the crossroads signpost 66 in-game minutes later (row new:42) | new:39 |
| novice | elder_ring | (22,17) | justified: a delight, not a hesitation | new:40 |
| novice | overworld | (30,15) | justified: a delight, not a hesitation | new:41 |
| novice | overworld | (28,17) | justified: a delight, not a hesitation | new:42 |
| observer | overworld | (25,13) | justified: a delight, not a hesitation | new:59 |
| observer | overworld | (25,15) | justified: a delight, not a hesitation | new:61 |
| observer | square | (26,0) | justified: a delight, not a hesitation | new:63 |
| observer | square | (28,20) | justified: a delight, not a hesitation | new:64 |
| observer | square | (34,20) | justified: the cart is dressing with no action; nothing is gated on it | new:65 |
| observer | square | (41,11) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:66 |
| observer | square | (26,15) | justified: dusk turns to night gradually; the HUD icon is the cue | new:67 |
| observer | square | (26,27) | justified: a delight, not a hesitation | new:68 |
| observer | square | (26,34) | justified: a delight, not a hesitation | new:69 |
| observer | hushlane | (14,8) | justified: a delight, not a hesitation | new:72 |
| observer | hushlane | (10,15) | justified: a delight, not a hesitation | new:73 |
| observer | hushlane | (10,15) | justified: a glowing plant with no prompt is decoration, as every unprompted prop is | new:74 |
| observer | hushlane | (14,14) | justified: a delight, not a hesitation | new:75 |
| observer | hushlane | (12,24) | justified: a delight, not a hesitation | new:76 |
| observer | lanternmere | (14,12) | justified: a delight, not a hesitation | new:77 |
| observer | lanternmere | (14,12) | filed as #478 | new:78 |
| observer | lanternmere | (6,9) | justified: a delight, not a hesitation | new:79 |
| observer | lanternmere | (18,8) | justified: a waymark shows its prompt when faced, and explains itself then (row adv:230) | new:80 |
| observer | lanternmere | (24,14) | justified: a delight, not a hesitation | new:81 |
| observer | lanternmere | (24,14) | justified: a delight, not a hesitation | new:82 |
| observer | lanternmere | (46,9) | justified: the road's end at the water, one persona, after its own tour | new:83 |
| observer | seaside | (13,16) | justified: a delight, not a hesitation | new:85 |
| observer | seaside | (10,8) | justified: a delight, not a hesitation | new:86 |
| observer | seaside | (25,3) | justified: a delight, not a hesitation | new:87 |
| observer | seaside | (36,14) | justified: walk-in sitting is intended (#345); one persona at this bench | new:88 |
| observer | seaside | (44,1) | justified: a delight, not a hesitation | new:89 |
| observer | seaside | (44,1) | justified: the bubble closes with the talk; a passing overlap | new:90 |
| observer | overworld | (51,22) | justified: the board's edge seen from one spot at the map's rim; one persona | new:91 |
| observer | overworld | (0,21) | justified: the board's edge seen from one spot at the map's rim; one persona | new:92 |
| observer | woodland | (52,12) | justified: a delight, not a hesitation | new:93 |
| observer | woodland | (37,6) | justified: a delight, not a hesitation | new:94 |
| observer | woodland | (31,1) | justified: a delight, not a hesitation | new:95 |
| observer | quarry | (13,43) | justified: a delight, not a hesitation | new:96 |
| observer | quarry | (13,43) | justified: the banner was read; one persona, and the same observer read it easily elsewhere (row new:117) | new:97 |
| observer | quarry | (13,34) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:98 |
| observer | quarry | (13,26) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:99 |
| observer | cinderwick | (25,23) | filed as #461 (the chart's rings and icons over names) | new:100 |
| observer | cinderwick | (25,15) | justified: a delight, not a hesitation | new:101 |
| observer | cinderwick | (23,14) | justified: a delight, not a hesitation | new:102 |
| observer | cinderwick | (23,14) | justified: people keep daily routines; she is elsewhere at night | new:103 |
| observer | cinderwick | (35,21) | justified: a delight, not a hesitation | new:104 |
| observer | cinderwick | (35,21) | justified: the pond's edge as drawn; one persona | new:105 |
| observer | cinderwick | (30,17) | justified: walk-in sitting is intended (#345); one persona at this bench | new:106 |
| observer | cinderwick | (20,20) | justified: a delight, not a hesitation | new:107 |
| observer | cinderwick | (19,18) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:108 |
| observer | quarry | (15,12) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:109 |
| observer | quarry | (14,34) | justified: a duelist in sight challenges until duelled, by design | new:110 |
| observer | seaside | (16,10) | justified: a delight, not a hesitation | new:111 |
| observer | seaside | (39,5) | justified: a delight, not a hesitation | new:112 |
| observer | seaside | (43,19) | justified: the see-through cutaway that keeps the hero visible is intended (#337); the patch of light in it is #462 | new:113 |
| observer | woodland | (38,11) | justified: a delight, not a hesitation | new:114 |
| observer | woodland | (33,20) | justified: a delight, not a hesitation | new:115 |
| observer | woodland | (52,13) | justified: a delight, not a hesitation | new:116 |
| observer | square | (26,10) | justified: a delight, not a hesitation | new:117 |
| observer | square | (26,15) | justified: a delight, not a hesitation | new:118 |
| observer | hushlane | (12,15) | justified: a delight, not a hesitation | new:119 |
| observer | lanternmere | (14,12) | justified: a delight, not a hesitation | new:120 |
| observer | lanternmere | (27,9) | justified: a delight, not a hesitation | new:121 |
| observer | lanternmere | (27,9) | justified: a delight, not a hesitation | new:122 |
| observer | lanternmere | (23,12) | justified: a delight, not a hesitation | new:123 |
| observer | lanternmere | (24,22) | justified: a delight, not a hesitation | new:124 |
| observer | moonwell | (18,9) | justified: a delight, not a hesitation | new:125 |
| observer | moonwell | (18,9) | justified: a hedge in front covers the hero's legs only; the hero stays readable | new:126 |
| observer | moonwell | (18,9) | justified: one persona at the frame's edge; the panned chart's centring is #461 | new:127 |
| observer | seaside | (49,11) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:139 |
| observer | gullhaven | (0,9) | justified: a delight, not a hesitation | new:140 |
| observer | gullhaven | (5,9) | justified: a delight, not a hesitation | new:141 |
| observer | gullhaven | (11,9) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:142 |
| observer | gullhaven | (17,9) | justified: the see-through cutaway that keeps the hero visible is intended (#337); the patch of light in it is #462 | new:143 |
| observer | gullhaven | (20,5) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:144 |
| observer | gullhaven | (20,5) | justified: a delight, not a hesitation | new:145 |
| observer | gullhaven | (26,5) | justified: the seller stands behind the awning; the bubble carries the line | new:146 |
| observer | gullhaven | (32,9) | justified: a waymark shows its prompt when faced (row adv:230) | new:147 |
| observer | gullhaven | (43,9) | justified: a delight, not a hesitation | new:148 |
| observer | gullhaven | (43,9) | justified: cliff stairs are backdrop; nothing is gated on them | new:149 |
| observer | gullhaven | (40,13) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:150 |
| observer | gullhaven | (40,13) | justified: a delight, not a hesitation | new:151 |
| observer | gullhaven | (40,13) | justified: a delight, not a hesitation | new:152 |
| observer | gullhaven | (42,19) | justified: a net rack is pier dressing; the check's reachability rule passes, so nothing is sealed by it | new:153 |
| observer | gullhaven | (43,21) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:154 |
| observer | gullhaven | (43,21) | justified: the post and rack close the pier's end by design of the dressing; check-maps reports no unreachable find | new:155 |
| observer | gullhaven | (42,7) | justified: a delight, not a hesitation | new:156 |
| observer | gullhaven | (19,8) | justified: a delight, not a hesitation | new:157 |
| observer | gullhaven | (19,8) | justified: stalls keep their goods out; shop hours are in the game's routines | new:158 |
| observer | woodland | (15,10) | justified: a delight, not a hesitation | new:159 |
| observer | woodland | (15,10) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:160 |
| observer | woodland | (7,10) | justified: a delight, not a hesitation | new:161 |
| observer | woodland | (7,10) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:162 |
| observer | rootholm | (51,11) | justified: a delight, not a hesitation | new:163 |
| observer | rootholm | (51,11) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:164 |
| observer | rootholm | (39,11) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:165 |
| observer | rootholm | (39,10) | justified: a delight, not a hesitation | new:166 |
| observer | rootholm | (40,3) | justified: the fallen trunk is the edge of town; the way on is the gap at (27,0) (row new:170) | new:167 |
| observer | rootholm | (40,3) | justified: a bench on a ledge is scenery; one persona | new:168 |
| observer | rootholm | (29,12) | justified: a delight, not a hesitation | new:169 |
| observer | rootholm | (27,0) | justified: a delight, not a hesitation | new:170 |
| observer | rootholm | (25,12) | justified: a curiosity the persona chose to wonder about (Lens of Curiosity), nothing blocked | new:171 |
| observer | rootholm | (25,12) | justified: the see-through cutaway that keeps the hero visible is intended (#337); the patch of light in it is #462 | new:172 |
| observer | rootholm | (25,19) | justified: the see-through cutaway that keeps the hero visible is intended (#337); the patch of light in it is #462 | new:173 |
| observer | rootholm | (28,31) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:174 |
| observer | rootholm | (23,31) | justified: the see-through cutaway that keeps the hero visible is intended (#337); the patch of light in it is #462 | new:175 |
| observer | rootholm | (13,31) | justified: a delight, not a hesitation | new:176 |
| observer | rootholm | (13,31) | justified: the next marks show they are beehives, read up close (row new:178) | new:177 |
| observer | rootholm | (10,31) | justified: a delight, not a hesitation | new:178 |
| observer | rootholm | (10,31) | justified: a delight, not a hesitation | new:179 |
| observer | rootholm | (10,31) | justified: Escape first finishes the typing line, a second press closes; not reproduced as stuck | new:180 |
| observer | rootholm | (10,31) | filed as #479 | new:181 |
| observer | rootholm | (18,19) | justified: the walkway is reached from another side; a secret is meant to be found (Lens of the Puzzle) | new:182 |
| observer | rootholm | (18,19) | justified: a delight, not a hesitation | new:183 |
| observer | downs | (54,16) | justified: the post is a sound clue; the run was watched on screenshots, without audio | new:184 |
| observer | stormwatch | (25,0) | justified: a delight, not a hesitation | new:185 |
| observer | stormwatch | (25,0) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:186 |
| observer | stormwatch | (25,13) | justified: a delight, not a hesitation | new:187 |
| observer | stormwatch | (25,25) | justified: named by the same persona three tiles on (row new:191) | new:188 |
| observer | stormwatch | (25,29) | justified: a moored boat is scenery here; Bo sails from the beach | new:189 |
| observer | stormwatch | (25,29) | justified: scenery, nothing to act on; one persona could not name it at this size and light | new:190 |
| observer | stormwatch | (26,28) | justified: a delight, not a hesitation | new:191 |
| observer | stormwatch | (38,11) | justified: a delight, not a hesitation | new:192 |
| observer | stormwatch | (37,7) | justified: a delight, not a hesitation | new:193 |
| observer | stormwatch | (24,27) | justified: a delight, not a hesitation | new:194 |
| explorer | woodland | (55,9) | justified: a delight, not a hesitation | adv:49 |
| explorer | woodland | (54,7) | justified: mushrooms and flowers are solid props by design and the way back stays open; one persona | adv:50 |
| explorer | woodland | (26,8) | justified: the planks at (25,8) and (26,8) are dressing; the prompt that runs the plank out is at (28,10), on the stream edge two columns and two rows from where the persona stood; one persona | adv:51 |
| rusher | stormwatch | (32,29) | justified: Stormwatch's boat is run by Bo on the beach, whom the same persona found (row adv:101) | adv:100 |
| rusher | gullhaven | (31,25) | justified: a delight, not a hesitation | adv:101 |
| rusher | gullhaven | (35,25) | filed as #482 | adv:102 |
| rusher | gullhaven | (35,25) | filed as #472 (PR #473) | adv:103 |
| rusher | bellflats | (29,26) | justified: the tide closes the causeway by design and the sign says until 8; the persona slept and crossed | adv:104 |
| rusher | inn_tide | (5,5) | justified: a delight, not a hesitation | adv:105 |
| rusher | hushlane | (9,3) | filed as #476 | adv:106 |
| rusher | woodland | (38,11) | justified: an artefact of the run's leg counter; no map or message claims a land border there | adv:108 |
| rusher | bastion | (21,31) | justified: a delight, not a hesitation | adv:109 |
| rusher | undermine | (2,7) | justified: the run's action budget, not a hesitation at the spot | adv:110 |
| rusher | hushlane | (0,30) | justified: a delight, not a hesitation | adv:111 |
| rusher | bellflats | (30,29) | justified: an artefact of the run's leg counter; no map or message claims a land border there | adv:112 |
| rusher | gullhaven | (35,25) | filed as #472 (PR #473) | adv:113 |
| rusher | gullhaven | (35,25) | filed as #472 (PR #473) | adv:114 |
| rusher | downs | (31,12) | justified: an artefact of the run's leg counter; no map or message claims a land border there | adv:115 |
| rusher | hushlane | (7,30) | justified: a delight, not a hesitation | adv:121 |
| rusher | rootholm | (1,8) | justified: the path's end is scenery on the town's rim; the ring's roads are on the chart | adv:150 |
| rusher | rootholm | (43,23) | justified: the boots open marked fords only; the signpost across the stream belongs to the stepping stones at the south | adv:151 |
| rusher | rootholm | (36,29) | justified: a delight, not a hesitation | adv:152 |
| returning | hushlane | (11,19) | justified: the boots open marked fords only, and the same persona found the stepping stones next (row adv:179); the ford's signing is #476 | adv:178 |
| returning | hushlane | (7,30) | justified: a delight, not a hesitation | adv:179 |
| returning | rootholm | (51,29) | justified: a delight, not a hesitation | adv:180 |
| observer | cinderwick | (25,30) | justified: a delight, not a hesitation | adv:198 |
| observer | cinderwick | (22,30) | justified: a signpost is read by facing it (its prompt), not by standing on it | adv:199 |
| observer | cinderwick | (22,30) | justified: scenery, nothing to act on; one persona could not name it at this size and light | adv:200 |
| observer | cinderwick | (22,23) | justified: a delight, not a hesitation | adv:201 |
| observer | cinderwick | (22,23) | justified: a night market with its keepers gone home, by routine | adv:202 |
| observer | cinderwick | (22,15) | justified: a delight, not a hesitation | adv:203 |
| observer | cinderwick | (19,12) | justified: scenery, nothing to act on; one persona could not name it at this size and light | adv:204 |
| observer | cinderwick | (20,12) | justified: a delight, not a hesitation | adv:205 |
| observer | cinderwick | (20,12) | justified: duel jargon; an advanced save has duelled with it, and the rulebook defines it | adv:206 |
| observer | cinderwick | (10,12) | justified: a delight, not a hesitation | adv:207 |
| observer | stormwatch | (25,8) | filed as #461 (the chart's rings and icons over names) | adv:208 |
| observer | stormwatch | (25,1) | justified: a delight, not a hesitation | adv:209 |
| observer | stormwatch | (25,1) | justified: a signpost is read by facing it (its prompt), not by standing on it | adv:210 |
| observer | downs | (54,25) | justified: a delight, not a hesitation | adv:211 |
| observer | stormwatch | (24,14) | justified: a waymark shows its prompt when faced (row adv:230) | adv:212 |
| observer | stormwatch | (24,14) | justified: scenery, nothing to act on; one persona could not name it at this size and light | adv:213 |
| observer | stormwatch | (27,21) | justified: a bush is a solid prop by design; one persona, one step round | adv:214 |
| observer | stormwatch | (33,20) | justified: a delight, not a hesitation | adv:215 |
| observer | stormwatch | (33,20) | justified: scenery, nothing to act on; one persona could not name it at this size and light | adv:216 |
| observer | stormwatch | (32,20) | justified: a delight, not a hesitation | adv:217 |
| observer | gullhaven | (2,9) | justified: the panel has a "Not now" button and Escape; the persona missed it | adv:218 |
| observer | gullhaven | (2,9) | justified: a delight, not a hesitation | adv:219 |
| observer | gullhaven | (2,9) | justified: the see-through cutaway that keeps the hero visible is intended (#337); the patch of light in it is #462 | adv:220 |
| observer | gullhaven | (2,9) | justified: a delight, not a hesitation | adv:221 |
| observer | gullhaven | (11,9) | justified: a delight, not a hesitation | adv:222 |
| observer | gullhaven | (20,9) | justified: walk-in sitting is intended (#345); one persona at this bench | adv:223 |
| observer | gullhaven | (20,9) | justified: a delight, not a hesitation | adv:224 |
| observer | gullhaven | (27,9) | justified: a delight, not a hesitation | adv:225 |
| observer | gullhaven | (27,9) | justified: the Bellflats sign gives both halves, "Low water 8 to 6" and "High water 6 to 8", and the HUD shows the clock | adv:226 |
| observer | gullhaven | (27,9) | justified: people keep daily routines; the waymark explains itself when faced (row adv:230) | adv:227 |
| observer | lanternmere | (15,2) | justified: a delight, not a hesitation | adv:228 |
| observer | lanternmere | (17,7) | justified: a delight, not a hesitation | adv:229 |
| observer | lanternmere | (17,7) | justified: a delight, not a hesitation | adv:230 |
| observer | lanternmere | (13,7) | justified: a delight, not a hesitation | adv:231 |
| observer | lanternmere | (13,7) | justified: the game's own word for its creatures, taught from the first duel; the persona was dropped into an advanced save | adv:232 |
| observer | rootholm | (39,11) | filed as #461 (the panned chart's centring) | adv:233 |
| observer | rootholm | (39,11) | filed as #478 | adv:234 |
| observer | rootholm | (39,11) | justified: a delight, not a hesitation | adv:235 |
| observer | rootholm | (39,10) | justified: a lamp post is a solid prop; one step round it | adv:236 |
| observer | rootholm | (38,6) | justified: the great root is a landmark prop, not an exit; no way is gated there | adv:237 |
| observer | rootholm | (34,9) | justified: a delight, not a hesitation | adv:238 |
| observer | rootholm | (34,9) | justified: the board's owl walkway is town gossip; the arch is a landmark prop, not an exit | adv:239 |
| observer | anvilstead | (25,33) | justified: a delight, not a hesitation | adv:240 |
| observer | anvilstead | (19,30) | justified: flower beds are solid by design; the way round is open | adv:241 |
| observer | anvilstead | (18,27) | justified: the see-through cutaway that keeps the hero visible is intended (#337); the patch of light in it is #462 | adv:242 |
| observer | anvilstead | (18,27) | justified: a delight, not a hesitation | adv:243 |
| observer | anvilstead | (18,27) | justified: the chart pins the hero by map; one persona, at the frame's edge (centring is #461) | adv:244 |

## Phone night

`PW_PORT=4471 node perf-night-world.mjs` in `e2e/`, visible Chrome, 390 x 844, CPU slowed 4x, 22:00, against a release
build of `61232f1` (the branch's commit then held no other change). Exit code 0. One-minute load average was 1.9 at the
start and 4.2 at the end of the run.

```
map          | rAF p50 | rAF p95 | busy p50 | busy p95 | calls | lights | verdict
downs        | 16.7 ms | 17.5 ms | 7.9 ms | 8.7 ms | 199 | 2 | ok  (graphics high)
rootholm     | 16.7 ms | 17.6 ms | 12.6 ms | 13.6 ms | 285 | 3 | ok  (graphics high)
square       | 16.7 ms | 17.5 ms | 9.3 ms | 9.6 ms | 172 | 3 | ok  (graphics high)
gullhaven    | 16.7 ms | 17.6 ms | 9.2 ms | 9.7 ms | 168 | 3 | ok  (graphics high)
cinderwick   | 16.7 ms | 17.5 ms | 9.5 ms | 9.6 ms | 262 | 2 | ok  (graphics high)
lanternmere  | 16.7 ms | 17.5 ms | 10.9 ms | 11.8 ms | 197 | 3 | ok  (graphics high)

budget 16.7 ms busy p95 · lights <= 6 · 0 of 6 maps over
```

No map is over budget, so no perf fix is filed.
