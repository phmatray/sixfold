# World playtest, advanced save

The advanced-save passes of the whole-world five-pass playtest (#360, docs/LEVEL_DESIGN.md §9): the explorer,
the rusher, the returning player and the observer's night walk. The new-save passes are in
`world-new-save.md`. Nothing is fixed here; #361 reads both logs and files the fixes.

- **Build:** `8fa6092` (version 1.13.0), release build for the personas, debug build of the same commit for the overlays.
- **Save:** `meta/tests/fixtures/saves/v1.14.0-world.txt`, imported through Settings → Import for each persona
  ("Ada", 4 of 6 seals, the four field items).
- **Testers:** fresh-context agents driving a 960 × 600 Chromium with keys and pointer, seeing screenshots only:
  no map files, docs or `?debug`.
- **Minute** is wall-clock minutes of agent play (screenshot turns included), not a human's pace. The game clock
  at the row is in the note.
- **ld:** POIs, map links, visibility and circulation counts from `el.sixfoldDebug(...)` at the row's tile and
  hour in the debug build, then what the overlay shows there. The counts are per map; the line is per tile.

## Explorer

**Brief:** "Pick two regions. Find every side place and secret you can, from what the places show you."

**Regions:** the hub (Sixfold Meadow) and the Deepgrove (Fernhollow Trail).

**Route:** meadow plaza, windmill pond, the lane behind the shop, the west road, a mushroom grove, Fernhollow
Trail, the ranger house, the beehive garden, the stream and new bridge, the campfire camp, the old-road planks.
Rootholm and the Elder Ring were not reached.

**Time played:** about 10.5 minutes, about 80 actions. It stopped on its action budget (70, overrun), well short
of the 90 minutes the card allows.

**Secrets:** no secret was collected: no screen showed one, and the save already holds more than half of each
map's finds (every one on the meadow and Fernhollow, so the reed bed's was already taken). Every side place it found, with the clue it read:

| place or find | clue read | result |
|---|---|---|
| windmill (meadow) | lit door, dark shape behind it | no prompt |
| lane behind the shop | grass running behind the building | dead ends |
| Pip (meadow) | none, walked into him | a line of talk |
| fairy-ring grove (Fernhollow) | glowing mushrooms by a big red-banded tree | a side place, nothing to take |
| ranger house | lit windows and a door off the trail | interior, two rangers |
| the book "Round the Ring" | none, pressed E at a shelf | names Rootholm and the Elder Ring |
| heron lookout | its sign board | text only, no herons seen |
| old road sign | a board by a glowing mushroom | a lead to a new bridge and a plank |
| reed bed | cattails and the sign's "past the reed bed" | "Nothing else here." (already taken in the save) |
| old-road planks | the old road sign | found, no prompt, E did nothing |
| campfire camp | firelight seen from the bridge | a camper, not spoken to |

| persona | map | tile (x,z) | minute | kind | note |
|---|---|---|---|---|---|
| explorer | woodland | 55,9 | 4.7 | delight | Glowing blue mushrooms off the north side of the west road made me leave the path to look; a huge tree with a red band stands next to them. (clock 00:48) ld: pois 10 · links 3 · visibility 3 · circulation 37; sign 56,9 (major) and the landmark tree box; atlas roads label along the path. |
| explorer | woodland | 54,7 | 6.6 | confusion | Got boxed in among the glowing mushrooms and red flowers: down, left and right all did nothing for a while. They look walk-through but block. (clock 02:33) ld: pois 10 · links 3 · visibility 3 · circulation 37; sign 56,9 (major) south-east, landmark tree box west; the mushrooms and flowers have no mark. |
| explorer | woodland | 26,8 | 10.7 | confusion | The sign said the rangers keep a plank on the far bank. I found the planks lying flat by a stump, but no prompt on or beside them and E did nothing, so I could not tell if it was a find, a shortcut or scenery. (clock 05:53) ld: pois 10 · links 3 · visibility 3 · circulation 37; the planks carry no POI label; "3 ways" forks and a dead end 3 beside them. |

Also reported without a row: rocks and bushes snag movement, windmill sails and tree canopies hide the hero,
small things are hard to read at night, orange leaf clumps look like pickups, and pressing E again restarts Pip's line.

## Rusher

**Brief:** "Cross the ring of regions both ways as fast as you can."

**Route:** meadow → square → Hushwillow Lane (looked west for the way on) → meadow → Fernhollow → Rootholm (looked
north and north-west) → meadow → Rootholm, then the two crossings below.

**Ring times:** the full ring was not crossed. It crossed the three lands it could reach, both ways, on foot:

| crossing | places | minutes played | time |
|---|---|---|---|
| anticlockwise | Rootholm → stepping stones → Hushwillow Lane → Lanternmere → Bellflats → Gullhaven | 12.0 to 19.4 | 7.4 min (about 2 of them leaving Rootholm) |
| clockwise (back) | Gullhaven → Bellflats → Lanternmere → Hushwillow Lane → stepping stones → Rootholm | 21.2 to 25.1 | 3.9 min |

The Stonebacks, Emberlands and Galewold read "Uncharted" on the world map and it found no way into them. It did
not try the meadow's north road. (Worker's check, not the persona's: `web/world/atlas.json` puts no condition on
the meadow → quarry → Cinderwick → downs road, so "Uncharted" there means unvisited, not closed. The Stonebacks are reached from the quarry through the Undermine,
which needs the kiln lantern the save holds.)

**Time played:** 25.3 minutes, about 160 actions, in two runs: it stopped at its first budget with neither
crossing done, and was resumed with a higher one and no other instruction.

| persona | map | tile (x,z) | minute | kind | note |
|---|---|---|---|---|---|
| rusher | overworld | 25,27 | 0.9 | pause | A trainer named Tobin stopped me as I rushed past; I expected to just walk by. (clock 22:34) ld: pois 14 · links 6 · visibility 8 · circulation 27; the capture caught Tobin's challenge at this tile: four forks ("3 ways", "4 ways") round it, no POI beside the hero. |
| rusher | square | 29,19 | 1.7 | confusion | I ran into a bench and ended up sitting on it while holding the down arrow; I expected to be blocked or to pass it. (clock 23:06) ld: pois 12 · links 6 · visibility 6 · circulation 43; the fountain (landmark) in view; no mark on the bench. |
| rusher | hushlane | 13,9 | 2.1 | pause | World map shows four Uncharted outer lands with no paths drawn to them; I cannot tell how a ring round the middle land could be walked. (clock 23:20) ld: pois 9 · links 3 · visibility 3 · circulation 31; 3.8 s without a discovery on the north line; a "3 ways" fork west, sign (major) north. |
| rusher | hushlane | 2,9 | 3.3 | confusion | On the little raised ledge with the pink tree I could not find how to get down again; the stairs are hard to hit and the edges block me. (clock 00:31) ld: pois 9 · links 3 · visibility 3 · circulation 31; the wishing tree (landmark) box beside the hero; no exit or link on the ledge. |
| rusher | rootholm | 1,8 | 7.4 | wrong turn | Followed the Rootholm path north looking for the way on round the ring (north-west land); it ends in trees or a blank root arch. (clock 04:09) ld: pois 13 · links 6 · visibility 7 · circulation 24; inn_grove door warp east, a landmark box south-west; no link mark at the path's north end. |
| rusher | rootholm | 43,23 | 13.3 | confusion | I have the Wading Boots and can see a signpost just across the stream, but walking into the water only stops me and no prompt appears. (clock 08:47) ld: pois 13 · links 6 · visibility 7 · circulation 24; sign 46,27 (major) across the stream; no ford or link marked on this water. |
| rusher | rootholm | 36,29 | 25.3 | delight | Back over the stepping stones into Rootholm: once I knew the path, the whole walk from Gullhaven took under four minutes. (clock 19:22) ld: pois 13 · links 6 · visibility 7 · circulation 24; no POI at the tile; the path and a house, no link needed. |

Also reported without a row: Sorrel, Bryn and Finch stopped it as Tobin did; the ford from Hushwillow Lane is a
short branch hidden by willows; canopies, lamp posts, mushrooms and bank corners snag straight-line running;
Gullhaven's ship mark gave it no way to board. Its first report said the boots' crossing did not work; it then
found the stepping stones and withdrew that.

## Returning player

**Brief:** "You're back after a long break, with every field item. Find what's newly open to you."

**Route:** meadow → square → Hushwillow Lane → the pink-tree garden → the stepping stones → Rootholm → Hushwillow
Lane → Lanternmere (lit its waymark) → waymark back to the meadow. It declined two duels.

**Time played:** about 10 minutes, 75 to 80 actions (budget 70, overrun).

**Found newly open:** the stepping stones to Rootholm (the map's boot mark; that the boots open them was its own
guess) and the Lanternmere waymark (never touched, not item-gated). It found no use for the Grip Gloves, could not
tell what the ship mark needs, and saw no list of the field items it holds.

| persona | map | tile (x,z) | minute | kind | note |
|---|---|---|---|---|---|
| returning | overworld | 25,15 | 0.5 | pause | Journal NEXT line only talks about Orla's seal; nothing says what my Wading Boots or Grip Gloves newly open. Went to the world map looking for gate icons. (clock 22:31) ld: pois 14 · links 6 · visibility 8 · circulation 27; meadow spawn: shop door warp (major), four atlas roads, waymark meadow to the east. |
| returning | overworld | 25,25 | 1.6 | confusion | World map shows a boot icon and a boat icon but they are not clickable and have no legend, so I do not know if the boot gate is now open for me or what the boat needs. (clock 22:37) ld: pois 14 · links 6 · visibility 8 · circulation 27; "3 ways" and "4 ways" forks all round; a patrol loop west; no POI beside the hero. |
| returning | square | 29,19 | 3 | confusion | Walking down the square I kept getting seated on a bench without pressing anything, twice in a row. (clock 23:41) ld: pois 12 · links 6 · visibility 6 · circulation 43; the fountain (landmark) in view; no mark on the bench the hero walks into. |
| returning | hushlane | 2,11 | 4 | wrong turn | Went west from the lane toward where the map shows a boot, but ran into a dead end among willows below a raised shrine garden. (clock 00:27) ld: pois 9 · links 3 · visibility 3 · circulation 31; a landmark box north (the pink tree) past the willows; the willow canopy dithers over the hero; no link or POI west. |
| returning | hushlane | 11,19 | 5.6 | confusion | I have the Wading Boots but the stream beside the bridge blocks me like a wall, with no hint whether this water is wadeable. (clock 02:05) ld: pois 9 · links 3 · visibility 3 · circulation 31; a "3 ways" fork at the bridge foot; no ford, link or POI marked on the water. |
| returning | hushlane | 7,30 | 6 | delight | Found a line of pale stepping stones across the pond with a signpost and a path on the far side; this looks like where my boots go. (clock 02:29) ld: pois 9 · links 3 · visibility 3 · circulation 31; stepping stones in view with sign 2,27 (major), the Rootholm exit and dead ends 2, 3 and 5. |
| returning | rootholm | 51,29 | 6.4 | delight | The stepping stones carried me straight into Rootholm, introduced by a name card and camera scene. A way through I did not expect to reach a town. (clock 02:49) ld: pois 13 · links 6 · visibility 7 · circulation 24; sign 46,27 (major) and the east exit to Hushwillow Lane, dead end 24. |

Also reported without a row: the journal's "Next" line names only Orla's seal; the map's arrow keys reach only
some waymarks and do nothing on the menu's Map tab; the garden stairs took several tries.

## Observer (night)

**Brief:** "Walk slowly through every town you can reach, once at night. Watch the scenery and the people. Note
what you notice, what you can't read, and what you'd stop for."

**Route:** Cinderwick → Stormwatch (and the edge of Thrumming Downs) → Gullhaven → Lanternmere → Rootholm →
Anvilstead. The worker warped it to each town's spawn and set 22:00 (`el.sixfoldWarp`, `el.sixfoldClock`); the
persona walked from there. It sampled the part of each town near its arrival, not the whole of it.

**Time played:** 7.2 minutes, about 62 actions; it finished its six towns inside its 70-action budget.

| persona | map | tile (x,z) | minute | kind | note |
|---|---|---|---|---|---|
| observer | cinderwick | 25,30 | 0.1 | delight | Arrived at night: warm lamp pools on blue cobbles, moths-like sparks at the lamps, a signpost beside me. I would stop here. (clock 22:10) ld: pois 14 · links 5 · visibility 7 · circulation 27; arrival: the sign 22,31 is the major POI beside the hero, "3 ways" fork ahead, 4.5 s without a discovery on the west line. |
| observer | cinderwick | 22,30 | 0.2 | confusion | The signpost has three arms with tiny dashes on them; I cannot read where any of them points, and no name or prompt appears when I stand on it. (clock 22:17) ld: pois 14 · links 5 · visibility 7 · circulation 27; the sign 22,31 (major) is the tile's subject; nothing on the overlay names what its arms say. |
| observer | cinderwick | 22,30 | 0.2 | confusion | Dark lumpy shapes with little orange dots at the lower left edge: rocks, bushes, or sleeping creatures? Too dark to tell. (clock 22:17) ld: pois 14 · links 5 · visibility 7 · circulation 27; the sign 22,31 (major) is the tile's subject; nothing on the overlay names what its arms say. |
| observer | cinderwick | 22,23 | 0.4 | delight | Striped market stalls, red and teal, with little goods on the counters and a bench under a lamp. A sleeping market; I would linger. (clock 22:25) ld: pois 14 · links 5 · visibility 7 · circulation 27; stall 19,21 (secondary) is the only POI in view; "3 ways" forks north and south-east. |
| observer | cinderwick | 22,23 | 0.4 | confusion | No stallkeepers or people anywhere, and the goods on the stalls are too small to make out. (clock 22:26) ld: pois 14 · links 5 · visibility 7 · circulation 27; stall 19,21 (secondary) is the only POI in view; no NPC or keeper marked near the stalls. |
| observer | cinderwick | 22,15 | 0.5 | delight | A glowing kiln-like house up on a stone terrace with steps, firelight spilling out, and the first person I have seen. I stop here. (clock 22:34) ld: pois 14 · links 5 · visibility 7 · circulation 27; Basil (major) stands north up the steps; "3 ways" fork at the stair head. |
| observer | cinderwick | 19,12 | 0.6 | confusion | A small glinting yellow-blue fleck floats by the left lamp: a butterfly, a pickup, or a bug in the picture? (clock 22:41) ld: pois 14 · links 5 · visibility 7 · circulation 27; Basil (major) adjacent; dead ends 0 and 3 to the west. |
| observer | cinderwick | 20,12 | 0.7 | delight | Basil turns to face me and speaks, with a portrait: a boastful duelist out at night. It gives the square a person. (clock 22:43) ld: pois 14 · links 5 · visibility 7 · circulation 27; Basil (major) adjacent with the Talk prompt. |
| observer | cinderwick | 20,12 | 0.7 | confusion | Basil says "Awakenings? Crutches." I do not know what Awakenings are. (clock 22:43) ld: pois 14 · links 5 · visibility 7 · circulation 27; Basil (major) adjacent with the Talk prompt. |
| observer | cinderwick | 10,12 | 1 | delight | The best sight in Cinderwick: a house with lit windows and a teal door, a glowing furnace throwing sparks up its chimney, shelves of coloured glassware. I would stop here for a long while. (clock 22:52) ld: pois 14 · links 5 · visibility 7 · circulation 27; glassworks door warp (major) in view; "3 ways" forks either side and dead ends 2 and 3. |
| observer | stormwatch | 25,8 | 1.2 | confusion | On the world map at Stormwatch, a round ship icon sits on top of the town name and marker, so the label is partly hidden. (clock 22:07) ld: pois 12 · links 4 · visibility 6 · circulation 47; arrival: atlas roads label, "3 ways" fork, sign 27,3 (major) north, dead end 8 at the north exit. |
| observer | stormwatch | 25,1 | 1.4 | delight | A gate in a low brick wall flanked by two lamps, purple flower bushes in tidy rows, the dirt path glowing orange. I would pause in the gateway. (clock 22:15) ld: pois 12 · links 4 · visibility 6 · circulation 47; north exit to Thrumming Downs in view, sign 27,3 (major) beside it, dead end 8. |
| observer | stormwatch | 25,1 | 1.4 | confusion | Another signpost by the gate, and I still cannot read its arms. (clock 22:15) ld: pois 12 · links 4 · visibility 6 · circulation 47; north exit to Thrumming Downs in view, sign 27,3 (major) beside it, dead end 8. |
| observer | downs | 54,25 | 1.5 | delight | A banner says Thrumming Downs; the sea opens on the right with a pale surf line and green fireflies. I stopped for it. (clock 22:22) ld: pois 8 · links 2 · visibility 2 · circulation 24; south exit back to Stormwatch, sign 51,21 (major); visibility count is the lowest logged (2). |
| observer | stormwatch | 24,14 | 1.9 | confusion | A white pillar with a yellow shape on top stands on the cobbles: a statue, a waypoint, a lamp that is out? I cannot tell. (clock 22:45) ld: pois 12 · links 4 · visibility 6 · circulation 47; workshop 19,10 (secondary) and the waymark (major) just right of the hero; a patrol loop drawn south. |
| observer | stormwatch | 24,14 | 1.9 | confusion | A post with coloured rods hanging from it by the shed, maybe wind chimes or a tool rack; I cannot tell. (clock 22:45) ld: pois 12 · links 4 · visibility 6 · circulation 47; workshop 19,10 (secondary) and the waymark (major) just right of the hero; a patrol loop drawn south. |
| observer | stormwatch | 27,21 | 2.1 | confusion | Walking right toward the person, I stopped dead against a low green bush. (clock 23:01) ld: pois 12 · links 4 · visibility 6 · circulation 47; waymark stormwatch 28,17 (major) north with its free tile; a "3 ways" fork west; the bush is scenery off the walk. |
| observer | stormwatch | 33,20 | 2.3 | delight | White nets or cloths stretched on wooden frames with orange floats, in the dark grass beside an old traveller with a stick. A working corner; I would stop to look. (clock 23:11) ld: pois 12 · links 4 · visibility 6 · circulation 47; waymark stormwatch (major) north-west; no POI marks the framed nets. |
| observer | stormwatch | 33,20 | 2.3 | confusion | The framed white grids: fishing nets, drying racks or game boards? Nothing says. (clock 23:11) ld: pois 12 · links 4 · visibility 6 · circulation 47; waymark stormwatch (major) north-west; no POI marks the framed nets. |
| observer | stormwatch | 32,20 | 2.4 | delight | Greer, a traveller with glasses and a walking stick, turns to me: "Sixteen cards, no more. Can you?" A dare from someone with a character. (clock 23:12) ld: pois 12 · links 4 · visibility 6 · circulation 47; waymark stormwatch (major) north-west; Greer adjacent with the Talk prompt. |
| observer | gullhaven | 2,9 | 2.7 | confusion | Greer says "Energy?" and sixteen cards in the bubble, then a duel panel: I saw no close button on it, only Open My decks, and her portrait there is just a letter G. (clock 22:00) ld: pois 10 · links 4 · visibility 5 · circulation 30; arrival: sign 3,7 (major), west exit, dead end 7; the atlas-roads label covers four roads. |
| observer | gullhaven | 2,9 | 2.8 | delight | Gullhaven opening flyover: a red and white lighthouse with lit windows, a blue roofed house, washing on a line, steps down to the water. I stop for all of it. (clock 22:05) ld: pois 10 · links 4 · visibility 5 · circulation 30; sign 3,7 (major), west exit, dead end 7; the lamp head is between camera and hero. |
| observer | gullhaven | 2,9 | 2.9 | confusion | The lamp head in front of me turns into a speckled checkerboard square, which reads like a picture fault. (clock 22:13) ld: pois 10 · links 4 · visibility 5 · circulation 30; sign 3,7 (major), west exit, dead end 7; the lamp head is between camera and hero. |
| observer | gullhaven | 2,9 | 2.9 | delight | Boardwalk over sand with reeds, nets on frames and the water with a pale foam edge. Fishing village at night. (clock 22:13) ld: pois 10 · links 4 · visibility 5 · circulation 30; sign 3,7 (major), west exit, dead end 7; the lamp head is between camera and hero. |
| observer | gullhaven | 11,9 | 3.1 | delight | Blue houses with red roofs, lit windows, flower boxes, and a hanging sign with a bed that I understand at once: an inn. (clock 22:21) ld: pois 10 · links 4 · visibility 5 · circulation 30; inn_tide door warp (major) and a "4 ways" fork; the sign with the bed is on the door. |
| observer | gullhaven | 20,9 | 3.2 | confusion | I was only walking right and found myself sitting on a bench with a Stand up button; I did not ask to sit. (clock 22:30) ld: pois 10 · links 4 · visibility 5 · circulation 30; no POI label at the bench; the patrol line runs along the boardwalk south. |
| observer | gullhaven | 20,9 | 3.2 | delight | Sitting here facing the striped stalls, with the lamp and boardwalk: a good place to watch from. (clock 22:30) ld: pois 10 · links 4 · visibility 5 · circulation 30; no POI label at the bench; the patrol line runs along the boardwalk south. |
| observer | gullhaven | 27,9 | 3.7 | delight | The tide board talks: low water 8 to 6, the Bellflats walkable, the causeway to Lanternmere. A real thing to stop for and plan around. (clock 22:49) ld: pois 10 · links 4 · visibility 5 · circulation 30; tide_board sign (secondary) adjacent with its Look prompt. |
| observer | gullhaven | 27,9 | 3.7 | confusion | Low water "8 to 6" does not say whether that is evening to morning or daytime; it is night at 22:00 and I cannot tell if the causeway is open now. (clock 22:49) ld: pois 10 · links 4 · visibility 5 · circulation 30; tide_board sign (secondary) adjacent with its Look prompt. |
| observer | gullhaven | 27,9 | 3.9 | confusion | The town seems empty at night: I met nobody by the boardwalk, houses or stalls. And the white pillar with a blue shape is here too, still unexplained. (clock 22:49) ld: pois 10 · links 4 · visibility 5 · circulation 30; tide_board sign (secondary) adjacent with its Look prompt. |
| observer | lanternmere | 15,2 | 4.2 | delight | Lanternmere: great pale willow trees hanging like jellyfish over the path, a lantern tree with three round globes. The most magical sight so far. (clock 22:07) ld: pois 11 · links 5 · visibility 7 · circulation 38; arrival: north exit to Hushwillow Lane, sign (major) east, dead end 17. |
| observer | lanternmere | 17,7 | 4.5 | delight | Luminous white flowers, globe lantern posts, a purple roofed shed. The white pillar finally offers "Take a look", so I stop. (clock 22:24) ld: pois 11 · links 5 · visibility 7 · circulation 38; waymark lanternmere 18,7 (major) adjacent with Take a look; sign 18,3 north. |
| observer | lanternmere | 17,7 | 4.6 | delight | The pillar is a Waymark: its crystal wakes and hums under my hand. That answers what the pillars were, only now in the fourth town. (clock 22:24) ld: pois 11 · links 5 · visibility 7 · circulation 38; waymark lanternmere 18,7 (major) adjacent with Take a look; sign 18,3 north. |
| observer | lanternmere | 13,7 | 4.7 | delight | A purple round inn hung with little lit lanterns and the bed sign, beside Yara. Here a "Talk to" button appears, which is easy to follow. (clock 22:32) ld: pois 11 · links 5 · visibility 7 · circulation 38; inn_dream door warp west; Yara adjacent with the Talk prompt. |
| observer | lanternmere | 13,7 | 4.9 | confusion | Yara says a Hexon that has never Awakened is an unplanted seed; I do not know what a Hexon is. (clock 22:32) ld: pois 11 · links 5 · visibility 7 · circulation 38; inn_dream door warp west; Yara adjacent with the Talk prompt. |
| observer | rootholm | 39,11 | 5.2 | confusion | The world map opens scrolled so the town I am standing in is cut off at the bottom edge; its name is out of view and the title is half hidden. (clock 22:11) ld: pois 13 · links 6 · visibility 7 · circulation 24; no POI label at the tile; the workshop and notice board are off the walk, a "3 ways" fork south-east. |
| observer | rootholm | 39,11 | 5.3 | confusion | Big round boot and ship icons sit on the map roads; only the tiny ledge symbol has a key, so I do not know what the boot means. (clock 22:11) ld: pois 13 · links 6 · visibility 7 · circulation 24; no POI label at the tile; the workshop and notice board are off the walk, a "3 ways" fork south-east. |
| observer | rootholm | 39,11 | 5.4 | delight | A glowing arch of bent trunks like a doorway into the wood, with a lamp before it and mossy logs with mushrooms. I want to go through. (clock 22:17) ld: pois 13 · links 6 · visibility 7 · circulation 24; no POI label at the tile; the arch and lamp carry no mark. |
| observer | rootholm | 39,10 | 5.5 | confusion | The lamp post stands in the middle of the way to the arch; I walked up into it and stopped. (clock 22:24) ld: pois 13 · links 6 · visibility 7 · circulation 24; no POI label at the tile; the lamp post stands on the line to the arch. |
| observer | rootholm | 38,6 | 6 | confusion | The arch looks like an open doorway with a lamp deep inside, but walking into it stops me at the same spot, with no message why. (clock 22:51) ld: pois 13 · links 6 · visibility 7 · circulation 24; workshop 32,4 (secondary); the arch carries no POI, gate or link mark at all. |
| observer | rootholm | 34,9 | 6.2 | delight | Notice board: a lost hive that answers to buzzing, a walkway closed at dusk for the owls, a plea about Jory. The funniest thing in any town. (clock 22:55) ld: pois 13 · links 6 · visibility 7 · circulation 24; waymark rootholm 32,13 (major) south, workshop and sign 29,4 north; the notice board itself is unlabelled. |
| observer | rootholm | 34,9 | 6.2 | confusion | Probably the arch is the owl walkway closed at dusk, but I only guessed it from this board; nothing at the arch itself says so. (clock 22:55) ld: pois 13 · links 6 · visibility 7 · circulation 24; waymark rootholm 32,13 (major) south, workshop and sign 29,4 north; the notice board itself is unlabelled. |
| observer | anvilstead | 25,33 | 6.3 | delight | A fountain square at night: blue water, a striped fruit stall, pine trees and someone standing by the house. I head for the fountain. (clock 22:09) ld: pois 11 · links 4 · visibility 5 · circulation 17; arrival: south exit to Scree Pass, "3 ways" fork, sign 27,32 (major), dead end 3. |
| observer | anvilstead | 19,30 | 6.7 | confusion | Flower beds stop me short of the person in the teal cap; no Talk button appears from here. (clock 22:27) ld: pois 11 · links 4 · visibility 5 · circulation 17; no POI label at the tile; the flower bed sits between the hero and the walker. |
| observer | anvilstead | 18,27 | 6.8 | confusion | Behind the person, the house roof dissolves into a speckled dotted patch; it looks like a fault. (clock 22:37) ld: pois 11 · links 4 · visibility 5 · circulation 17; no POI label; the roof dithers out where it covers the hero. |
| observer | anvilstead | 18,27 | 7 | delight | Dov, in a teal cap: "No fancy cards. No Rares. Just you, me and the basics, bare-knuckle." A line I would stop for. (clock 22:38) ld: pois 11 · links 4 · visibility 5 · circulation 17; no POI label; Dov adjacent with the Talk prompt, roof dithered. |
| observer | anvilstead | 18,27 | 7.2 | confusion | The map panel names this spot Anvilstead plaza, but on the map I see no pin for me here, and no town name ever appeared on screen as I arrived. (clock 22:39) ld: pois 11 · links 4 · visibility 5 · circulation 17; no POI label; Dov adjacent with the Talk prompt, roof dithered. |

Worker's notes. The Gullhaven row at 2,9 about Greer's duel panel is Greer's Stormwatch challenge (stormwatch 32,20),
still open after the warp; the tile and overlay line are where the persona noticed it, not where it happened. On two
others: the "speckled" lamp head and roof are the see-through dither that keeps the hero
visible behind things, and the white pillar is a waymark. The persona read both as unexplained, which is the finding.

## Seams crossed

- **Settings → Import** of `v1.14.0-world.txt` on the release build, once per persona, then Continue.
- **`el.sixfoldStats()`** (`area`, `at`, `minute`) for every row's map, tile and hour; the persona only said what
  kind of moment it was.
- **`el.sixfoldWarp` / `el.sixfoldClock`**: the observer's starts, and every revisit in the debug build.
- **`el.sixfoldDebug(["visibility", "pois", "circulation", "links"])`** at every logged tile. The captures are not
  in the tree or attached to the PR. One (overworld 25,27) has Tobin's challenge over it, as the persona met it.

Spots that more than one persona hit, for #361, with the lens (Schell) each one falls under:

- **Benches seat the hero on a walk-in** (square 29,19: rusher, returning; Gullhaven 20,9: observer). Lens of Control.
- **The map's boot and ship marks have no key** (returning, observer). Lens of the Puzzle: the goal is not plain.
- **Nothing shows where the field items open a way** (rusher, returning), and the rusher found the ford from Hushwillow Lane
  hidden by willows (the stepping stones, hushlane 7,30). Lens of Visible Progress.
- **Scenery that looks passable blocks** (woodland mushrooms, Stormwatch bush, Anvilstead flower beds, the Rootholm
  lamp post and arch). Lens of Transparency.
