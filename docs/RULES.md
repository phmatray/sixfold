# Rules Ledger

This ledger holds the mechanics the clean-room engine (`engine/`) must implement. Every rule here was
reconstructed from the reference duel engine and then checked a second time by a separate verifier.
Each rule gives its exact parameters, its status, the evidence behind it, and the name of the engine
unit test that should cover it.

- **Source.** A local reference ROM, identified only by its SHA-256:
  `30f2ec540c48dcddef205cecb4d14c3941064d8454c2dcf498dff77c32f99aae` (the European GBC release). The
  ROM is git-ignored. It is not distributed and is never committed.
- **Method.** Static, read-only disassembly using custom SM83 tooling kept in the session scratchpad.
  The REA tool could not open the Game Boy format, because it has no SM83 architecture. Each claim
  went through two passes. An investigator located code and bytes. A verifier then re-disassembled
  the same code on its own and marked the claim confirmed or corrected. A later pass settled the
  remaining questions with targeted runtime probes: single routines run in an emulator harness from
  duel save states, with watchpoints and stubbed UI. Those results are marked "Runtime".
- **Legal scope.** This file describes game **rules and mechanics only**, in our own words. It
  contains no card names, attack names, flavor or UI text, art, or card data tables. Internal IDs
  (`$CB`, text `$3E`, and so on) appear only as evidence pointers. The engine must model every
  card-specific hook as a generic, original effect.
- **Names.** The game's beings are called *Hexons*, and evolution is called *Awakening* (Basic,
  Awaken 1, Awaken 2). The rule IDs keep the old `R-EVO` prefix, and the engine keeps its original
  identifiers (`Creature`, `Stage1`/`Stage2`, `evolve`, `Devolve`); test names below use them too.

## Conventions

- **Status.** `CONFIRMED` means the verifier reproduced the claim. `CORRECTED` means the verifier
  changed the claim, and the corrected version is the one written here. `UNCERTAIN` means the rule is
  only partly traced. A rule tagged *(verifier-found)* was discovered during verification, with the
  evidence cited, and was not part of the original claims.
- **Addresses.** `BB:AAAA` means ROM bank and CPU address. Per-player duel variables appear as
  `+XX`, an offset into that player's duel page.
- **Glossary**
  - *T* is the turn player and *N* is the non-turn player (the opponent).
  - *Hexon* is a character card (type index < 8). Its *stage* is 0 for Basic, 1 for Awaken 1 and
    2 for Awaken 2.
  - *Energy* covers basic energy (one per colour) and one *special 2-unit Neutral energy*.
  - *Gear* is a one-shot card (type `$10`). Gear have no subtypes.
  - *Active* is slot 0. *Bench* is slots 1 to 5.
  - *Condition* means a special condition: Confused, Asleep, Paralyzed, Poisoned or Double-Poisoned.
  - *Power* is a Hexon ability stored in attack slot 1 with category 4. A Power is either
    *activated* (used from a menu) or *passive* (always on).
  - *Power blocker* is a passive Power that shuts down all other Powers.
  - *+10 Gear* and *−20 Gear* are Gear cards that stay attached to a Hexon and change damage.
  - *Gear-as-Basic* is a Gear card that may be placed in play as a Basic Hexon.

---

## 1. Setup (R-SETUP)

### R-SETUP-01: Opening hand of seven
- **Rule.** At setup each player's state is reset, with every card back in the deck. The deck is
  shuffled and the player draws 7 cards.
- **Parameters.** 7 draws. 2 shuffle passes. The shuffle is skipped only in a scripted practice
  duel (`cc09 == $80`), which also seeds the RNG with `57 57 57`. A card counts as Basic when it is
  a Hexon (type < 8) with stage 0.
- **Status.** CONFIRMED
- **Evidence.**
  - `01:4D96-4DB0`: reset (`01:71B4`), `call 00:1021` twice (skipped at `01:4D9C` when
    `cc09 == $80`), then `ld b,7` loop of draw + add-to-hand.
  - `01:7178-718F` InitDuelGlobals: `cc09` (wDuelType) is the first duelist type that is link (`$01`)
    or AI (bit 7), else 0; for the AI it copies the AI side's `+F1`.
  - `00:2AFB-2B41` InitAIDuelVars: the AI side's `+F1 = $80 | wAIOpponentIndex`. Index 0 (the scripted
    tutorial, which also sets `cc13`) and index 2 are both rewritten to 0 and get the fixed seed
    (`00:2B09`, `00:2B0D`, `00:2B1C`), so only those two practice duels have `cc09 == $80`. Every
    other AI duel has `$81` or more and shuffles. Runtime: index 5 gave `C3F1 = $85` and `cc09 = $85`,
    and `01:4D96` then called the shuffle (`00:1021 → 11E4 → 0843`).
  - `01:71B4`: zeroes the duel page, sets all 60 locations to deck, sets the deck order to 0..59.
  - `01:4DB1-4DED`: scans the 7 hand cards with the Basic test.
- **Test.** `setup_draws_seven_cards_each_player`

### R-SETUP-02: Forced mulligan, no bonus cards
- **Rule.** A player whose 7-card hand has no Basic must reveal it, shuffle it back and draw 7 again.
  This repeats until the hand has a Basic. The mulligan cannot be declined. The other player gets no
  extra cards. If **neither** player has a Basic, both hands are revealed and the whole setup restarts
  for both players.
- **Parameters.** 0 bonus cards. In single player the human side is checked first.
- **Status.** CONFIRMED
- **Evidence.**
  - `01:4B7C-4B89`: ANDs and ORs the two has-Basic results. Both → placement. Neither → `4BB1`.
    Otherwise one side mulligans.
  - `01:4B8B-4B99` / `01:4B9E-4BAF`: reveal, reset, redraw loop. Then `jr 4BCF`, which goes to
    placement without drawing for the other side.
  - `01:4BB1-4BCC`: both sides lack a Basic. Both are reset and the code jumps to `4B5F` to restart.
- **Test.** `mulligan_redraws_until_basic_without_bonus_cards`, `both_players_without_basic_restart_setup`

### R-SETUP-03: Mulligan check ignores Gear-as-Basic cards
- **Rule.** The opening-hand Basic check does not count Gear-as-Basic cards, even though setup
  placement accepts them. Deck validation does not count them either (R-DECK-02).
- **Parameters.** The mulligan check enters at `01:4DDB` (type and stage only). The placement filter
  enters at `01:4DD0`, which also accepts the two Gear IDs.
- **Status.** CONFIRMED. The verifier raised it to high confidence: in hand these cards stay type
  `$10`, and `01:6E31` turns them into Hexon data only while they are in play.
- **Evidence.**
  - `01:4DC0`: `call 4DDB` from the hand scan.
  - `01:552A`: `call 4DD0`. This is the only caller of the ID-accepting entry.
  - `00:12E9 → 01:6E31`: Hexon data is substituted only while the card's location is in play.
- **Test.** `mulligan_ignores_gear_as_basic`

### R-SETUP-04: Placing Active and Bench
- **Rule.** After the hands are settled, each player places exactly one Basic as Active. The human
  goes first, then the opponent. The Active choice cannot be cancelled. The player may then place 0
  to 5 more Basics on the Bench and stop at any time. Only Basics (or Gear-as-Basic cards) are
  accepted. No confirmation prompt is shown in a normal duel.
- **Parameters.** At most 6 in play (`+EF`, `cp 6`). The placement primitive is `00:13EA`.
- **Status.** CONFIRMED
- **Evidence.**
  - `01:4D22-4D46`: the Active pick loops until a card is chosen. With `cbfc=0`, B (cancel) loops back.
  - `01:4D5E-4D8B`: the Bench loop. Cancel ends it, and 6 in play shows the bench-full message.
  - `01:5525-5538`, `01:4DD0`: the selection filter.
  - `01:4BCF-4BE2`: player first, then opponent. `01:51ED` is a scripted-tutorial hook only (`cc13`).
- **Test.** `setup_requires_exactly_one_basic_active`, `setup_rejects_evolution_card`, `setup_bench_limit_five`

### R-SETUP-05: Prizes are set after placement; count is 1 to 6
- **Rule.** After both players have placed their Hexons, each player sets aside N prize cards from
  the top of the deck, player first. N is a per-duel setting from 1 to 6. A sudden-death duel uses 1.
  **Clean-room default: 6**, kept configurable.
- **Parameters.** `cc08 ← cc18`. The remaining-prize bitmask is `+EC = (1<<N)-1`, from table
  `00 01 03 07 0F 1F 3F`. The values observed in the source duels are {2,3,4,6}. A linked duel lets
  the players pick 2 to 6 (default 4). The placement loop is do-while, so N = 0 is unsupported.
- **Status.** CORRECTED. The range is 1 to 6, not 0 to 6, and there are more writers of `cc18`.
- **Evidence.**
  - `01:71E0-7206`: draws `cc08` cards into the prize list at `+3C` and marks them location 8.
  - `01:40DF`: `cc08 ← cc18`. `01:41E0`: `cc08 = 1` (sudden death).
  - `01:4C0C/4C12`: prizes are set after placement (`4BD6/4BDC`).
  - `cc18` writers: `03:4D67`, `04:5DFE`, `04:7236`, `06:65D4`, `06:6652`, `06:6692` (2..6 selector).
- **Test.** `prizes_set_after_placement_default_six`, `prize_count_must_be_one_to_six`

### R-SETUP-06: Coin flip for the first player
- **Rule.** One coin decides who goes first, flipped **after** placement and prizes. On heads the side
  that flipped (the human) plays first. On tails the opponent does. The winner gets no choice of going
  first or second.
- **Parameters.** One coin (`00:3034`). Carry means heads. Tails calls `SwapTurn`.
- **Status.** CONFIRMED
- **Evidence.**
  - `01:4C20-4C50`: the coin flip. Tails calls `1BD2`.
  - `01:73A5-73AB`: carry means at least one heads.
- **Test.** `coin_flip_heads_flipper_goes_first`, `coin_flip_tails_opponent_goes_first`

---

## 2. Turn structure (R-TURN)

### R-TURN-01: Draw at the start of every turn
- **Rule.** The turn player draws 1 card at the start of **every** turn, including the first player's
  first turn.
- **Parameters.** 1 card. The turn counter is not tested around the draw.
- **Status.** CONFIRMED
- **Evidence.** `01:423E-424E`: an unconditional draw. `01:4231` is the only test of `cc06`, and it
  guards Awakening, not the draw.
- **Test.** `first_player_draws_on_turn_zero`

### R-TURN-02: Deck-out happens only at the turn draw
- **Rule.** If the deck is empty at the turn draw, the turn player loses immediately, before taking
  any action. Draws caused by effects are capped at the cards left in the deck. Search effects (the
  callers of `0B:42E0`) are refused on an empty deck. Plain draw effects can still be played and draw
  nothing (`01:4939` clamps, `01:4973` message); a discard-hand-then-draw Gear still discards the
  hand. Running out because of an effect is **not** a loss. Only the turn player's own deck at their
  own draw is checked.
- **Parameters.** A draw fails when cards drawn `[BA] ≥ 60`. The result becomes `cc07 = 2`
  (turn player loses).
- **Status.** CORRECTED. The empty-deck refusal covers search effects only, not plain draws.
- **Evidence.**
  - `01:4241-424B`: `call 1034; jr nc; ld a,2; ld (cc07),a; ret`.
  - `00:1034`: `cp $3C → scf`.
  - `01:4945-4973`: the draw-N screen clamps N.
  - `0B:6B46`, `0B:73B9`: effect draw loops stop on carry and set no result.
  - `0B:42E0` (CheckDeckNotEmpty): the empty-deck precondition. Its only 6 callers (`0B:484A`, `49DB`,
    `4C40`, `4F5D`, `6100`, `6877`) are search-type effects. The draw-2 Gear (list `06:4FAC`), the
    discard-hand-draw-7 Gear (`06:4F0F`) and the draw-1 attack (`06:4DC7`) have no phase-1 entry.
  - Runtime: with `C2BA = $3C`, both draw Gear cards were played: `01:4973` was hit, the card (and for
    the draw-7 Gear the whole hand) went to the discard, 0 cards were drawn, `cc07` stayed 0.
  - `cc07` is written only at `4092`, `4248`, `6F79` and `7158`.
- **Test.** `empty_deck_at_turn_draw_loses`, `effect_draw_clamped_to_remaining_deck_no_loss`,
  `search_refused_on_empty_deck`

### R-TURN-03: Turn sequence
- **Rule.** Each turn runs in this order:
  1. Clear the turn player's own-turn substatus (`+E7`).
  2. Show the turn banner.
  3. If the turn counter is ≥ 2, mark every Hexon the turn player has in play as *settled*
     (bit 7, which allows Awakening) and clear its once-per-turn Power flag (bit 5).
  4. Reset the per-turn flags (energy attached, retreat failed, accuracy coin) and record whose turn
     it is.
  5. Draw 1 card (deck-out ends the duel).
  6. Run the main phase.
  7. Check the result.
  8. Clear end-of-turn effects: the turn player's Gear lock, `+E8`, and conditionally `+EB` bit 0.
  9. Run between-turns processing.
  10. Check the result.
  11. Increment the turn counter.
  12. Swap the turn.
- **Parameters.** The turn counter `cc06` starts at 0 and is shared by both players. Step 3 is gated
  by `cp 2; jr c`. The per-turn reset clears `cc0b`, `cc0c` and `cc0a`.
- **Status.** CONFIRMED
- **Evidence.**
  - `01:40F2-4128`: the main loop, checked call by call.
  - `01:4231-423B`: the Awakening gate and `7193`.
  - `00:359D`: clears `+E7`.
  - `00:35B1`: clears the Gear lock and `+E8`.
  - `01:7157`: `cc06 = 0` at duel start.
- **Test.** `turn_sequence_resets_per_turn_flags`, `turn_counter_increments_after_between_turns`

### R-TURN-04: Main phase actions in any order
- **Rule.** The main phase is a loop. The turn player may repeat any of these, in any order and as
  often as allowed:
  - Play a card from hand. A Basic goes to the Bench if fewer than 6 Hexons are in play. An
    Awakening card awakens a Hexon. Energy is attached, once per turn. A Gear is played.
  - Use a Power.
  - Retreat.
  - Look at cards.

  Each of these returns to the loop. Only an attack that resolves, or *Done*, ends the turn. Using a
  Power does not end the turn.
- **Parameters.** Jump table `01:42F5`: Hand `4429`, Attack `4700`, Check `4589`, Power `4392`,
  Retreat `43AF`, Done `439E`. An empty hand returns to the menu.
- **Status.** CONFIRMED
- **Evidence.**
  - `01:445F-4478`: dispatch by card type. Every branch returns to `4271`.
  - `01:44DF-4527`: Basic → Bench, otherwise awaken.
  - `01:4392-439B`: Power → menu.
- **Test.** `main_phase_multiple_actions_same_turn`

### R-TURN-05: Attacking ends the turn; the first player can't attack on turn 0
- **Rule.** Once an attack is committed, the turn ends, even if the attack then fails a coin (a
  confusion self-hit, or a miss caused by an accuracy effect). Only cancelling, or the attack's own
  precondition failing, returns to the menu.

  **Sixfold departs from the handheld game here, on purpose.** The handheld lets the first player
  attack on turn 0. Sixfold doesn't: the player who goes first can't attack on their first turn
  (turn 0). They can still place Basics, attach energy, play Gear cards and use Powers (Awakening is
  already barred on that turn, R-EVO-02). The second player may attack on their first turn (turn 1)
  as usual. The physical card game made the same change in 2013 to offset the first player's
  advantage. Measured with the AI on both sides, that first attack was worth about 9 points of win
  rate: the first player won 58.8% of games, and 53.4% without it (`docs/BALANCE.md`, "Indicators").
  The AI and the tutorial follow the rule through `legal_actions`; the duel screen greys the attacks
  out with the reason.

  Attacking is blocked when any of these is true (checked in this order):
  - it is turn 0 (Sixfold only, `RuleError::FirstTurn`);
  - the Active has an attack-lock substatus;
  - the Active is Asleep or Paralyzed;
  - the Active has no attacks;
  - the attached energy is not enough;
  - the chosen attack was disabled by the opponent's last attack. The other attacks stay usable.
- **Parameters.** Blocks:
  - `00:3378`: attacker `+E8 ∈ {5, 6, $0B}`.
  - `01:491E`: condition nibble ∈ {2, 3}.
  - `01:4829`: 0 attacks.
  - `01:4895`: not enough energy.
  - `00:3398`: `+E8 == 4` and the chosen index equals the stored disabled index `+F2`.

  Failures that still end the turn: `00:1783` (accuracy coin) and `00:1788` (confusion).
- **Status.** CORRECTED. The original claim missed the disabled-attack check and the failures that
  still end the turn.
- **Evidence.**
  - `01:4700-470D`: the pre-checks, attack lock (`01:4700 → 00:3378`) before Asleep/Paralyzed
    (`01:4705 → 01:491E`). The handheld never reads the turn counter on this path; the turn-0 block
    is Sixfold's own.
  - `01:4772-4780`: `call 1695; jp c,4271; ret`, so no carry means the turn ends.
  - `00:1695`: carry returns to the menu only at `177E/1781`.
- **Test.** `first_player_cannot_attack_turn_zero`, `attack_ends_turn`, `disabled_attack_only_blocks_that_attack`,
  `attack_blocked_without_energy_or_attacks`

### R-TURN-06: Done ends the turn without confirmation
- **Rule.** Choosing Done ends the turn immediately. There is no confirmation prompt; the only
  "decline" path belongs to practice-duel scripting. Done clears the non-turn player's last-attack
  bookkeeping (`+F2..F9`), which includes the disabled-attack memory.
- **Parameters.** `01:51ED` is a practice-only hook (`cc13 ≠ 0`). `01:7227` zeroes the non-turn
  player's `+F2..F9`.
- **Status.** CORRECTED. The original claim said Done asks for confirmation.
- **Evidence.** `01:439E-43AE`. `01:51ED` returns immediately when `cc13 == 0`. `cc13` is the
  scripted-tutorial flag (R-TURN-07).
- **Test.** `end_turn_passes_turn_without_prompt`

### R-TURN-07: Result codes and when a duel ends
- **Rule.** The duel result is stored relative to the turn player: 1 means T wins, 2 means T loses,
  3 means a draw, and a draw always leads to sudden death. The result is checked after each menu
  action (the turn ends early), after the turn, and after between-turns processing. A result set
  during between-turns ends the duel before the turn counter goes up. The AI's turn loop stops the
  same way.
- **Parameters.** `cc07`. Checks at `01:42A5`, `01:4102` and `01:4114`. The AI loop checks at
  `01:68A0` and `01:6A17`. The only other duel exit is the scripted tutorial's 15-turn stop
  (`01:411E-4135`), which needs both `cc09 == $80` and `cc13 ≠ 0`.
- **Status.** CONFIRMED
- **Evidence.** `01:4161-41B9` (the result screens), `01:42A2-42A9`, `01:40FC-4118`.
  - `cc13` is the **scripted tutorial flag** (AI opponent index 0 only). Writers: `00:2AFC` (clear)
    and `00:2B0A` (set to 1 when wAIOpponentIndex is 0) in InitAIDuelVars, and `01:40CB` (clear) in
    StartDuelAltEntry. Readers: `01:51F0` (PracticeDuelHook) and `01:412A` (the 15-turn exit).
    `find_bytes 13 CC` finds only these 5 sites. Runtime: `01:411A` with `cc06 = $0E` and
    `cc09 = $80` stopped the duel at `01:4135` when `cc13 = 1`, and swapped the turn at `01:4125`
    when `cc13 = 0`.
- **Test.** `ko_mid_turn_ends_duel_immediately`, `poison_ko_between_turns_ends_before_next_draw`

### R-TURN-08: A draw becomes sudden death
- **Rule.** A draw (`cc07 = 3`) always restarts the duel as sudden death:
  - 1 prize each;
  - turn counter back to 0, so the first-turn restrictions apply again;
  - full setup again (reset, shuffle, draw 7, mulligans, placement, prizes);
  - a **new** coin flip for the first player.

  Sudden death can repeat. In a linked duel, link data only decides which side runs the setup and
  flips the coin.
- **Parameters.** `cc08 = 1`. `7157` re-initialises. `ff98 = $C2`, then `4B5F`.
- **Status.** CORRECTED. The coin flip still decides the first player in linked duels too.
- **Evidence.** `01:41B4-41F4`. `01:7157`. `4B5F` includes the coin at `4C20/4C51`.
- **Test.** `draw_result_starts_sudden_death_one_prize`

---

## 3. Energy (R-ENERGY)

### R-ENERGY-01: One energy attachment per turn
- **Rule.** A player may attach at most one energy card from hand per turn, to the Active or to any
  Benched Hexon. The limit is checked before the target is chosen, except when the free-attach
  exception may apply (R-ENERGY-02): then the target is picked first and the play is refused
  afterwards if the exception does not cover it. The flag is set only when the attachment is committed, so cancelling the target choice keeps the attachment available. This
  applies on any turn, including both players' first turns. The flag resets every turn.
- **Parameters.** Flag `cc0b`: 0 means an attachment is still allowed, 1 means it has been used. The
  attach primitive `00:1437` sets the card's location to `$10|slot`.
- **Status.** CONFIRMED
- **Evidence.**
  - `01:4485`: flag check (text `$3E`).
  - `01:448B-4496`: picker, cancel → menu, otherwise set the flag.
  - `01:7193`: per-turn reset.
  - `01:6A65`: the AI/link executor sets the same flag.
  - `01:447C-4483 → 01:44B3`: with the free-attach energy type and a working holder, the target is
    picked first (`44B6`), then the match (`44BC`) and the flag (`44C1-44C7`, text `$3E`, back to the
    hand menu at `443A`). The clean engine's attach is one action, so this order has no effect there.
- **Test.** `second_energy_attach_same_turn_rejected`, `cancel_attach_keeps_allowance`, `energy_attach_allowed_turn_zero`

### R-ENERGY-02: Free-attach Power exception
- **Rule.** A generic Power can lift the one-per-turn limit for one energy colour going onto Hexons
  of that same colour. While a holder of this Power is in play **on the attaching side**, a matching
  energy attached to a Hexon whose *effective* colour matches does not use up the attachment.
  The exception does not apply while a power blocker is in play.

  **Sixfold's limit:** the exception covers **one** extra attachment a turn, however many holders
  are in play. The handheld has no limit, so a holder in play made every matching energy in hand
  free; in Sixfold the second matching energy uses the normal attachment and a third is refused.
  The only holder, Pyrequill's Kindling Heart, was the one card the value budget priced as
  off-curve for it (`docs/BALANCE.md`, "The value budget").

  Counting rule (R-POWER-03): a Benched holder always counts. An Active holder counts only if it is
  not Confused, Asleep or Paralyzed (Poison does not matter). The blocker is counted the same way:
  a Confused, Asleep or Paralyzed Active blocker does not block. If the exception does not apply and
  the normal attachment is already used, the play is refused. The target's colour is its effective
  colour: a Power-made colour counts only while that Power works.

  The AI/link executor always sets the flag (`01:6A65`), and the default AI asks for an attachment
  only while the flag is 0 (`05:4D17`, `05:4D4A`). One deck-specific AI (opponent index `$12`,
  `08:6790`) runs after its Powers step and, while it has the holder in its own play area and no
  blocker is in play, repeats matching attachments with no check of `cc0b`. **Engine:** the exception
  applies to every player, the AI included, through the same action as a human.
- **Parameters.** Energy type `$0B`. Holder ID `$43` (own side only). Blocker ID `$27` (both sides).
  Target colour from `00:36AE` must equal 3. The free branch goes to `01:4499` and skips the flag write.
- **Status.** CORRECTED. The verifier refined the status test, the blocker counting, the effective
  colour and the AI case. Runtime (`08:6790`, `cc0e = $12`, holder `$43` Active, three `$0B` energies
  in hand, `cc0b = 1`): AIActAttachEnergy ran 3 times; with only other energy types it attached
  nothing. Other AI indexes return at `08:6795`.
- **Evidence.** `01:447B-4483`, `00:35CC-35D8`, `00:34DC-34FF`, `00:35D9-35EE` (the target colour via
  `00:36AE`, after the slot pick), `01:44B3-44C7`, `01:6A65`, `08:6790-6795`.
- **Test.** `free_attach_power_allows_one_extra_matching_energy`, `free_attach_power_off_when_holder_active_asleep`,
  `free_attach_needs_matching_target_colour`

### R-ENERGY-03: Energy counting
- **Rule.** Attached energy is counted per colour. A basic energy gives 1 unit of its colour. The
  special 2-unit Neutral energy gives 2 units, both in the Neutral bucket. The total over all
  buckets is used to pay retreat costs and the Neutral part of attack costs.
- **Parameters.** Buckets `cc1b..cc22` are indexed by `type & 7`. Index 6 (special) is incremented
  twice. The total is stored in `cc23`.
- **Status.** CONFIRMED
- **Evidence.** `00:1504-1553`.
- **Test.** `special_colorless_energy_counts_two_units`

### R-ENERGY-04: Paying an attack cost
- **Rule.** An attack is usable when two checks pass:
  1. For each of the 6 typed colours, the attached units of that colour are at least the
     requirement for that colour.
  2. The total units minus the sum of the typed requirements are at least the Neutral requirement.

  So surplus typed energy pays Neutral. The 2-unit special energy pays only Neutral. The check
  only tests sufficiency and does not assign cards to costs. An empty attack slot, or a Power entry
  (category 4), can never be used as an attack.
- **Parameters.** The cost is 4 bytes of nibbles: 6 typed requirements, then the Neutral
  requirement in the high nibble of the 4th byte. The typed sum is kept in `cbcd`.
- **Status.** CONFIRMED
- **Evidence.** `01:48B2-491D`: per-colour compare at `4906`, Neutral check at `48EF-4902`,
  empty/Power rejection at `48C3-48D2`.
- **Test.** `attack_cost_colorless_paid_by_surplus`, `special_energy_cannot_pay_typed_cost`

### R-ENERGY-05: Any-colour energy
- **Rule.** Sixfold addition (not in the handheld source). An any-colour special energy is 1 unit that
  pays any coloured symbol; it fills what typed units are short of, then counts as Neutral. The
  attack of a Hexon holding one does 10 less damage, after weakness and resistance and never below 0.
- **Status.** SIXFOLD
- **Test.** `one_unit_special_energies_count_and_pay`, `any_colour_energy_lowers_the_attack_by_10`

### R-ENERGY-06: Homing energy
- **Rule.** Sixfold addition. A Homing energy is 1 Neutral unit. When its Hexon is knocked out it goes
  to its owner's hand instead of the discard pile. A discard effect still discards it.
- **Status.** SIXFOLD
- **Test.** `homing_energy_returns_to_hand_on_ko`, `discard_defender_energy_skips_anchored`

### R-ENERGY-07: Mending energy
- **Rule.** Sixfold addition. A Mending energy is 1 Neutral unit. At the end of its owner's turn each
  one heals its Hexon 10 damage (not above full health).
- **Status.** SIXFOLD
- **Test.** `mending_energy_heals_10_at_end_of_own_turn`

### R-ENERGY-08: Anchored energy
- **Rule.** Sixfold addition. An Anchored energy is 1 Neutral unit. Discarding the defender's energy
  (Drain Brush) can't pick it, and offers no choice if it is the only energy left.
- **Status.** SIXFOLD
- **Test.** `discard_defender_energy_skips_anchored`

### R-ENERGY-09: Any-colour energy that adds Stone weakness
- **Rule.** Sixfold addition. It is 1 unit that pays any coloured symbol, as in R-ENERGY-05, but its
  Hexon's attacks do full damage. Its Hexon is also weak to Stone, on top of its printed or changed
  weakness; damage is doubled once at most.
- **Status.** SIXFOLD
- **Test.** `deepglass_pays_any_colour_and_adds_stone_weakness`

### R-ENERGY-10: Ward energy
- **Rule.** Sixfold addition. A Ward energy is 1 Neutral unit. No Special Condition can be put on its
  Hexon, by either side. A condition already there when it is attached stays.
- **Status.** SIXFOLD
- **Test.** `ward_energy_blocks_poison`

### R-ENERGY-11: Drawing energy
- **Rule.** Sixfold addition. A Drawing energy is 1 Neutral unit. Attaching it from the hand draws its
  owner 1 card (nothing from an empty deck, and no loss for it). An effect that attaches or moves it
  draws nothing.
- **Status.** SIXFOLD
- **Test.** `kindling_energy_draws_only_when_attached_from_the_hand`

All seven one-unit special energies (R-ENERGY-05..11) count against R-DECK-03's 4-copy limit
(`one_unit_special_energies_limited_to_four`); only Twin Energy stays a two-unit energy.

---

## 4. Retreat (R-RETREAT)

### R-RETREAT-01: Retreat preconditions
- **Rule.** A retreat is refused, and nothing is discarded, when any of these holds (checked in
  this order):
  1. The opponent's effect has set "can't retreat" on the Active.
  2. The Active is Asleep or Paralyzed.
  3. There is no Benched Hexon with HP above 0.
  4. The Active is a Gear-as-Basic card.
  5. The attached units are fewer than the retreat cost.

  Poison and Confusion do not block the attempt.
- **Parameters.** (1) `+E8 == $09`. (2) Condition nibble is 2 or 3. (3) `01:5FF6` counts Bench slots
  with nonzero HP. (4) Card type `$10`. (5) Cost `> cc23`. On the confused path the
  retreat-failed flag is checked first (R-RETREAT-03).
- **Status.** CONFIRMED
- **Evidence.** `01:45BF-45F7` (the chain), `00:354E-355F`, `01:491E-4938`, `01:5FF6`, `01:45F8-4614`.
- **Test.** `retreat_rejected_when_asleep_or_paralyzed`, `retreat_rejected_without_live_bench`, `poisoned_active_can_retreat`,
  `retreat_preconditions_checked_in_order`

### R-RETREAT-02: Retreat cost and payment
- **Rule.** The retreat cost is the printed cost, minus 1 for each copy of a generic retreat-reducer
  Power on the **retreating player's own Bench**. The reduction is ignored while a power blocker is in
  play, and the cost cannot go below 0. The player chooses which attached energies to discard.
  Choosing stops as soon as the paid units reach or exceed the cost. The 2-unit energy counts as 2
  and is discarded whole, with no refund. A cost of 0 discards nothing.
- **Parameters.** Base cost at card `+$32`. Reducer ID `$B6`, counted on the own Bench only (an
  Active copy or an opposing copy has no effect). The payment loop adds 1, or 2 for the special
  energy.
- **Status.** CONFIRMED
- **Evidence.** `00:1B65 → 00:3521-354D`, `01:4615-461D`, `01:4646-466C`.
- **Test.** `retreat_cost_two_paid_by_single_special_energy`, `retreat_reducer_counts_own_bench_only`, `retreat_cost_zero_discards_nothing`

### R-RETREAT-03: Confused retreat flip
- **Rule.** A Confused Active may try to retreat. The chosen energies are discarded first, then a
  coin is flipped, even when the cost is 0.
  - Heads: the switch happens.
  - Tails: the energy stays discarded, the Hexon stays Active, and a *retreat failed* flag is set.
    While that flag is set and the Active is Confused, further retreat attempts that turn are refused.

  The flag is cleared on a successful retreat and at the start of every turn. The flag is read only
  on the confused path, so if confusion is cured later that turn, a normal retreat is allowed again.
- **Parameters.** Flag `cc0c`. Carry means heads, which means success.
- **Status.** CONFIRMED. Runtime: a Confused retreat at cost 0 reached TossCoin at `01:65DE`; a
  forced tails left the Active in place, set `cc0c = 1` and returned to the turn menu (`01:4299`).
- **Evidence.** `01:43AF-43C0`, `01:65D0-65F4` (discard at `65AE` before the coin at `3034`). `cc0c`
  is written only at `65E5/65F1/7197`; `01:65F1` clears it after a successful switch.
- **Test.** `confused_retreat_tails_discards_energy_and_stays`, `confused_retreat_failure_blocks_retry_same_turn`

### R-RETREAT-04: Switching clears the outgoing Active's conditions
- **Rule.** Any switch between Active and Bench (retreat or an effect) clears every condition and
  every attack-applied effect on the outgoing Active. That covers conditions, substatuses, changed
  weakness and resistance, the doubling flag, and last-attack data. Conditions are stored only for the
  Active, so a Benched Hexon never has one. These move with the Hexon: damage, attached cards,
  stage, awaken and Power flags, the per-slot colour override and the attached-Gear counters. The
  player-wide Gear lock is not cleared.
- **Parameters.** `00:13C6` zeroes `+F0`, `+E7`, `+E8`, `+E9`, `+EA`, `+EB` bit 0 and `+F2..F9`.
  `00:14A8` then swaps `+BB`, `+C8`, `+C2`, `+CE`, `+D4`, `+E0` and `+DA`, and rewrites the
  location bytes.
- **Status.** CONFIRMED
- **Evidence.** `00:14A8-14EC`, `00:13C6-13E9`.
- **Test.** `retreat_clears_status_keeps_damage`

### R-RETREAT-05: One retreat a turn
- **Rule.** **Sixfold departs from the handheld game here, on purpose.** The handheld lets a Hexon
  that is not Confused retreat any number of times per turn, paying each time. Sixfold allows **one**
  retreat a turn, as the physical card game always has: once a retreat goes through, Retreat is
  refused for the rest of the turn (`RuleError::AlreadyRetreated`). A Confused retreat that fails its
  coin doesn't use it up (R-RETREAT-03 still bars a retry while Confused), and a switch Gear is not
  a retreat. Retreating does not end the turn, and the new Active may attack. Retreat is available on
  every turn, including first turns.
- **Parameters.** The only per-turn retreat state for players is `cc0c` (R-RETREAT-03). The AI has
  its own once-per-turn flag (R-AI-07).
- **Status.** CONFIRMED
- **Evidence.** `01:43F5-4420` (no flag read, `jp 4271`). `05:4078-408E`: the one AI handler without
  the AI's retreat flag (opponent index `$35`) retreats twice in one turn. The once-a-turn flag is
  Sixfold's own; the engine AI already kept to one retreat a turn (R-AI-07).
- **Test.** `retreat_once_per_turn_then_attack`, `confused_retreat_failure_blocks_retry_same_turn`

### R-RETREAT-06: Cancelling a retreat costs nothing
- **Rule.** Cancelling during energy or Bench selection abandons the retreat at no cost. Energy that
  was discarded for display is re-attached. A single energy choice cannot be undone: B at the energy
  picker abandons the whole retreat.
- **Parameters.** `01:65BA` re-attaches the cards to slot 0. Cancel goes to `jp 4271`.
- **Status.** CONFIRMED
- **Evidence.** `01:43FF-4415`, `01:65BA-65CE` (the non-confused path). `01:43C7-43D5` (the confused
  path: nothing is discarded until DoRetreat). The energy picker `01:4615/46BB` (RetreatEnergyPickOne)
  only records the choices in the `$FFA3` list (`00:1294`, RemoveCardFromTempList, edits only the
  display list); B returns carry and cancels the whole retreat.
- **Test.** `cancel_retreat_keeps_energy`

---

## 5. Special conditions (R-STATUS)

### R-STATUS-01: Condition layout
- **Rule.** Each player has one condition byte, for the Active only. Confused, Asleep and Paralyzed
  exclude each other. Poison (single or double) is stored separately and can combine with any one
  of them.
- **Parameters.** `+F0` low nibble: 1 Confused, 2 Asleep, 3 Paralyzed. Bits 7-6: `$80` Poisoned,
  `$C0` Double-Poisoned.
- **Status.** CONFIRMED. The verifier swept all 47 access sites.
- **Evidence.** `01:491E`, `00:1837`, `01:6DEC`.
- **Test.** `asleep_and_poisoned_coexist`, `confused_replaces_asleep`

### R-STATUS-02: Applying a condition
- **Rule.** Applying Confused, Asleep or Paralyzed replaces whichever of those three is present and
  keeps Poison. Applying Poison or Double-Poison overwrites the poison level and keeps the other
  condition. So Poison on a Double-Poisoned Hexon makes it single-Poisoned. The coin variants flip
  first and apply only on heads.
- **Parameters.** `new = (old & mask) | value`:

  | Condition | mask | value |
  |---|---|---|
  | Poison | `$0F` | `$80` |
  | Double-Poison | `$0F` | `$C0` |
  | Paralyzed | `$F0` | `3` |
  | Confused | `$F0` | `1` |
  | Asleep | `$F0` | `2` |

- **Status.** CONFIRMED
- **Evidence.** `0B:4000-4033` (the constructors), `01:6EE5` (apply).
- **Test.** `poison_on_double_poisoned_becomes_single`, `paralysis_keeps_poison`

### R-STATUS-03: When conditions take effect, and immunity
- **Rule.** An attack's condition is decided, including its coin, before damage. It is queued and
  written only after damage and the after-damage effects. If the defender was protected from the
  attack's effects, conditions aimed at the defender are dropped, and conditions the attacker puts on
  itself still apply. A Gear-as-Basic Hexon can never receive a condition. A generic
  "condition immunity" Power protects its holder while that Power is usable. Immunity is decided
  when the condition is queued, against the defender at that moment. The queue entry names a side,
  not a card, so if a later effect of the same attack switches the defender, the condition lands on
  the new Active even if that one is immune; if the original defender was immune, nothing was
  queued. A coin-prevention heads also drops the queued conditions (R-DMG-13).
- **Parameters.** The queue is at `ccd3/ccd4` as entries (target side `$C2/$C3`, mask, value). It
  is applied at `01:6E9E`, which writes side `+F0` (`01:6EE5`). Effects count as negated when
  `cccd ≠ 0`. Immune IDs are `$CB` and `$CC`, plus `$BE` gated by `34A7`, checked against `ccca` at
  queue time (`0B:4035`).
- **Status.** CONFIRMED. The verifier raised it to high confidence. Runtime: `0B:4024` with
  `ccca = $CB` queued nothing; with `ccca = $53` it queued `C2 F0 01`; after `00:14A8` switched in a
  `$CB` card, `01:6E9E` still confused it.
- **Evidence.** `06:4765` (phase-3 entries), `00:1715`, `00:1770`, `0B:4035-4060`, `01:6EB4-6EDF`.
- **Test.** `protected_defender_drops_status_but_attacker_self_status_applies`, `gear_as_basic_immune_to_status`,
  `immunity_decided_at_queue_time`

### R-STATUS-04: Asleep and Paralyzed block attacking and retreating
- **Rule.** An Asleep or Paralyzed Active cannot attack or retreat. A Confused Active may try both,
  with a coin. Poison blocks neither. When an attack lock or a can't-retreat effect also applies, that
  refusal is reported first (R-TURN-05, R-RETREAT-01).
- **Status.** CONFIRMED
- **Evidence.** `01:4700`, `01:45BF`, `05:4250` (the AI uses the same check).
- **Test.** `paralyzed_cannot_attack_or_retreat`, `poisoned_can_attack_and_retreat`

### R-STATUS-05: Conditions disable the Active's Powers
- **Rule.** While the Active is Confused, Asleep or Paralyzed, its activated Power cannot be used and
  its passive Power stops working. That includes no longer counting for "is this Power in play".
  Poison does not disable Powers. Benched Hexons are never affected.
- **Parameters.** `00:34A7(slot)`. Only slot 0 tests the nibble. Slot ≠ 0 skips straight to the
  blocker check.
- **Status.** CONFIRMED
- **Evidence.** `00:34A6-34B5`, `0B:4D0C-4D1B`, `00:34DC-34FF` (`34F6`).
- **Test.** `confused_active_power_blocked`, `poisoned_active_power_usable`

### R-STATUS-06: Confusion coin when attacking
- **Rule.** When a Confused Hexon attacks, its energy-discard cost is paid first, after any
  accuracy coin from its own substatus. Then a coin is flipped.
  - Heads: the attack resolves normally.
  - Tails: the attack does nothing else. The attacker takes 20 self-damage, modified as in
    R-DMG-05. Knock-outs are processed. The attack counts as used, so the turn ends.
- **Parameters.** Order inside `00:1695`: phase 1 → accuracy → phase 2 → phase 6 (costs) →
  `00:1837` coin → phase 5 → phase 3 → damage → phase 4 → status queue. Tails runs `00:1788`. The
  turn ends because of the no-carry return to `01:477A`, not because of `7227`.
- **Status.** CORRECTED. `01:7227` only clears the opponent's last-attack variables.
- **Evidence.** `00:16E1-16E9`, `00:1848-1856`, `00:1788-17AA`. The AI path `01:6B4C` uses the same
  order.
- **Test.** `confused_tails_pays_cost_takes_20_and_ends_turn`, `confused_tails_self_ko_gives_opponent_prize`

### R-STATUS-07: Between-turns order
- **Rule.** After the turn ends (with T = the player whose turn just ended), these steps run in order:
  1. T's Active: poison damage. If it survives, a sleep coin, then Paralysis is removed. A poison
     knock-out skips both.
  2. T's +10 Gear cards are discarded.
  3. N's Active: poison damage, then a sleep coin if it survives. No Paralysis removal.
  4. N's −20 Gear cards are discarded.
  5. Knock-outs are handled for both sides together.

  Confusion is never processed here. If nothing needs processing, the condition steps are skipped
  silently and the knock-out check does not run. The Gear discards (steps 2 and 4) run on both
  paths; only the condition steps and the knock-out check are skipped.
- **Parameters.** `01:6C5C`. The skip test `6D15` returns carry for poison or nibble 2 on either
  side, and the caller tests nibble 3 for T only (`6C61`). So a Confused-only board, or one where only
  N is Paralyzed, takes the fast path `01:6C70-6C79`, which still calls both Gear discards.
  `01:6CA6`: a poison knock-out (carry) jumps to `6CC7`, past the sleep coin and the paralysis removal.
- **Status.** CONFIRMED
- **Evidence.** `01:410B`, `01:6C5C-6CF0`, `01:6D15`.
- **Test.** `paralysis_inflicted_lasts_through_owner_next_turn`, `between_turns_poison_before_sleep`,
  `poison_ko_skips_paralysis_removal`

  The clean engine always runs the condition steps; with nothing to process they do nothing, so the
  outcome is the same.

### R-STATUS-08: Poison damage
- **Rule.** A Poisoned Active takes 10 damage at every between-turns step (after either player's
  turn), or 20 if Double-Poisoned. This ignores weakness, resistance, Gear cards and every other
  modifier. Poison never wears off on its own. A knock-out from poison gives prizes as usual.
- **Parameters.** `$0A` or `$14`, subtracted raw through `00:19F6`.
- **Status.** CONFIRMED
- **Evidence.** `01:6DEC-6E2F`, `00:19F6`.
- **Test.** `poison_ignores_minus_20_gear`, `double_poison_deals_20`

### R-STATUS-09: Sleep coin
- **Rule.** At every between-turns step, each Asleep Active flips a coin, after its poison damage.
  Heads wakes it (Poison stays). Tails keeps it Asleep. A Hexon knocked out by poison gets no coin.
- **Status.** CONFIRMED
- **Evidence.** `01:6DA7-6DD7`, called from `6CA8` and `6CE4`.
- **Test.** `sleep_flip_heads_wakes_up`, `sleep_flip_tails_stays_asleep`

### R-STATUS-10: How long Paralysis lasts
- **Rule.** Paralysis is removed without a coin at the between-turns step that ends its **owner's**
  turn. So when the opponent inflicts it, it lasts through exactly one of the owner's turns. Poison
  stays. Paralysis the owner inflicts on itself during its own turn is removed at that same
  between-turns step, so it lasts no turn at all (the source has no self-paralysis: every self-inflict
  site in bank `0B` is confusion).
- **Status.** CONFIRMED. Runtime: from a state with `C3F0 = 3`, a write watchpoint on `C3F0` fired
  first at `01:6CB5` (value 0), with `ff98 = cc05 = $C3`, at the between-turns step ending `$C3`'s
  turn, before the turn counter went up.
- **Evidence.** `01:6CAB-6CC4`, in T's section only: the test at `6CAB-6CB0`, the clearing write
  `01:6CB5` (`and $C0` keeps poison). `0B:4796`, `4E41`, `60A5`, `6BB0` (the self-inflicts, all
  confusion), `0B:5308` (paralyses the opponent).
- **Test.** `paralysis_cured_after_owner_turn`

### R-STATUS-11: Confusion persists
- **Rule.** Confusion never wears off by itself. It ends only when the Hexon leaves the Active
  spot, awakens, is knocked out, or is cured by an effect.
- **Status.** CONFIRMED
- **Evidence.** `01:6C5C-6D2A` never tests nibble 1.
- **Test.** `confusion_persists_across_turns`

### R-STATUS-12: Cures
- **Rule.** All conditions and attack effects on the Active are cleared when:
  - it is switched out;
  - it awakens (Active only);
  - a Hexon is put into an empty Active spot, including replacement after a knock-out;
  - a card effect removes or replaces it.

  Generic cure effects also exist: a Gear card that requires the Active to have a condition and then
  clears it, and a once-per-turn Power that clears both Actives (usable when either Active has a
  condition).
- **Parameters.** `00:13C6`, called from `00:14A8`, `00:134A`, `00:142E`, `01:6FD7`, `0B:4462`,
  `0B:703A` and `0B:77F9`. Gear cure at `0B:74C5/74D6`. Power cure at `0B:4E5C-4EAA`.
- **Status.** CONFIRMED
- **Evidence.** As listed in Parameters.
- **Test.** `evolving_active_clears_all_conditions`, `cure_gear_requires_condition`, `cure_both_actives`,
  `promotion_after_ko_has_clean_condition`

### R-STATUS-13: Record of the last inflicted conditions *(verifier-found)*
- **Rule.** The engine records which conditions the most recent attack inflicted. A copy-effect can
  re-apply those recorded conditions to the other side through the normal helpers. Every completed
  attack clears both sides' records, even when it queued nothing. An attack that fails its accuracy
  coin or its confusion coin never applies the queue, but the defender's record is still cleared
  (the attacker's is kept). Switching, awakening and a new Active also clear the record.
- **Parameters.** Both `+F5` are zeroed at the start of `01:6E9E` (`6E9F-6EA2`), before the
  empty-queue test at `6EA8`. `01:6E9E` runs at the end of every completed attack (`00:1770`) and after
  the paralysing Power (`0B:531D`); Gear cards never reach it. The defender's `+F2..F9`, which includes
  `+F5`, is also zeroed by `01:7227`: at the start of every attack attempt (`00:1691 → 01:7236`), on
  confusion tails (`00:17A6`), on an accuracy miss (`00:1783`) and on Done. `00:13C6` clears `+F2..F9`
  on switch, awaken and new Active. The reader `0B:69F4-6A23` reads the turn duelist's own record
  (`+F5`, and `+F3/+F4` for the last damage) and writes the opponent's `+F0`.
- **Status.** CORRECTED (verifier-found). The original text had the clear only "at each queue apply".
  Runtime: `01:6E9E` with `C2F5 = $80`, `C3F5 = 2` and an empty queue left both 0; `00:1788` and
  `00:1783` zeroed `C3F2..F9` and kept `C2F2..F9`.
- **Evidence.** `01:6E9E`, `01:6EED`, `01:7227`, `00:1691`, `00:1783`, `00:17A6`, `0B:6A8F`.
- **Test.** `last_inflicted_status_recorded`, `failed_attack_clears_defender_record`

  The clean engine clears the defender's record when an attack starts, after the attack passed its
  checks. A refused attack changes nothing, though the source's phase-1 refusal runs after `00:1691`.

### R-STATUS-14: Conditions applied directly and self-confusion *(verifier-found)*
- **Rule.** Some effects write a condition directly, without the queue. Those still check immunity,
  but negation does not stop them. An attack may confuse both the defender and the attacker. The
  self copy skips the immunity checks and survives negation.
- **Parameters.** `0B:7216` (DirectConfuseTurnActive) is the only phase-3 entry of list `06:4EE7`,
  used by a Gear card: playing it confuses the player's own Active at once (`+F0 = (old & $F0) | 1`),
  with the immunity checks (`$CB/$CC`, `$BE` through `34A7`) and without consulting `cccd`. The
  attack self-confusion is `0B:4793`: InflictConfusion after `SwapTurn`, so `hWhoseTurn ≠
  wTurnStartDuelist` at `0B:4035-403B` skips immunity, and the entry is queued.
- **Status.** CONFIRMED (verifier-found). Runtime: playing the `$C8` Gear hit `0B:7216` with
  `ff98 = cc05 = $C2` and left `C2F0 = 1`, `C3F0 = 0`.
- **Evidence.** `0B:7216-7251`, `06:4EE7`, `0B:4793-479C`, `0B:5300-531F` (paralysis plus an
  immediate apply).
- **Test.** `self_confusion_survives_negation`

  The clean engine models queued conditions and the attack self-condition (`InflictSelf`, which
  ignores immunity and negation). A direct-write "confuse your own Active" Gear is not modelled;
  an original card set that wants one needs a new effect that applies at once and checks immunity.

---

## 6. Damage (R-DMG)

### R-DMG-01: Order of the damage calculation for a direct attack
- **Rule.** An attack's direct damage to the defending Active is computed in this fixed order:
  1. Base damage.
  2. The attacker's own doubling effect.
  3. Weakness: ×2.
  4. Resistance: −30.
  5. +10 for each +10 Gear on the attacker.
  6. −20 for each −20 Gear on the defender.
  7. The defender's prevention and reduction (R-DMG-09).
  8. Clamp to 0.

  The value is clamped **only** at the end. The pipeline is wrapped by a prevention check before the
  calculation (R-DMG-12) and a coin hook after it (R-DMG-13).
- **Parameters.** ×2 is one shift. −30 is `$FFE2`. The Gear counts are multiplied by 10 and by 20.
  The clamp tests the 16-bit sign bit. Example: base 10, resisted, with +10 attached, gives
  10 → −20 → −10 → 0.
- **Status.** CONFIRMED
- **Evidence.** `00:18F4-196D` (the only caller is `00:171A`), `00:19C9-19F5`.
- **Test.** `damage_order_weakness_then_resistance_then_gears`, `resisted_10_with_plus10_is_zero`

### R-DMG-02: Zero base damage skips all modifiers
- **Rule.** An attack whose damage word is 0 deals 0, with no modifiers. Only with the
  ignore-weakness-and-resistance flag set would a 0 word still get the Gear cards and the defender's
  effects, which never occurs.
- **Status.** CONFIRMED. The second zero check (`00:191B`) never fires on its own, because the
  doubling (`31D4`) only doubles a nonzero word (`31F2-31F4`). The real edge is the ignore flag: bit
  15 on a 0 word (`$8000`) passes the first test at `18FD`, and after `res 7` (`190D`) it jumps to
  `1953`, so 0 base plus one +10 Gear would give 10. The only bit-15 setters (`0B:6758`,
  `0B:6870`) belong to attacks with fixed damage. The clean engine returns 0 for every 0 base.
- **Evidence.** `00:18F8-1902`, `00:191B-191D`.
- **Test.** `zero_base_damage_ignores_weakness_and_plus10`

### R-DMG-03: Where the type for weakness and resistance comes from
- **Rule.** Weakness and resistance compare the attacker's current colour with the defender's
  weakness and resistance sets.
  - The defender's changed weakness or resistance is used when it is nonzero, with no gate.
    Otherwise the printed value is used.
  - The attacker's changed colour (from a Power) is used only while that Power is working. If the
    attacking Active has a condition, or a power blocker is in play, its printed colour is used.
  - A Gear-as-Basic Hexon counts as colour index 6.

  Weakness ×2 is applied before resistance −30.
- **Parameters.** Type mask table `80 40 20 10 08 04 02 01`. Changed colour is `+D4` bit 7, gated by
  `34A7`. `+E9` and `+EA` override the card's weakness and resistance.
- **Status.** CORRECTED. The original claim missed the gate on the changed colour.
- **Evidence.** `00:36AE-36DF`, `00:36E7-3713`, `00:197A`.
- **Test.** `changed_weakness_overrides_printed`, `weak_and_resistant_same_type_x2_then_minus30`

### R-DMG-04: Weakness and resistance apply only to direct damage on the Active
- **Rule.** Effect damage (to the Bench, or to either Active through an effect) never uses weakness
  or resistance.
  - Effect damage to an **Active** adds the attacker's +10 Gear cards, even when it comes from a Power.
  - Effect damage to **any** slot subtracts the −20 Gear cards on the damaged Hexon, except Power
    damage.
  - Effect damage to the Active also goes through the defender's reductions. It is cancelled
    entirely while the attack-prevention flag is set.
  - After the clamp, unless the damage came from a Power or a power blocker is in play:
    - a damaged Benched Hexon's own reduction Power still applies (prevent at ≥30, or halve);
    - then, for **any** slot, a holder of the "protected from awakened attackers" Power takes 0 when
      the attacker is awakened and the damage is not to the attacker's own side;
    - then, for any slot, a holder of the coin-prevention Power (R-DMG-13) flips a coin, even when
      the damage is already 0; heads makes it 0.
- **Parameters.** `00:1A53`. The target slot goes to `ccf1`. `ccb7 == 4` means Power damage. The
  clamp is at `1AB8`. The post hook `00:32AE` runs for every slot: blocker → return; Bench →
  `3252`; then `3418` (`ccca == $A0`, `ccec == 0`, attacker card `ccc9` with stage ≠ 0 → `cccd = 5`)
  and `3441` (`ccca == $96`, `CheckSlotPowerUsable(ccf1)`, coin, heads → `cccd = 4`); either one
  gives `de = 0`. Side effect: the `cccd` code they set drops later queued conditions on the
  defender, unless another `1A53` call clears it again (R-DMG-12).
- **Status.** CORRECTED. The original claim missed the +10 on Power damage, the post-clamp Bench
  Power, and the two Power checks for every slot. Runtime: `00:1A53` with `b = 1`, `de = 10`: a Bench
  `$96` with a heads coin gave `de = 0`, `cccd = 4`; a Bench `$A0` against an Awaken 1 attacker gave
  `de = 0`, `cccd = 5`, and against a Basic `de = 10`.
- **Evidence.** `00:1A53-1AEC`, `00:32AE-32CD`, `00:3418-346D`, `0B:4117-412D` (the Bench helper).
- **Test.** `bench_effect_damage_ignores_weakness`, `bench_minus20_gear_reduces_effect_damage`,
  `bench_power_hooks_on_effect_damage`

  The clean engine applies both Power checks. It sets the negation only when the defending Active
  itself is protected, and keeps it for the whole attack (see R-DMG-12).

### R-DMG-05: Self-damage uses the attacker's own modifiers
- **Rule.** Damage a Hexon deals to itself (the confusion hit, or recoil) uses its **own**
  weakness and resistance against its **own** colour, then its own +10 and −20 Gear cards, then the
  clamp. Its substatus modifiers are skipped. The prevention flag is saved and forced to 0 during
  the self-hit, so self-damage cannot be prevented.
- **Parameters.** Confusion hit base 20. `18BC → 1982`, with no turn swap.
- **Status.** CONFIRMED
- **Evidence.** `00:1788-179D`, `00:18BC-18F0`, `00:1982-19C8`. `18B5` (DealRecoilDamage) has 17
  static call sites, all in bank `0B`: one inside a Power routine (`0B:5381`) and one inside the
  copy-attack routine (`0B:6DA8`). DealSelfDamage `18BC` is reached only from the confusion hit
  (`00:179D`). Self-damage passes through `01:74C2` and `01:7516` (`rst $18` at `18CA` and `18E5`) and
  sets `ccca = ccc9` while it runs.
- **Test.** `confusion_self_hit_weak_to_own_type_takes_40`, `confusion_self_hit_resists_own_type_takes_0`

### R-DMG-06: HP storage and the knock-out test
- **Rule.** Each Hexon in play stores its remaining HP as raw points (one byte). There are no
  damage counters. Damage is subtracted, and HP is set to 0 instead of going negative. A Hexon is
  knocked out **exactly** when its HP is 0.
- **Parameters.** `+C8+slot`. `00:19F6` sets carry when the Hexon is still alive.
- **Status.** CONFIRMED
- **Evidence.** `00:19F6-1A0B`. `01:7074`, `01:70A4`, `01:6FB5` and `01:6FD0` all test only the HP byte.
- **Test.** `damage_equal_to_hp_knocks_out`, `overkill_clamps_hp_to_zero`

### R-DMG-07: Halving rounds down to 10
- **Rule.** A halving effect rounds down to a multiple of 10: 30 → 10, 50 → 20, 60 → 30. Every built-in
  constant is a multiple of 10.
- **Parameters.** `e>>1`, then −5 if the result is odd. This is only correct up to 255, which covers
  all values that occur. HalveDamageRoundTo10 `00:3281` is `sla d; rr e`: it shifts D **left**, so
  for 256 and up the result is wrong (300 = `$012C` becomes `$0296` = 662). A negative input
  (`D = $FF`) stays negative and is clamped later. SubtractHP `00:19F6-1A02` floors HP only when bit 7
  of `(0 − D − borrow)` is set, so a damage high byte ≥ `$81` skips the floor and HP wraps. Neither
  happens with real data; the clean engine uses plain integers.
- **Status.** CONFIRMED
- **Evidence.** `00:3281-328E`, `00:32A0`.
- **Test.** `halve_damage_rounds_down_to_ten`

### R-DMG-08: The attacker's doubling comes before weakness
- **Rule.** The attacker's "next attack does double damage" state doubles the damage before
  weakness. With weakness the damage is ×4, then −30. The state has two parts. The attack sets a
  pending mark on its own Active. At the start of the owner's next turn the mark becomes "this
  turn's attacks are doubled", which then applies to every attack of that turn, including another
  use of the doubling attack itself (which sets the mark again). At the end of a turn the doubling
  is dropped unless the mark was set again that turn. Both parts are Active effects, so they are lost
  if the Active leaves (switch, awaken) before they are used.
- **Parameters.** The pending mark is `+E7 = $19`. The doubling is `+EB` bit 0, read inside `00:31D4`.
  `00:35A6-35AE` (start of turn) sets `+EB` bit 0 when `+E7 == $19`. `00:35C6-35C9` (end of turn)
  keeps bit 0 only while `+E7 == $19`.
- **Status.** CORRECTED. The original claim did not say how the state carries over, so a doubling
  attack used on the doubled turn was not doubled.
- **Evidence.** `00:31D4-31F9`, `00:359D-35B0`, `00:35B1-35CB`.
- **Test.** `double_damage_then_weakness_then_resistance`, `double_next_attack_applies_on_next_own_turn`,
  `double_next_attack_reused_on_doubled_turn`

### R-DMG-09: The defender's prevention and reduction
- **Rule.** After weakness, resistance and both Gear cards, these steps run in order:
  1. If the attack-prevention flag is set, damage becomes 0.
  2. Otherwise the defender's single "until next turn" effect applies: full prevention, −10, −20,
     "prevent if below 40", or halve. These are one byte, so only one can be active.
  3. Only if the defender has none of those effects, its own reduction Power applies: prevent if
     damage ≥ 30, or halve. That Power is gated by the conditions and the blocker check, and does not
     apply to Power damage.
  4. Finally, a −20 or −10 that the defender placed on the attacker.
  5. Clamp to 0.

  A shield or a reduction from a Gear card is held apart and applies as well (R-GEAR-06). A Gear
  card's shield does not count as the step-2 effect: the reduction Power still applies, **before**
  that shield (after it, a cut hit could slip under "prevent if damage ≥ 30"), so a shield Gear
  never makes a hit worse. This part is a Sixfold rule.
- **Parameters.** Defender `+E7`: `$0F/$10/$11/$17` → 0, `$1E` → −10, `$13` → −20, `$0E` → 0 if
  < 40, `$15` → halve. Attacker `+E8`: `$03` → −20, `$07/$12` → −10.
- **Status.** CORRECTED. The steps exclude each other, and the reduction Power applies only when no
  `+E7` effect matched.
- **Evidence.** `00:3220-32AD`, `00:31FB-321F`, `00:324E`.
- **Test.** `defender_minus20_applies_after_weakness`, `a_gear_shield_keeps_the_reduction_power`

### R-DMG-10: Ignoring weakness and resistance
- **Rule.** An attack effect can mark its damage as unaffected by weakness and resistance. That
  damage still gets the doubling, both Gear cards, the defender's effects and the clamp.
- **Parameters.** Bit 15 of the damage word `ccbf/ccc0`.
- **Status.** CONFIRMED
- **Evidence.** `00:1909-1916`.
- **Test.** `ignore_wr_flag_skips_weakness_keeps_plus10`

### R-DMG-11: Flags for the damage message
- **Rule.** The engine records whether weakness and/or resistance was applied, for the UI.
- **Parameters.** `ccc7` bit 1 = weakness, bit 2 = resistance.
- **Status.** CONFIRMED
- **Evidence.** `00:193A/1951`, `06:51DD-51F2`.
- **Test.** `attack_result_reports_weakness_and_resistance_flags`

### R-DMG-12: Whole-attack prevention before the calculation *(verifier-found)*
- **Rule.** Before the before-damage phase, the defender's protection is checked. It is skipped for
  Powers and for attacks that do no direct damage. If the defender has a "prevent all effects of
  attacks" substatus, or a qualifying passive Power, the prevention flag is set. While the flag is
  set, direct damage is 0, effect damage to the defending Active is cancelled, conditions aimed at the
  defender are dropped, and the post coin hook is skipped. Effect damage to the defending Active
  re-runs the check, even for attacks without direct damage, and a match then also drops the
  conditions.
- **Parameters.** `00:33E9`: defender `+E7 ∈ {$0D,$14,$0C}` gives `cccd` 3/2/1. The Power hook
  `3418` gives 5. `00:1A53` returns at once for an Active target while `cccd ≠ 0` (`1A5C-1A63`);
  otherwise it zeroes `cccd` (`1A68`) and, for an Active target only, recomputes it (`1AB1`), so
  the code stays set for the rest of the attack.
- **Status.** CONFIRMED (verifier-found)
- **Evidence.** `00:170C`, `00:33E9`, `00:1A5C-1A63`, `00:1A68`, `00:1AB1`.
- **Test.** `prevention_substatus_negates_damage_and_effects`, `snipe_on_protected_active_without_direct_damage`

  **Source quirk, not copied.** `00:1A68` clears `cccd` on every effect-damage call that gets past the
  early return, Bench targets included, and never restores it. So a negated direct attack that also
  damages the Bench loses its negation after the first Bench hit, and later queued conditions on the
  defender then apply. Runtime: `00:1A53` with `b = 1`, `cccd = 3` left `cccd = 0`, and `00:346E`
  then returned no carry. The clean engine keeps the negation for the whole attack (a `RULES:
  R-DMG-12` comment marks this).

### R-DMG-13: Coin prevention after the calculation *(verifier-found)*
- **Rule.** After the damage is computed, a defender with a generic "flip: heads prevents the damage"
  Power flips a coin, if its Power is usable and the damage is not from a Power. The hook is skipped
  for attacks with no direct damage (`ccb7` bit 7) and when the attack is already negated
  (R-DMG-12). Otherwise it flips when the damage is nonzero, **or** a condition is queued, **or** the
  defender has a `+E8` effect (one this attack placed in phase 3, since `+E8` is cleared at the end of
  its owner's turn). Heads makes the damage 0, sets the prevention flag (so the queued conditions
  aimed at the defender are dropped) and clears the defender's `+E8`. Tails changes nothing.
- **Parameters.** `00:17FD-1836` PostDamageDefenderChecks: skip on `ccb7` bit 7 or `cccd ≠ 0`; flip
  when `de ≠ 0` (`17FD`), defender `+E8 ≠ 0` (`180C-1812`) or `ccd3 ≠ 0` (`1814-1818`). Heads:
  `3441` sets `cccd = 4`; `182C-1831` zeroes the defender's `+E8`; `de = 0`. All 7 mapped writers of
  `+E8` (through `0B:4149`) are phase-3 entries, so they run before this hook.
- **Status.** CORRECTED. The original claim had the coin only for nonzero damage and missed the
  `+E8` clear. Runtime (call_routine `00:17FD`, `de = 0`, `ccca = $96`): with `ccd3 = 1` and
  `C3E8 = 3` heads gave `cccd = 4` and `C3E8 = 0`; with an empty queue and `+E8 = 0` no coin; with
  `ccb7 = $80` no coin. `01:6E9E` with `cccd = 4` dropped the queued defender condition.
- **Evidence.** `00:17FD-1836`, `00:3441-3460`, `01:6E9E`, `0B:4149`.
- **Test.** `coin_prevention_power_heads_zeroes_damage`, `coin_prevention_heads_drops_status_on_zero_damage`,
  `coin_prevention_heads_clears_placed_effect`

### R-DMG-14: Retaliation hook *(verifier-found)*
- **Rule.** One generic retaliation Power has two hooks. Each deals a flat 10 with no modifiers.
  1. **Effect damage**, at once: when the holder takes nonzero effect damage in any slot, the other
     side's Active takes 10. Not for damage the attacker deals to its own side, not for Power
     damage, not while a blocker is in play, and for an Active holder only while its Power works.
  2. **Direct damage**, once per attack, after phase 4: for an attack with direct damage, if the
     total damage dealt to the defending Active (the direct damage plus effect damage to the Active)
     is nonzero and the defending Active's Power works, the turn player's **current** Active takes
     10. If a phase-4 effect switched the attacker, the Hexon switched in takes it.

  So an attack with 0 direct damage whose phase-4 effect hits the holder's Active triggers both,
  for 20 in total.
- **Parameters.** `00:32CE-3335` RetaliationHook (inside `00:1A53`): `de ≠ 0`, `ccec == 0` (not own
  side, set by the own-Bench routines `0B:673B-6745`, `0B:6764-676B`), `ccca == $7F`, no blocker,
  `ccb7 ≠ 4`, and for slot 0 `CheckActivePowerUsable`. `00:3632-3671` AfterDamageRetaliationCheck,
  called at `00:176D`: `ccca == $7F` (the defender at attack start, saved around phase 4 at
  `1760-176A`), `ccb7` bit 7 clear, `wDamageDealt ≠ 0` (low byte; effect damage to the Active adds to
  it at `00:1AC9`), the defender's Active Power usable, then 10 to the turn duelist's `+C8`.
- **Status.** CORRECTED (verifier-found). The original text called the second hook "similar" and
  did not say what it keys on or whom it hits. Runtime: after `00:14A8` swapped the attacker,
  `00:3632` subtracted 10 from the new Active (`C2C8`) and left the Benched attacker alone; with 0
  direct damage, `00:1A53` on a `$7F` Active hit the attacker for 10 and `00:3632` added another 10.
- **Evidence.** `00:32CE-3335`, `00:3632-3677`, `00:1760-176D`, `00:1AC9`.
- **Test.** `retaliation_power_deals_flat_10`, `own_bench_damage_does_not_retaliate`,
  `retaliation_after_phase_4_hits_current_active`

  The clean engine keys the second hook on the current defending Active being a working retaliator,
  where the source keys on the defender at attack start. They differ only if phase 4 switched the
  defender.

---

## 7. Awakening (R-EVO)

Awakening was called evolution before the rename; the rule IDs keep the `R-EVO` prefix.

### R-EVO-01: Awakening follows the "awakens from" name
- **Rule.** A Hexon card with stage ≠ 0 played from hand awakens an in-play Hexon whose
  **name** matches the card's "awakens from" name. There is no stage arithmetic. A stage-0 card always
  goes to the Bench.
- **Parameters.** Hand card `+0A/+0B` is compared with the in-play card's name `+03/+04`.
- **Status.** CONFIRMED
- **Evidence.** `01:44DF`, `00:135C-138F`.
- **Test.** `evolve_requires_matching_evolves_from_name`

### R-EVO-02: No Awakening on either player's first turn
- **Rule.** The settled flag is set at turn start only when the turn counter is ≥ 2, so neither
  player can awaken on their own first turn.
- **Status.** CONFIRMED
- **Evidence.** `01:4231` (`cp 2`), `01:71A3`, `01:7157/411A`.
- **Test.** `no_evolution_on_turns_zero_and_one`

### R-EVO-03: No Awakening on the turn a Hexon came into play
- **Rule.** A Hexon placed in play has its flags cleared. It can awaken only after the start of its
  owner's next turn. The two errors differ: "no matching Hexon" versus "matching Hexon, but not
  this turn". The flag moves with the Hexon when it switches slots.
- **Status.** CONFIRMED
- **Evidence.** `00:140C`, `00:137B`, `01:4540-4552`, `00:14A8`.
- **Test.** `cannot_evolve_creature_benched_this_turn`, `no_evolvable_vs_not_this_turn_errors_differ`

### R-EVO-04: Only one Awakening per Hexon per turn
- **Rule.** Awakening clears the slot's flags, so the same Hexon cannot awaken again that turn.
  Going from Basic to Awaken 2 normally takes two turns.
- **Status.** CONFIRMED
- **Evidence.** `00:133C`.
- **Test.** `cannot_double_evolve_same_turn`

### R-EVO-05: No limit on Awakenings per turn
- **Rule.** Different eligible Hexons may each awaken once in the same turn. There is no counter
  across the turn.
- **Status.** CONFIRMED
- **Evidence.** `01:7193`, `01:4528-4583`, `00:1307-1359`.
- **Test.** `multiple_creatures_evolve_same_turn`

### R-EVO-06: Damage carries over
- **Rule.** New HP = current HP + (new max − old max), so the damage taken stays the same.
- **Parameters.** 8-bit arithmetic with no clamp.
- **Status.** CONFIRMED
- **Evidence.** `00:132C-133B`.
- **Test.** `evolve_keeps_damage`

### R-EVO-07: Attached cards and the Awakening stack stay
- **Rule.** Attached energy and Gear cards stay with the Hexon. The earlier stage cards stay
  underneath in the same slot and go to the discard pile with it. Awakening does not reset the
  attached-Gear counters.
- **Status.** CONFIRMED
- **Evidence.** `00:1311-1327`, `00:1437`. The Bench path zeroes `E0/DA` at `00:1418`, and the awaken path
  does not.
- **Test.** `evolve_keeps_attached_energy` (also checks the attached Gear cards and their count)

### R-EVO-08: Awakening clears the slot's flags, and clears the Active's conditions
- **Rule.** For any slot, awakening clears all the slot flags (settled, Power-used, once-while-in-play)
  and the changed colour, and writes the new stage. So a once-while-in-play attack (R-EFFECT-05) is
  usable again after awakening. For the Active only, all conditions and effects are cleared as well
  (R-STATUS-12). The player-wide Gear lock is not cleared.
- **Parameters.** EvolveCreatureNoCheck zeroes the whole `+C2` byte (`00:133C`: bit 7 settled, bit 5
  Power used, bit 6 once-while-in-play) and `+D4` (`00:1342`).
- **Status.** CONFIRMED
- **Evidence.** `00:133C`, `00:1342`, `00:13C6`, `00:134D`.
- **Test.** `evolve_active_clears_conditions`, `evolve_bench_keeps_slot_state`

### R-EVO-09: Awakening-lock Power
- **Rule.** While a Hexon with a generic Awakening-lock Power is in play on either side, nobody
  can awaken, whether from hand or through the stage-skip Gear. The holder counts as in play when
  it is on the Bench, or when it is the Active without Confused, Asleep or Paralyzed. The lock is
  lifted while a power blocker is in play, using the same counting rule. The "nothing to awaken" and
  "not this turn" errors take priority over the lock. That priority is judged over the whole play
  area: EvolveFromHand `01:4528` scans every slot first, shows "none" or "not this turn" only if no
  slot works, then checks the lock (`01:455A`), and only then opens the target picker. The clean
  engine judges the one slot the player named, so with a lock up and another slot eligible it
  reports "no matching Hexon" where the source reports the lock. Both refuse the play.
- **Parameters.** `00:356E` is blocked when `count($8D) > 0` and `count($27) == 0`.
- **Status.** CORRECTED. The verifier refined how the blocker is counted.
- **Evidence.** `00:356E`, `00:34C0`, `00:34DC`, `01:455A`, `0B:76B8`.
- **Test.** `evolution_lock_power_blocks_evolution`, `evolution_lock_inactive_when_holder_asleep`

### R-EVO-10: Stage-skip Gear (optional effect)
- **Rule.** A Gear card effect may put an Awaken 2 from hand directly onto a settled Basic. The Basic's
  name must match the awakens-from name of the Awaken 1 that the Awaken 2 awakens from. The usual
  eligibility rules and the Awakening lock still apply. The normal awaken body runs, and the stage is
  then recorded as 3. Stage value 3 means "a skipped Awaken 1": such a Hexon, when it falls back,
  returns to the Basic.
- **Status.** CONFIRMED
- **Evidence.** `0B:76B3-7716`, `00:1390`, `00:2E84`, `01:70F2` / `01:713B` (the fall-back reads 1 and 3
  alike, see §15).
- **Test.** `stage_skip_gear_requires_settled_basic`

### R-EVO-11: Awakening refreshes a once-per-turn Power *(verifier-found)*
- **Rule.** Awakening zeroes the Power-used bit, so the newly awakened Hexon may use its own
  once-per-turn Power in the same turn.
- **Status.** CONFIRMED (verifier-found)
- **Evidence.** `00:133C` (C2 = 0), `0B:4D0D`, `0B:4D69`.
- **Test.** `evolved_creature_may_use_power_same_turn`

### R-EVO-12: Fall-back effect *(verifier-found)*
- **Rule.** A fall-back effect sets HP to (the lower stage's max − damage), clamped at 0, restores the
  lower stage, clears the Active's conditions, and clears the slot flags. A Hexon that fell back cannot
  awaken again that turn. Where the removed stage goes depends on the effect:
  - the fall-back **attack** (`0B:5D17-5D2E`) puts it into its owner's hand;
  - the fall-back **Gear** (`0B:7C99-7CCC`) makes a Hexon fall back on the player's own side, puts the
    removed stages into the discard pile, then runs the knock-out handler (`01:6EF6`).

  The clean engine always returns the removed stage to its owner's hand, for attacks and Gear cards
  alike (an engine choice, marked by a `RULES: R-EVO-12` comment).
- **Status.** CONFIRMED (verifier-found)
- **Evidence.** `0B:4431-4475` (DevolveEffect `0B:4431`, DevolveClearSlotState `0B:445D`),
  `0B:5D17-5D2E`, `0B:7C99-7CCC`.
- **Test.** `devolve_keeps_damage_and_clears_flags`

### R-EVO-13: The awaken target picker *(verifier-found)*
- **Rule.** Choosing an invalid awaken target sends the player back to the picker. A Hexon
  placed from hand starts at stage 0.
- **Status.** CONFIRMED (verifier-found)
- **Evidence.** `01:4572`, `01:44F7`.
- **Test.** `evolve_invalid_target_rejected`

---

## 8. Knock-outs, prizes and winning (R-KO)

### R-KO-01: One prize per knocked-out Hexon
- **Rule.** For each of the opponent's in-play Hexons at 0 HP (Active or Bench), the player takes
  one prize. A knocked-out Gear-as-Basic gives no prize. A player cannot take more prizes than
  remain. Prizes go to the hand one at a time. There are no multi-prize Hexons.
- **Parameters.** The count goes to `ccce` (`01:7074`). The picking loop stops at count 0 or at
  `+EC == 0`.
- **Status.** CONFIRMED
- **Evidence.** `01:7074-70A3`, `01:5807-583C`, `02:4AAC-4B5A`.
- **Test.** `double_ko_gives_two_prizes`, `prizes_capped_at_remaining`, `gear_as_basic_ko_gives_no_prize`

### R-KO-02: Choosing prizes
- **Rule.** A human chooses **which** remaining face-down prize slots to take. The AI picks at random
  among the remaining ones.
- **Status.** CONFIRMED
- **Evidence.** `02:4AAC` (cursor over the set bits), `05:41E5-421D`.
- **Test.** `take_prize_by_slot_must_be_remaining`

### R-KO-03: When knock-outs are checked
- **Rule.** The knock-out handler runs once, after the whole attack has resolved: damage, the
  after-damage effects (recoil, Bench damage), and queued conditions. So knock-outs on both sides,
  including the attacker knocking itself out, are handled together. It also runs after the confusion
  self-hit, after effects that deal damage outside an attack, and once at the end of between-turns
  processing.
- **Status.** CONFIRMED
- **Evidence.** `00:1764-177D`, `00:17A3`, `01:6CED`, `0B:58FF/6789/7CCC`.
- **Test.** `recoil_ko_and_defender_ko_resolved_together`, `confused_tails_self_ko_gives_opponent_prize`

### R-KO-04: Order inside the knock-out handler
- **Rule.** With T as the turn player:
  1. Counter-KO (R-KO-09).
  2. Clear effects tied to a Hexon that was knocked out (R-KO-10).
  3. T takes prizes for N's knocked-out Hexons.
  4. T may win early (R-KO-07).
  5. Otherwise N takes prizes for T's knocked-out Hexons.
  6. T may lose early.
  7. N replaces its Active if it was knocked out, then T does.
  8. If any win bit is set, the result is looked up in the table.

  **In every case**, including the early exits, all 0-HP Hexons with their attached cards go to the
  discard pile (T's first, then N's), and both play areas are compacted.
- **Parameters.** The discard path `6F5F-6F70` runs on every path.
- **Status.** CORRECTED. Discarding always happens. It is not an alternative to deciding the result.
- **Evidence.** `01:6EF6-6F7D`, `01:6FB5`, `00:1442-145C`, `00:1483`.
- **Test.** `ko_turn_player_takes_prizes_first_opponent_replaces_first`

### R-KO-05: Replacing a knocked-out Active
- **Rule.** A player whose Active is at 0 HP must immediately choose a new Active from Benched
  Hexons with HP above 0. The choice cannot be cancelled. If none exists, that player has no
  Hexons (a win condition for the opponent).
- **Status.** CONFIRMED. The default AI never picks a 0-HP Hexon (AIDefaultReplaceHandler
  `05:4683 → AIScoreSwitchIn` scores it 0). The scripted practice AI (opponent index 0, replacement
  entry `05:47E7`) looks for two fixed card IDs on the Bench (`05:55EF`) or falls back to slot 1 with
  no HP check while the turn counter / 2 < 7, so it can pick a 0-HP slot (runtime: `00:2B52` with
  `cc0e = 0` returned the 0-HP slot, with `cc0e = 5` the live one). The engine validates every AI
  replacement anyway.
- **Evidence.** `01:6FD0-7034`, `01:5FF6-6024`, `01:60BD-60C7`.
- **Test.** `ko_active_must_be_replaced_by_live_bench`, `no_live_bench_means_no_creatures`

### R-KO-06: Result table
- **Rule.** Each player can meet two conditions in a knock-out step:
  - (a) they took their last prize;
  - (b) the opponent's Active is knocked out and the opponent has no live Bench.

  Result = sign((T's conditions) − (N's conditions)). A positive value means T wins, a negative
  value means T loses, and equal nonzero counts mean a draw, which leads to sudden death.
- **Parameters.** `ccee = pT<<3 | pO<<2 | nO<<1 | nT`. Table `01:6F7F` =
  `00 02 01 03 02 02 03 02 01 03 01 01 03 02 01 03`.
- **Status.** CONFIRMED. All 16 entries were checked.
- **Evidence.** `01:6F58-6F7C`, `01:6FA3-6FB4`, `01:4161-4197`.
- **Test.** `last_prize_but_own_active_ko_no_bench_is_draw`, `both_take_last_prize_is_draw`,
  `result_table_matches_all_sixteen_entries`

### R-KO-07: Early win and early loss
- **Rule.** If T takes its last prize, still has a Hexon with HP above 0, and N cannot also finish
  its prizes in this step, T wins at once. T still picks its deciding prizes the normal way (a human
  with the prize cursor, the AI at random). N's prizes are only removed from the count: no card goes to
  N's hand, and the mask keeps the lowest slots, so the highest go first. No replacements happen. If
  only N finishes its prizes and N still has a live Hexon, T loses at once. On the full table path
  both replacements are still asked for before the result. The result always matches the table, so
  an engine may use the table path every time. The knock-out discard still happens.
- **Status.** CONFIRMED. Runtime (T one prize left, both Actives knocked out): the human prize cursor
  `02:4AAC` ran, then `01:720E` lowered N's `+EC` from 3 to 1 while N's prize cards kept location `$08`
  and N's hand count stayed the same; `cc07 = 1`.
- **Evidence.** `01:6F03 → 01:7052 → 01:5807` (TakeKOPrizes, TakePrizes), `01:6F09-6F4A`, `01:6F4C`,
  `01:720E-7226` (DeductPrizesSilently, from PrizeMaskTable), `01:70A4`, `02:4AAC`.

  The clean engine, once the duel is decided, takes the first face-down prizes of both players into
  their hands with no pick and asks for no replacement. The duel is over, so only the final hand and
  prize counts differ (a `RULES: R-KO-07` comment marks this).
- **Test.** `early_win_matches_table_result`

### R-KO-08: Knock-outs between turns
- **Rule.** A poison knock-out between turns uses the same handler. The player whose turn just ended
  counts as T: that player takes prizes first and replaces second.
- **Status.** CONFIRMED
- **Evidence.** `01:6C7D-6CF0`, `01:411A-4128`.
- **Test.** `between_turns_double_poison_ko_turn_ender_takes_prize_first`

### R-KO-09: Counter-KO effect
- **Rule.** If N's Active was given a "counter-KO" effect during its own last turn and is knocked out
  during T's turn while T's Active survives, T's Active is knocked out too. This is checked in every
  knock-out check during a turn: after an attack, after a confusion self-hit, and after a damaging
  Power or Gear. It is checked before prizes and is not checked between turns. The effect lasts
  through the opponent's turn, because `+E7` is cleared at the start of its owner's turn. It hits T's
  Active, which is not necessarily the Power holder.
- **Parameters.** N's `+E7 == $16`. HandleKnockOuts `01:6EF6` starts with HandleCounterKnockOut
  `00:35F2`; between-turns `01:6CED` calls the entry after it, `01:6EF9`.
- **Status.** CORRECTED. The original text limited it to the attacker's attack. Runtime: the
  damage-moving Power (`0B:58BB`) with N's `+E7 = $16` knocked out N's Active and set T's Active HP
  to 0 at `00:3612`, caller `01:6EF9` inside the `01:6EF6` run.
- **Evidence.** `00:35F2-362E`, `00:359D`, `0B:58FF`, `0B:6789`, `0B:7CCC`, `00:1779`, `00:17A3`
  (all → `01:6EF6`), `01:6CED` (→ `01:6EF9`).
- **Test.** `counter_ko_effect_knocks_out_attacker`, `counter_ko_also_after_gear_or_power_damage`

### R-KO-10: Knock-out clears linked effects
- **Rule.** When one side's Active is knocked out, these values in the other side's `+E8` are
  cleared: 3, 5, 6, 7 and `$12` (effects that depended on it). The third attack-lock code `$0B`
  (R-TURN-05; set by `0B:6312-6318` on a coin) is not in that set, so that lock outlives the
  knock-out of the Hexon that placed it.
- **Status.** CONFIRMED. The clean engine's single attack lock is always linked (it models codes 5
  and 6); an unlinked lock would need its own effect.
- **Evidence.** `01:6F8F-6FA2`, `00:357E-359C`.
- **Test.** `ko_clears_effects_placed_by_defender`

---

## 9. Deck and zones (R-DECK, R-ZONE)

### R-DECK-01: Exactly 60 cards
- **Rule.** A deck is legal only with exactly 60 cards.
- **Status.** CONFIRMED
- **Evidence.** `02:5545` (`cp $3C`), `00:0FD7-100D`, `01:71C5`.
- **Test.** `deck_must_have_exactly_sixty`

### R-DECK-02: At least one Basic
- **Rule.** A deck needs at least one Basic Hexon. Gear-as-Basic cards do not count.
- **Status.** CONFIRMED
- **Evidence.** `02:5674`, `02:556F-557D`.
- **Test.** `deck_without_basic_rejected`

### R-DECK-03: At most 4 cards with the same name
- **Rule.** A deck may hold at most 4 cards that share a **name**. Different versions with the same
  name count together. Basic energy is exempt. The special 2-unit energy, Gear cards and Hexons are
  limited.
- **Parameters.** Limit `cfd9 = 4`. The exemption test is exactly: type `$0E` (the special energy)
  is counted; otherwise any type with bit 3 set is exempt, which is `$08-$0D` (basic energy) in
  practice. The limits are a 2-byte record copied by `02:4D9F` into `cfd8/cfd9`: the deck editor's
  record `02:4DAB` is 80 cards while editing and 4 copies.
- **Status.** CONFIRMED
- **Evidence.** `02:5D9F-5DDA`, `02:5DA5-5DAD`, `02:5D4D`, `02:4D9F`, `02:4DAB`.
  - A second caller (`02:61E7`, the tail of `02:61D1`, called only from `02:6F67`) loads record
    `02:61F1 = 3C 3C` (60 cards, 60 copies). That is the card-sending picker (it follows the
    send-procedure texts `$0287-$0289` and the "cards chosen to send" header `$032E`, then copies the
    list to wTempCardList and calls `01:7619`), not a deck builder, so it never makes a duel deck. The
    rule for duel decks stays 4. Runtime: `02:4D9F` with `HL = 61F1` wrote `3C 3C`, with `HL = 4DAB`
    wrote `50 04`.
- **Test.** `max_four_copies_by_name`, `basic_energy_unlimited`, `special_energy_limited_to_four`

  In the clean engine every card name belongs to exactly one card id (`validate_cards` rejects a
  duplicate name), so counting by name and by id agree; "different versions with the same name"
  cannot occur in a valid card set.

### R-DECK-04: One copy of a one-per-deck card
- **Rule.** A card marked one-per-deck (`CardDef::limit_one`) may appear once in a deck; a second copy is
  `DeckError::OnePerDeck`, and the deck editor refuses to add it. Every card whose Power locks the duel
  (`Blocker`, `EvolutionLock`) carries the mark (`validate_cards`). This takes the place of R-DECK-03's 4 for
  those cards.
- **Status.** DESIGN (original rule, not in the reference ROM; `docs/SET_DESIGN.md` §6.1).
- **Test.** `one_per_deck_card_limited_to_one`, `validate_cards_checks_evolution_chain`

### R-ZONE-01: Bench limit and placing a Hexon
- **Rule.** A player can have at most 6 Hexons in play: 1 Active and 5 Benched. This is enforced
  for playing from hand, for setup placement and for effects. A newly placed Hexon has full HP, its
  flags cleared (so it cannot awaken this turn), and its stage recorded. If it goes to slot 0, its
  conditions and Active effects are cleared (`00:13C6`: `+F0`, `+E7..+EA`, `+EB` bit 0, `+F2..+F9`;
  the player-wide Gear lock stays). The new slot is the old in-play count (`+EF`), so slot 0 is
  used only when nothing is in play.
- **Status.** CONFIRMED
- **Evidence.** `00:13EA` (`cp 6`), `00:142E → 00:13C6`, `01:44E5`, `01:4D68`, `0B:631C/6325/74B3`.
- **Test.** `bench_full_rejects_basic`

### R-ZONE-02: No hand-size limit
- **Rule.** There is no hand-size limit and no discard at the end of the turn.
- **Status.** CONFIRMED
- **Evidence.** `00:1088`. A full ROM sweep found the hand count compared to constants only in AI and
  effect-cost code.
- **Test.** `no_hand_limit_at_end_of_turn`

### R-ZONE-03: Shuffling
- **Rule.** A shuffle permutes only the cards still in the deck. Drawn and prize cards are untouched.
  The source uses a naive swap shuffle. The clean engine may use Fisher–Yates; the multiset must be
  preserved. Effects that search the deck shuffle afterwards.
- **Status.** CONFIRMED
- **Evidence.** `00:1021`, `00:11E4`, `00:0843`, `0B:40BD` (21 call sites).
- **Test.** `shuffle_preserves_deck_multiset`

### R-ZONE-04: Searching and returning to the deck
- **Rule.** Searching removes one specific card. The rest keep their order, and the card waits in
  limbo until an effect places it. A card can also be returned to the top of the deck. A search
  cannot be declined while a matching card exists: B is refused and the list reopens. With no match
  the search may end empty (when nothing matches, the source first says so and offers to view the
  deck).
- **Parameters.** Location byte bit 6 is the limbo state: DrawCardFromDeck sets the location to
  `$40` (`00:1045`), RemoveCardFromDeck does `set 6` (`00:1071`), AddCardToHand sets it to `$01`
  (`00:1090`).
- **Status.** CONFIRMED. Runtime (the energy-search attack, list `06:4D67`, phase 5 `0B:687B`): with
  B forced at the deck list (`01:55F2` carry) and basic energy in the deck it never returned (the
  list reopened 76 times through `00:374B`); with no match it returned with `FFA1 = $FF` (nothing
  taken). Other search Gear cards were not probed.
- **Evidence.** `00:1061`, `00:104D`, `00:1045`, `00:1071`, `00:1090`, `0B:42EC`, `0B:687B-68CD`.
- **Test.** `search_deck_removes_exact_card`

### R-ZONE-05: Discard pile
- **Rule.** The discard pile is an ordered public list, and new cards go on top. Only cards in hand
  can be discarded from hand. A knocked-out Hexon goes there with every card in its slot (all
  stages, energy and Gear cards). In the source these are added in deck-index order (`00:1442-145C`
  loops locations 0..`$3B`). The order within a single knock-out is not a rule; the clean engine
  discards the stack, then energy, then Gear cards. The play area is then compacted, starting from
  slot 0. Effects can take specific cards back from the discard pile.
- **Status.** CONFIRMED
- **Evidence.** `00:10D2`, `00:10C5`, `00:1442-145C`, `00:1490`, `00:10E7`.
- **Test.** `ko_stage1_with_two_energy_discards_four_cards`

---

## 10. Gear and the effect framework (R-GEAR, R-EFFECT)

### R-GEAR-01: No limit on Gear cards
- **Rule.** Any number of Gear cards may be played in the main phase, on any turn including the first.
  The turn continues afterwards.
- **Status.** CONFIRMED
- **Evidence.** `01:4463-4478`, `01:7193`. `00:1859` never reads `cc06`.
- **Test.** `three_gears_same_turn_on_turn_zero`

### R-GEAR-02: How a Gear card is played
- **Rule.** A Gear card is played in this order:
  1. Lock check.
  2. Load the effect list.
  3. Phase 1 check. On failure an error is shown and the card stays in hand.
  4. Phase 2 selection. Cancelling returns to the menu, with the card still in hand.
  5. Phase 6 costs.
  6. Phase 5.
  7. Phase 3 main effect.
  8. Discard the card.
- **Status.** CONFIRMED
- **Evidence.** `00:1859-18A3`, `00:18A4`.
- **Test.** `gear_failed_precondition_stays_in_hand`

### R-GEAR-03: Discarded only if still in hand
- **Rule.** After resolving, a Gear card goes to the discard pile only if it is still in the hand. A
  Gear that its own effect moved (for example a Gear-as-Basic placed into play) stays where it
  is.
- **Status.** CONFIRMED
- **Evidence.** `00:10C5`.
- **Test.** `attached_gear_skips_discard` (the card its own effect attached stays where it is).
  `gear_as_basic_stays_in_play_after_resolving` covers placement only: in the clean engine a
  Gear-as-Basic is placed by `PlayBasic`, outside the Gear pipeline.

### R-GEAR-04: Gear lock
- **Rule.** An attack effect can stop the defending **player** from playing Gear cards. It lasts through
  that player's next turn and is cleared at the end of it. The lock is set even when the defender's
  protection negated the attack. The lock belongs to the player, so switching does not remove it.
- **Parameters.** N's `+EB` bit 1. Checked at `00:3560`. Cleared by `00:35B1` at `01:4108`.
- **Status.** CONFIRMED
- **Evidence.** `0B:500E`, `00:3560`, `00:35B1`, `05:437F`, `08:4139`.
- **Test.** `gear_lock_lasts_one_opponent_turn`

### R-GEAR-05: Attached damage-modifier Gear cards
- **Rule.** The +10 and −20 Gear cards stay attached. They are counted per slot and move with the
  Hexon. At every between-turns step, all of T's +10 Gear cards in play (Active and Bench) are
  discarded, so they last for the turn they were played. Then all of N's −20 Gear cards in play are
  discarded, so a −20 its owner attached survives the owner's own turn end and lasts through the
  opponent's following turn. Both discards run on the full path and on the no-conditions fast path.
- **Parameters.** DiscardPlusDamageGear `01:6CF1` zeroes T's `+E0..E5` and jumps to `00:1B73`
  with `DE = $00D8`; DiscardMinusDamageGear `01:6D03` zeroes N's `+DA..DF` (after `SwapTurn`) and
  jumps there with `DE = $00D9`. DiscardInPlayCardsWithId `00:1B73` scans all 60 card locations of
  that duelist and discards every in-play card (`loc & $10`) with that ID. Order: T poison / sleep /
  paralysis → T +10 → N poison / sleep → N −20 (`6CC7`, `6CE7`; fast path `6C70-6C79`).
- **Status.** CONFIRMED. Runtime (from `duel-free-main`, T = `$C2`): with T holding `$D8` cards on the
  Active and on Bench 1 and a `$D9` on the Active, and N holding one of each on its Active,
  `01:6C5C` (fast path) discarded T's two `$D8` and N's `$D9` and kept T's `$D9` and N's `$D8`; a
  second call with `ff98 = $C3` discarded the other two. The slow path (T paralysed) gave the same
  result through `6CC7 → 6CF1` and `6CE7 → 6D03`.
- **Evidence.** `01:6CF1`, `01:6D03`, `00:1B73`, `01:6C70-6C79`, `01:6CC7`, `01:6CE7`, `00:19C9/19DE`.
- **Test.** `plus10_gear_discarded_end_of_turn` (also a Benched slot), `minus20_gear_lasts_opponent_turn`

### R-GEAR-06: A Gear card's effect or shield is held apart
- **Rule.** What a Gear card places on the defending Active ("can't retreat", the accuracy flip,
  "attacks do 20 less damage", the Power hush) and the shield a Gear card sets are held apart from
  what attacks and Powers place and set. Neither replaces the other: after Padded Gloves, the same
  player's attack can place its own effect and the Gloves' reduction stays; two reductions add up.
  A Gear card only replaces what a Gear card of the same kind of effect placed (the second of two
  Padded Gloves adds nothing), and a newer shield Gear replaces an older one's shield. With both an
  attack's shield and a Gear's, the attack's applies first. Everything else is as for the attack's
  effects (R-TURN-03, R-RETREAT-04, R-KO-10), except that the coin prevention's heads (R-DMG-13)
  doesn't remove what a Gear placed.
- **Status.** Sixfold rule.
- **Test.** `padded_gloves_survive_the_attack_that_places_an_effect`,
  `a_gear_shield_and_an_attack_shield_both_apply`

### R-EFFECT-01: Effect-command framework
- **Rule.** Every attack, Power and Gear has a list of entries, each a phase byte plus a handler,
  ending with 0. The dispatcher runs the handler for the requested phase. A missing list or a
  missing phase counts as success. A handler signals failure or cancel with carry, optionally with an
  error.
- **Parameters.** Phases:

  | Phase | Meaning |
  |---|---|
  | 1 | Check (for a Power, marks it passive) |
  | 2 | Selection before the announcement |
  | 3 | Main / before damage |
  | 4 | After damage |
  | 5 | Selection or coin after the announcement |
  | 6 | Costs |
  | 7 | On placement |
  | 8 | AI target selection |
  | 9 | AI damage estimate |
  | 10 | AI |

  Only the first entry for a phase is used: EffectCommandLookup returns the first match and stops,
  so a list has at most one live handler per phase. The clean engine composes several primitive
  effects per phase by design, run in list order.
- **Status.** CORRECTED. The example list address and the call sites were fixed.
- **Evidence.** `00:2F90-2FE2`, `00:2FB5-2FDC` (EffectCommandLookup), list `06:48B8`.
- **Test.** `effect_phases_called_in_pipeline_order`

### R-EFFECT-02: Attack resolution pipeline
- **Rule.** An attack resolves in this order:
  1. Phase 1 check (failure: no attack, the turn continues). The defender's last-attack memory
     (`+F2..F9`) is cleared first (`00:1691 → 01:7227`).
  2. Accuracy coin from the attacker's own substatus. The result is cached for the turn, and tails
     ends the turn with no costs paid. Tails clears the defender's last-attack memory again
     (`00:1783 → 01:7227`), as does a confusion tails (`00:17A6`).
  3. Phase 2.
  4. Phase 6 costs.
  5. Confusion coin.
  6. Announcement.
  7. Phase 5. Its carry is ignored.
  8. Prevention check (R-DMG-12).
  9. Phase 3.
  10. Damage calculation.
  11. Coin prevention hook (R-DMG-13).
  12. Apply damage.
  13. Phase 4.
  14. Retaliation hook (R-DMG-14 hook 2): the turn player's current Active takes 10.
  15. Status queue.
  16. Knock-out handler.
- **Parameters.** The accuracy cache `cc0a` is reset per turn. `ccb7` bit 7 marks an attack with no
  direct damage. `ccb7 == 4` means a Power.
- **Status.** CONFIRMED
- **Evidence.** `00:1695-177D`, `00:33CB`, `00:33B7`, `00:33BE/33E2`.
- **Test.** `attack_pipeline_order`, `accuracy_coin_cached_for_turn`

### R-EFFECT-03: Coin flips
- **Rule.** Each coin is 50/50. A single flip returns heads as true. A multi-flip always flips all N
  coins and returns the number of heads.
- **Status.** CONFIRMED
- **Evidence.** `00:3034`, `00:3028`, `01:72EC-7328`, `01:7392-73AB`.
- **Test.** `flip_coins_counts_heads_with_seeded_rng`

### R-EFFECT-04: Reusable effect kinds
- **Rule.** The source builds effects from shared helpers. An original card set may reuse these:
  - apply a condition, always or on heads;
  - damage every Benched Hexon on a side, with no weakness or resistance;
  - heal the Active, capped at max HP, requiring some damage;
  - set or add to the damage;
  - protect itself next turn;
  - put an effect on the defender (can't attack, can't retreat, accuracy, disable one attack);
  - discard energy as a cost;
  - switch out the defender (with an empty opposing Bench, the attack still resolves and only the
    switch is skipped);
  - search the deck, draw, or recover cards;
  - change weakness or resistance;
  - fall back to the previous stage;
  - lock the opponent's Gear cards.
- **Engine extensions.** Built from the same helpers, for the original set: add damage per 10
  damage on the attacker or the defender; heal every own Hexon; attach a basic energy found in
  the deck to the acting Hexon, then shuffle (R-ZONE-03). Tests:
  `add_per_damage_counts_damage_on_self_or_defender`, `heal_all_heals_every_own_creature`,
  `attach_from_deck_puts_chosen_energy_on_self_and_shuffles`.
- **Bench extensions.** `AddPerBench { per, neutral_only }` adds `per` damage for each of the
  attacker's own Benched Hexons, counting only Neutral (colourless) ones with `neutral_only`, before
  weakness. `BenchFromDeck(find)` puts a matching Basic Hexon from the deck onto the Bench, then
  shuffles (R-ZONE-03); it is refused with a full Bench or an empty deck, and no on-play Power fires
  (R-POWER-06). `Find::Awakened` matches Awaken 1 and Awaken 2 cards only (R-ZONE-04). Tests:
  `add_per_bench_counts_benched_hexons`,
  `bench_from_deck_places_a_basic_and_refuses_a_full_bench`,
  `search_awakened_finds_only_awaken_cards`.
- **Hand and Bench trainers.** `Trade` swaps a Hexon card of the hand with a Hexon card of the deck,
  then shuffles (R-ZONE-03); it is refused unless those zones offer a swap
  of two different Hexon cards. `PickUp` returns a Benched Hexon's Basic to the hand and discards its other cards (R-ZONE-05); the Active is never an option and
  an empty Bench refuses it. `DrawPerPrizeTaken { base }` draws `base` plus one per prize the opponent
  has taken, stopping at an empty deck (R-TURN-02). Tests:
  `trade_swaps_hand_and_deck_hexons_and_shuffles`,
  `trade_with_only_the_same_card_is_refused_and_changes_nothing`,
  `pick_up_returns_a_benched_hexon_and_discards_its_cards`,
  `draw_per_prize_taken_adds_the_opponents_prizes`.
- **Status.** CORRECTED. The force-switch is a phase-5 selection, not a precondition, and healing
  targets slot 0.
- **Evidence.** `0B:4117`, `0B:4221`, `0B:425B`, `0B:4140`, `0B:4149`, `0B:6539`, `0B:500E`.
- **Test.** `bench_damage_ignores_weakness`, `heal_capped_at_max_hp`, `force_switch_with_empty_bench_still_attacks`

### R-EFFECT-05: Attack usable once while in play *(verifier-found)*
- **Rule.** An attack may be flagged "only once while this Hexon stays in play". The flag is set
  during the cost phase, so it counts even if the confusion coin fails. It survives turn changes and
  switching. Awakening or a new placement resets it.
- **Parameters.** `+C2` bit 6.
- **Status.** CONFIRMED (verifier-found)
- **Evidence.** `0B:6B1F`, `0B:6B2C`, `06:4DBA`.
- **Test.** `once_per_stay_attack_rejected_second_time`

### R-EFFECT-06: Copy one of the defender's attacks *(verifier-found)*
- **Rule.** An effect can run one of the defending Hexon's attacks through the same pipeline. It
  cannot copy the copying attack itself. The copied attack's phase-1 check and then its phase-2
  selection run for the copier. If the check fails, the copy is refused with that attack's error:
  nothing is paid and the player is back at the attack menu with the turn still going. The copied
  attack's energy cost is not required.
- **Parameters.** List `06:4E3D`: phase 1 → `0B:6D0B`, phase 2 → `0B:6D16` (the real entry;
  CopyDefenderAttack at `0B:6D20` sits inside an instruction), phase 8 → `0B:6D12`. `6D16` loads the
  chosen attack over `wSelectedAttack` (`00:1625`, 19 bytes), refuses one with the same effect list
  (text `$45`), runs its phase 1 (`0B:6D50`; carry → `6D4B` prints its error and returns carry), then
  its phase 2. `00:16D9 → 1781` returns to the menu.
- **Status.** CORRECTED (verifier-found). The phase-1 run was missing. Runtime: copying a defender
  attack whose phase 1 needs a non-empty deck, with `C2BA = $3C`, stopped at `0B:6D55` with carry and
  `HL = $00B1`; the run returned carry with `cc06` unchanged and no phase-6 call.
- **Evidence.** `0B:6D0B-6D7E`, `06:4E3D`, `00:1625`, `00:16D9`.
- **Test.** `copy_attack_runs_defender_effect_list`, `copy_attack_runs_copied_phase_one_checks`

  The clean engine leaves a failing attack out of the choice instead of refusing it after the pick.
  With nothing left to copy, the copying attack itself is refused (its own phase-1 check).

### R-EFFECT-07: Move damage between the opponent's Hexons
- **Rule.** `MoveDamage { amount }` moves up to `amount` damage from one opposing Hexon to another.
  It never knocks out: the receiving Hexon keeps at least 10 HP. It is moved, not dealt, so weakness,
  resistance, prevention and retaliation don't apply. A negated attack can't move damage to or from
  the defending Active. A Hexon the same attack knocked out can't be moved from, so it stays knocked
  out. As a Gear card or Power it needs damage that can move.
- **Status.** Sixfold rule, for Deep Seals.
- **Test.** `move_damage_moves_ten_and_stops_short_of_a_knock_out`

### R-EFFECT-08: Move energy between the player's Hexons
- **Rule.** `MoveEnergy` moves one energy, special energies included, from one of the player's Hexons
  to another. It is not the turn's energy attachment. As a Power it is used once a turn (R-POWER-04).
- **Status.** Sixfold rule, for Deep Seals.
- **Test.** `move_energy_power_works_once_a_turn`

### R-EFFECT-09: Reveal the opponent's hand
- **Rule.** `RevealHand` shows the opponent's hand to the player until the end of the current turn,
  cards drawn or played meanwhile included. It is meant for Gear cards and Powers: an attack ends the
  turn, so a reveal on an attack shows nothing.
- **Status.** Sixfold rule, for Deep Seals.
- **Test.** `reveal_hand_shows_the_opponents_hand_this_turn_only`

### R-EFFECT-10: Shuffle a Benched Hexon into the deck
- **Rule.** `BenchToDeck` shuffles one of the player's Benched Hexons, with its whole stack, energy
  and Gear cards, into the deck. The Active is never an option. As a Gear card or Power it is refused
  with an empty Bench.
- **Status.** Sixfold rule, for Deep Seals.
- **Test.** `bench_to_deck_shuffles_a_benched_hexon_never_the_active`

### R-EFFECT-11: Bench a Basic from the discard pile
- **Rule.** `BenchFromDiscard` puts one Basic Hexon from the player's discard pile onto their Bench
  with damage equal to half its HP, rounded down to 10 (a 50 HP Hexon gets 20). The player picks
  which. It is refused with a full Bench or with no Basic Hexon in the discard pile. The Hexon
  counts as just played (it can't awaken this turn) and no on-play Power fires (R-POWER-06).
- **Status.** Sixfold rule.
- **Test.** `bench_from_discard_returns_a_basic_with_half_its_hp_in_damage`,
  `bench_from_discard_refused_with_a_full_bench_or_no_basic`

### R-EFFECT-12: Order the top of the deck
- **Rule.** `Arrange(n)` shows the player the top n cards of their deck (at most 4; fewer if fewer
  are left) and they put them back in any order, without shuffling. The opponent is shown nothing.
  It can't be cancelled, and no later choice of the same effect list can be either. As a Gear card
  or Power it is refused with an empty deck. The order is asked before anything in the list
  resolves, so `Arrange` is a Gear card's first effect, never an attack's.
- **Status.** Sixfold rule.
- **Test.** `arrange_puts_the_top_four_back_in_the_chosen_order`, `arrange_on_a_short_deck`

---

## 11. Powers (R-POWER)

### R-POWER-01: Activating a Power
- **Rule.** The player chooses an in-play Hexon whose first ability is a Power.
  - A passive Power (one with a phase-1 entry) cannot be activated.
  - An activated Power runs, in order: the usability check, selection, then the effect. The source's
    usability checks test the once-per-turn bit first, then conditions and the blocker
    (CheckSlotPowerUsable), then the Power's specific checks (for example `0B:4D09-4D18`: `+C2 & $20`
    → error `$CA`, then `34A7`). The clean engine reports "blocked" before "already used"; which
    refusal is reported is not a rule.

  A Power has no cost phase, no confusion coin and no after-damage phase. It may be used on any turn
  before attacking, and it does not end the turn.
- **Status.** CONFIRMED
- **Evidence.** `01:6483-64BF`, `00:17AB-17D3`, `01:4392`.
- **Test.** `passive_power_not_activatable`, `power_does_not_end_turn`

### R-POWER-02: Conditions disable Powers
- **Rule.** See R-STATUS-05. Confused, Asleep or Paralyzed on the Active disables its Power. Poison
  does not.
- **Status.** CONFIRMED
- **Evidence.** `00:34A6-34B5` and 17 callers.
- **Test.** `asleep_active_power_refused`

### R-POWER-03: Power blocker and the "in play" counting rule
- **Rule.** While a power blocker is in play on either side, no other Power works, whether activated,
  passive or on-play. A copy counts as in play when it is on the Bench, or when it is the Active
  without Confused, Asleep or Paralyzed. Poison does not matter. The same counting rule applies to
  every "is Power X in play" test. The blocker does not block itself.
- **Status.** CONFIRMED
- **Evidence.** `00:34B7-34DB`, `00:34F6`, `00:15BE`.
- **Test.** `bench_power_blocker_stops_other_powers`, `asleep_active_blocker_does_not_block`

### R-POWER-04: Once per turn
- **Rule.** Most activated Powers can be used once per turn per Hexon. The flag moves with the
  Hexon when it switches slots. It is cleared at the start of the owner's turn, and also by
  awakening or by a new placement.
- **Parameters.** `+C2` bit 5. It is reset by `01:71A3`, which runs only from turn counter 2. That is
  harmless, because the bit starts at 0.
- **Status.** CONFIRMED
- **Evidence.** `0B:4D12/4DB1/4E5C/5808/62A5/6ADC` (checks), `0B:4D6E/4E0A/4E9F/58C2/62BB/6AF3`
  (sets), `00:14C2`. The colour-change Power (`0B:4D12` check, `0B:4D6E` set) is one of the six.
- **Test.** `once_per_turn_power_second_use_rejected`

### R-POWER-05: "Not on the turn it was played" (optional per Power)
- **Rule.** Some Powers also require the Hexon to be settled (in play since the start of its
  owner's turn). Such a Power is never usable on either player's first turn, because the settled
  marking is skipped while the turn counter is below 2.
- **Status.** CORRECTED. The verifier added the first-turn consequence.
- **Evidence.** `0B:5293-52AD`, `01:4231-4236`, `00:1410`, `00:1340`.
- **Test.** `settled_power_unusable_on_turn_played` (a Hexon in play before the turn starts:
  refused on turn 1, usable on turn 2)

### R-POWER-06: Powers that trigger on placement
- **Rule.** When a Hexon with a phase-7 Power is placed on the Bench **or awakens**, the effect
  fires automatically, unless a power blocker is in play. A blocker is not blocked by itself. When a
  blocker enters play, both sides' per-slot colour changes made by Powers are removed.
- **Parameters.** `00:3690` checks for the blocker ID `$27`, then `SwapTurn`, `call 36A0` (zeroes the
  opponent's `+D4..D9`), `SwapTurn`, and falls through into `36A0` again for the own side.
- **Status.** CORRECTED. The original claim missed the awaken trigger and the colour reset, and the
  reset covers both sides. Runtime: `00:3690` with a `$27` card and `C2D4.. = $81`, `C3D4.. = $82`
  zeroed both; with another card both stayed.
- **Evidence.** `00:1583-1611`, called from `01:451B` and `01:457F`. `00:3690/36A0`.
- **Test.** `on_play_power_fires_on_bench_and_evolve`, `blocker_entering_play_wipes_both_sides_colours`

### R-POWER-07: Passive Power kinds seen in the engine
- **Rule.** The engine core references these generic passive Powers:
  - free-attach (R-ENERGY-02);
  - retreat reducer (R-RETREAT-02);
  - Awakening lock (R-EVO-09);
  - condition immunity (R-STATUS-03);
  - damage reduction: prevent ≥30, or halve (R-DMG-09 / R-DMG-04);
  - whole-attack prevention (R-DMG-12);
  - coin prevention (R-DMG-13);
  - retaliation (R-DMG-14);
  - power blocker (R-POWER-03).

  The colour change (R-DMG-03) is not passive: it is an activated, once-per-turn Power (`0B:4D09`
  tests `+C2` bit 5; its effect `0B:4D5D` sets bit 5 and `+D4 = colour | $80`). Only the resulting
  override is gated by conditions and the blocker (`00:36AE`). The engine's fixture colour change is
  deliberately not once per turn; the flag is a per-Power option.

  The engine should expose these as hooks that original cards can use.
- **Status.** CONFIRMED
- **Evidence.** See the rules listed above.
- **Test.** Covered by the tests of those rules.

### R-POWER-08: Power hush
- **Rule.** `Placed::PowersOff` on an Active switches off its Power, activated or passive, until the
  end of its owner's next turn; it starts as soon as it is placed. A hushed blocker stops blocking.
  Benched Hexons are untouched. Like every placed effect it ends when the Hexon leaves the Active
  spot or awakens (R-RETREAT-04, R-EVO-08), and a newer effect placed by an attack or Power replaces
  an attack's or Power's (a Gear card's is held apart, R-GEAR-06). When an attack
  places it, it lands after that attack's damage, so the defender's prevention Power still works
  against that attack; its retaliation Power is already hushed.
- **Status.** Sixfold rule, for Deep Seals.
- **Test.** `powers_off_silences_a_free_attach_for_one_turn`,
  `powers_off_from_an_attack_does_not_pierce_that_attacks_prevention`

---

## 12. AI opponent (R-AI)

These describe the observed policy. A clean-room AI needs only to be **legal** and reasonable. These
notes give the decision order and the weightings to copy where helpful.

| ID | Rule (summary) | Status | Test |
|---|---|---|---|
| R-AI-01 | There are five entry points: take a turn, place at setup, choose a Hexon when forced to switch, choose a replacement after a knock-out, pick prizes. The AI acts only through the same action primitives as a human (`00:2B42-2B8A`, `05:4668`, `01:687E`). Some legality checks are done by the AI caller, not by the primitive, so the engine must validate every AI action. | CONFIRMED | `ai_never_emits_illegal_action` |
| R-AI-02 | Turn order is fixed (see AI policy notes). The phase-14 Gear cards run inside attack selection, after the attack is chosen. The second pass stops at phase 13 (`05:468B-4785`, `05:6A48`). | CORRECTED | `ai_turn_benches_before_attach_before_attack` |
| R-AI-03 | Random mistakes: weaker AIs skip a valid Gear or Power play with probability 1/4, and some with 1/2. Strong AIs never skip. Benching, awakening, energy, retreat and attacking are deterministic (`05:743B-7473`). The Powers step (`08:6386`) calls AIRandomSkipGate once and then skips **all** Powers for that pass; Gear cards are gated per card (`08:414A`); nothing is remembered across passes. Eligibility (`05:7426`, AIIsSkipEligible): SRAM `$A00A ≠ 0` turns the gate off for everyone, opponent indexes `$0C-$1B` never skip, and the 1/2 rate applies to indexes `$1C`, `$20`, `$22`, `$26`, `$2A`, `$33`. The clean AI gates each play and remembers a skip for the rest of the turn. **Sixfold's Easy** also picks any attack that does something instead of the best one, and retreats only to dodge a knock-out (the handheld's are deterministic). | CONFIRMED | `ai_easy_skips_quarter_of_valid_gear_plays`, `ai_easy_attacks_at_random` |
| R-AI-04 | Benching a Basic: score = 130; +50 if fewer than 4 in play, otherwise −20; +20 if the Active could be knocked out next turn; +20 if usable energy is in hand; +20 if the Awakening is in hand; +10 if the Awakening is in the deck. Bench at ≥180 and fewer than 6 in play (`05:5EAE-5F4B`). So with 4 or 5 in play it still benches when all four bonuses apply (110 + 70 = 180; runtime: the score went `$82 → $6E → … → $B4` and AIExecuteAction ran). The clean AI benches only below 4 in play. | CONFIRMED | `ai_benches_basic_under_four_in_play` |
| R-AI-05 | Awakening: score = 128, awaken at ≥133. It weighs: can attack after awakening, a knock-out gained or lost, leaving knock-out range, a cure for the Active's condition, the next stage being available, damage taken, and a small per-card AI byte (`05:5F4C-611F`). | CONFIRMED | `ai_evolves_statused_active` |
| R-AI-06 | Energy target: score = 128 for each Hexon, attach at ≥133, ties go to the lowest slot. A Hexon that can't use any energy in hand is never chosen. Only the Active gets the knock-out bonus for one missing energy (`05:64E8-67DF`, `05:653A`, `05:674E`). | CORRECTED | `ai_attaches_to_active_for_ko` |
| R-AI-07 | Retreat: at most once per turn through wAIRetreatedThisTurn `$CE0A` (AIRetreatStep `05:4786`, cleared by `05:565A`), never after a failed confused retreat. Exception: the alternate turn routine `05:4078`, used only by opponent index `$35` (`05:406A`), has no `$CE0A` gate and may retreat twice. Score = 128, retreat at ≥131, built from poison, confusion, knock-out threat, weakness and resistance matchups, a better Hexon on the Bench, retreat cost, the prize race, and turns without dealing damage (`05:58B2-5B32`). | CORRECTED | `ai_retreats_threatened_poisoned_active` |
| R-AI-08 | The AI plays a self-switch Gear instead of paying when the retreat cost is ≥3 or there isn't enough energy. In an urgent retreat only, and only if no energy was attached yet, it attaches one first when exactly 1 unit short (`08:462E`, `05:5D4F`). | CORRECTED | `ai_uses_switch_gear_for_cost_three` |
| R-AI-09 | Choosing a Hexon to bring in (retreat, forced switch, replacement after a knock-out): score = 50 plus knock-out potential, damage, weakness and resistance, retreat cost, threat and HP. A Hexon at 0 HP scores 0. The highest score wins, and ties go to the later slot (`05:5B72-5D4C`). | CORRECTED | `ai_promotes_creature_that_can_ko` |
| R-AI-10 | Attack choice: score = 80 for each attack. An unusable attack scores 0. Adjustments include +20 for a knock-out, +damage/10, recoil, discard cost, condition value, and a prize-race check for Bench or self-knock-out effects. A tie goes to the 2nd attack. It attacks only if the best score is ≥80; otherwise it ends the turn (`05:69F8-6DCC`). | CORRECTED | `ai_picks_attack_that_kos`, `ai_ends_turn_with_useless_attack` |
| R-AI-11 | The +10 Gear is played when it turns a non-knock-out into a knock-out, or 30% of the time afterwards. The −20 Gear is played when it prevents the Active being knocked out. The heal-20 Gear is played on the Active when it lets it survive and the AI isn't retreating (`08:4501`, `08:45A5`, `08:4406`, `08:41D1`, `08:4204`). | CORRECTED | `ai_plays_plus10_only_for_ko` |
| R-AI-12 | Draw Gear cards: draw-2 needs ≥10 cards in the deck. Discard-hand-draw-7 needs ≥15 and a score ≥60. If it is played, the turn sequence runs again (`08:4878`, `08:4CC1-4D9B`). | CORRECTED | `ai_skips_draw_gear_on_small_deck` |
| R-AI-13 | Force-switch Gear: once per turn, only if the opponent has a Bench and the Active can't already knock out the defender. It prefers a Hexon it can knock out (`47A9`), then one weak to its colour (`46C3-46D9`), then one with no energy (`46E2-4704`), then the lowest HP (`4705-473E` via `4821`), so it is played even with no knock-out-able target (`08:467E-4821`). The clean AI plays it only when a Benched target can be knocked out. | CORRECTED | `ai_force_switches_ko_able_bench` |
| R-AI-14 | Setup: the AI places every real Basic in hand order. The first becomes the Active, up to 6 in play. Gear-as-Basic cards are never placed by setup or by the bench step: AIDefaultSetup (`05:4232-4240`) and the bench scorer (`05:5ECD-5ED8`) skip any hand card with type ≥ 8 or stage ≠ 0, and these cards are type `$10` in hand (runtime: `05:4226` placed the real Basic and left the `$CB` card in hand). The AI makes no mulligan choice (`05:4226-4249`). The clean AI places real Basics first and then Gear-as-Basics; that is legal. | CONFIRMED | `ai_setup_first_basic_active` |
| R-AI-15 | Strong AIs stack their opening by reshuffling until the hand and next draws are good. **Do not implement.** This is unfair. A disabled prize filter (`cp a`) is also present (`05:72AF-7377`). | CONFIRMED | n/a (not implemented) |
| R-AI-16 | Prizes: picked at random among those remaining (`05:41E5-421D`). | CONFIRMED | `ai_prize_pick_is_remaining_slot` |
| R-AI-17 | Powers: each Power has its own heuristic. All Powers are skipped while a blocker is in play or the random gate fires. A condition on the Active skips only the Active's own Power (`08:637F-6401`). | CORRECTED | `ai_skips_active_power_when_confused` |
| R-AI-18 | *(verifier-found)* A no-damage counter raises the retreat score. An anti-stall mode against one particular defender exists (card-specific, skip it) (`05:6A62-6A84`, `05:5649`). | CONFIRMED | `ai_no_damage_counter_increments` |
| R-AI-19 | *(clean-room addition, not from the reference)* AI styles: on top of its difficulty, an AI may lean Aggressive (energy to the Active, any usable attack, retreat only from a knock-out), Stall (early heals, Sleep and Paralysis valued, earlier retreats, energy spread over the Bench) or Bench sniper (Bench damage scored by how close it brings a Hexon to a knock-out, a forced switch for the lowest HP). Balanced is the plain policy above. See section 16. | ORIGINAL | `aggressive_retreats_only_from_a_knock_out`, `stall_heals_early`, `bench_sniper_goes_for_the_weakest`, `bench_sniper_switches_in_the_lowest_hp` |
| R-AI-20 | *(clean-room addition)* Two Sixfold trainers. Back from the discard pile to the Bench: played with fewer than 4 Hexons in play, taking the Basic the AI wants most (most HP). Ordering the top of the deck: played with at least 2 cards left, last before the attack, putting the most wanted card on top. | ORIGINAL | `ai_plays_the_two_trainers_when_they_help`, `ai_brings_a_basic_back_to_a_thin_board`, `ai_arranges_the_most_wanted_card_on_top` |

---

## 13. Not in this game

| Mechanic | Evidence of absence | Recommendation |
|---|---|---|
| **Burned** condition | `+F0` encodes only nibble 1/2/3 and poison bits. No writer stores another nibble. Between-turns `01:6C5C` handles only poison, sleep and paralysis. No condition text exists. | Omit. Could be added later as an optional extension behind a ruleset flag. |
| Conditions on Benched Hexons | One condition byte per player for the Active only, wiped on every switch (`00:13C6`). | Omit; this is by design. |
| Confusion wearing off on its own | No nibble-1 handler between turns. | Omit. |
| Coin flip to recover from Paralysis | Removed without a coin at `01:6CAB`. | Omit. |
| First player skips the first draw | The draw at `01:4241` is unconditional. | Omit. A modern-rules variant could be optional. |
| First player can't attack or play Gear cards on turn 0 | `cc06` is read only for the Awakening gate (`01:4231`) and practice scripts. | **Partly adopted:** Sixfold bars the first player's turn-0 attack (R-TURN-05) but not their Gear cards. |
| Choosing to go first or second | Heads or tails sets the turn directly (`01:4C41-4C46`). | Omit. |
| Optional mulligan, or the opponent drawing extra cards on a mulligan | `01:4B8B-4BAF` jumps straight to placement with no prompt. | Omit. |
| Retreat limited to once per turn, or retreat ending the turn | The non-confused path reads no flag and returns to the menu (`01:43F5-4420`). | Omit. |
| Hand-size limit or discard at end of turn | `00:1088` has no bound. | Omit. |
| Gear subtypes (support, stadium, tool) or per-turn Gear limits | A single Gear type `$10` and no counter (`00:1859`, `01:7193`). | Omit. The attached ±damage Gear cards are the only Gear cards that stay in play. |
| Hexons worth more than one prize | Exactly one `inc b` per knock-out (`01:7074`). | Omit. |
| Turn or time limit in normal duels | The 15-turn exit `01:411E` needs `cc09 == $80` (a practice duel) and `cc13 ≠ 0` (the scripted tutorial, AI index 0 only). Normal AI duels have `cc09` = `$80` plus the opponent index, so `$81` or more. | Omit. |
| Losing by deck-out through an effect | `cc07` is set only at `01:4248` and `01:6F79`. | Omit. |
| A plain draw ending the duel | `cc07 = 3` always leads to sudden death (`01:41B4`). | Omit. Sudden death is implemented as written. |
| Other win conditions (concession, alternate wins) | `cc07` has no other writers. | Omit. A UI "concede" button could be offered as an extension. |
| A variable weakness multiplier, resistance other than −30, or weakness and resistance on Bench damage | Fixed shift at `00:1933`. Only `$FFE2`. `00:1A53` never calls the weakness or resistance helpers. | Omit. |
| Checking that the stage goes up by one when awakening | Only the name is matched (`00:135C`). | Omit, but keep data consistent in the card set. |
| A per-turn Awakening limit | No counter (`01:7193`). | Omit. |
| A confirmation prompt on Done | `01:51ED` is a practice-duel hook. | Omit. The UI may add its own optional confirmation. |
| The AI choosing whether to mulligan, or AI search and lookahead | There is no mulligan handler (`05:4668`). Scores are additive with a one-move threat check (`05:73B1`). | Omit. A smarter AI is optional. |

---

## 14. Engine spec summary (test-first checklist)

1. Each deck must have exactly 60 cards, at least 1 Basic Hexon (Gear-as-Basic does not count), and at most 4 cards per name (basic energy exempt; the special 2-unit energy is limited).
2. Setup: reset, shuffle, and draw 7 for each player.
3. Mulligan: a hand without a Basic is revealed, reshuffled and redrawn until it has one. It is forced, with 0 bonus cards for the opponent. If neither player has a Basic, setup restarts for both. Gear-as-Basic does not count.
4. Placement: human first, then the opponent. Exactly 1 Basic as Active (it can't be cancelled), then 0 to 5 on the Bench. Only Basics or Gear-as-Basic cards are allowed.
5. Prizes: N prize cards from the top of the deck, set after placement. N is configurable from 1 to 6 (default 6). Sudden death uses 1.
6. First player: one coin after prizes. Heads means the flipper goes first. No choice is offered.
7. Every turn starts with a draw of 1, including turn 0. An empty deck at that draw means the turn player loses immediately.
8. Effect draws are capped at the cards left in the deck. Search effects (`0B:42E0` callers) are refused on an empty deck. Plain draw effects can still be played and draw nothing (`01:4939` clamps, `01:4973` message). Neither case is ever a loss.
9. Turn start: clear own-turn substatus. If the turn counter ≥ 2, mark all of the turn player's in-play Hexons as settled and clear their Power-used flags. Reset energy-attached, retreat-failed and accuracy-cache. Then draw.
10. Main phase: any number of actions in any order (bench, awaken, attach, Gear, Power, retreat). Only an attack or Done ends the turn.
11. Done ends the turn without a prompt and clears the opponent's last-attack and disabled-attack memory.
12. Turn end: check the result, clear the Gear lock and `+E8`, run between-turns, check the result, increment the turn counter, swap.
13. There is no first-turn restriction on attacking, Gear cards, energy, retreat or Powers (except settled-only Powers).
14. Bench: at most 6 Hexons in play. A placed Hexon has full HP and cleared flags. Conditions are cleared when it lands in slot 0.
15. There is no hand-size limit.
16. Energy: one attachment per turn, to the Active or the Bench. Cancelling doesn't use it up.
17. Free-attach Power: a matching energy onto a matching-colour Hexon doesn't count toward the limit, while the holder (own side) is in play and no blocker is in play.
18. Energy counting: a basic energy is 1 unit of its colour. The special energy is 2 Neutral units.
19. Attack cost: each typed requirement must be met by that colour, and the total minus the typed sum must cover Neutral. Empty slots and Powers are never attacks.
20. An attack is blocked by, in this order: an attack-lock substatus, Asleep or Paralyzed, no attacks, not enough energy, or the specific disabled attack.
21. A committed attack always ends the turn, including a confusion tails or an accuracy miss. Only cancelling or a failed precondition returns to the menu.
22. Attack pipeline: check → accuracy coin (cached per turn) → select → costs → confusion coin → phase 5 → prevention check → before-damage → damage calc → coin prevention → apply → after-damage → retaliation → status queue → knock-out handler.
23. Damage order: base → attacker double → weakness ×2 → resistance −30 → +10 per +10 Gear → −20 per −20 Gear on the defender → defender prevention/reduction → attacker-placed reduction → clamp to 0. Clamp only at the end.
24. Base damage 0 skips all modifiers.
25. Weakness and resistance: use the defender's changed weakness or resistance if set. The attacker's changed colour applies only while its Power works (no condition, no blocker). Gear-as-Basic is colour index 6.
26. Effect damage never uses weakness or resistance. +10 applies only when the target is the Active (including Power damage). −20 applies on any slot (except Power damage). The defender's reductions apply on the Active, and the whole-attack check runs again for it. After the clamp (not for Power damage, not under a blocker): the Bench reduction Power, then on any slot the awakened-attacker shield and the coin prevention.
27. An ignore-weakness-and-resistance flag skips only those two steps.
28. Defender reduction: the prevention flag, else one "until next turn" effect (0 / −10 / −20 / <40 → 0 / halve), else the defender's reduction Power (≥30 → 0, or halve). Then the attacker-placed −20/−10.
29. Halving rounds down to a multiple of 10.
30. Self-damage (confusion 20, recoil) uses its own weakness and resistance against its own colour, plus its own Gear cards, then the clamp. No substatus modifiers apply and it can't be prevented.
31. HP is stored as remaining points and floored at 0. A knock-out happens exactly at HP 0.
32. Report the weakness-applied and resistance-applied flags in the attack result.
33. Conditions: one byte for the Active. Confused, Asleep and Paralyzed exclude each other. Poison or Double-Poison stacks with them. The Bench never has conditions.
34. Applying a condition: the newest nibble condition replaces the old one and keeps poison. Poison overwrites the poison level.
35. Conditions are queued before damage and applied after it, to the side's Active of that moment. A negated attack drops conditions on the defender but keeps the attacker's self-conditions. Gear-as-Basic and immunity-Power holders are immune, decided when the condition is queued.
36. Asleep or Paralyzed: can't attack or retreat. Confused may try both, with a coin.
37. Confused, Asleep or Paralyzed disables the Active's Powers, including passive "in play" counting. Poison doesn't.
38. Confused attack: costs are paid, then a coin. Tails means 20 self-damage, a knock-out check and the end of the turn.
39. Between turns (T = the player who just ended): T's poison → sleep coin → paralysis cure → discard T's +10 Gear cards → N's poison → sleep coin → discard N's −20 Gear cards → knock-outs. Skip the condition steps if there is nothing to process.
40. Poison: 10 (double: 20) at every between-turns step, raw with no modifiers. It never expires.
41. Sleep: a coin at every between-turns step after poison. Heads wakes it.
42. Paralysis: removed at the end of the owner's turn, with no coin.
43. Confusion never expires on its own.
44. All conditions and effects are cleared by switching, by the Active awakening, by placement into an empty Active spot, and by cure effects.
45. Retreat preconditions in order: can't-retreat substatus, Asleep or Paralyzed, no live Bench, Active is Gear-as-Basic, energy < cost. Poison and Confusion are OK.
46. Retreat cost: printed cost minus own-Bench reducers (ignored with a blocker), floored at 0. The player chooses the energy. Stop once paid ≥ cost. Special energy counts 2 with no refund.
47. Confused retreat: discard first, then a coin. Tails means it stays and the retreat-failed flag blocks confused retries this turn. The flip happens even at cost 0.
48. A switch clears the outgoing Active's conditions and effects. Damage, cards, stage, flags, colour override and Gear counters move with the Hexon.
49. No per-turn retreat limit. Retreating doesn't end the turn.
50. Cancelling a retreat costs nothing.
51. Awaken: the hand card's awakens-from name must match the in-play Hexon's name. There is no stage arithmetic.
52. Awaken requires settled status: not on turns 0 or 1, not on the turn the Hexon was placed, and not twice in one turn. There is no per-turn Awakening limit.
53. Awaken keeps damage (HP += newMax − oldMax), attached cards and the lower stages underneath.
54. Awaken clears the slot flags (including the Power-used flag) and the colour override. Awakening the Active also clears its conditions and effects.
55. Awakening-lock Power (either side, counted by the in-play rule) blocks all Awakening unless a blocker is in play. "No target" and "not this turn" errors take priority.
56. Optional stage-skip Gear and fall-back effects follow R-EVO-10 and R-EVO-12.
57. Knock-out check: runs once after the full attack, after the confusion self-hit, after damaging effects, and after between-turns.
58. Knock-out handler order: counter-KO → clear linked effects → T takes prizes → (early win) → N takes prizes → (early loss) → N replaces, then T replaces → result table → always discard all 0-HP Hexons with their stacks, then compact.
59. One prize per knocked-out non-Gear-as-Basic Hexon, capped at the prizes left. A human picks the prize slot, the AI picks at random. Prizes go to the hand.
60. Replacement: choose from the live Bench and it can't be cancelled. No live Bench means "no Hexons".
61. Result = sign((T took last prize + N has no Hexons) − (N took last prize + T has no Hexons)). Positive means T wins, negative means T loses, equal and nonzero means a draw.
62. A draw restarts as sudden death: 1 prize each, turn counter 0, full setup and a new coin flip. It can repeat.
63. A result set mid-turn ends the turn at once and skips between-turns. A result set between turns ends the duel before the next turn.
64. Counter-KO effect: if the defender with the effect is knocked out during the turn (attack, confusion self-hit, damaging Power or Gear), the turn player's Active is knocked out too (not between turns).
65. A knock-out clears effects (E8 ∈ {3,5,6,7,$12}) on the other side that were placed by the knocked-out Active.
66. Shuffle permutes only the remaining deck. Searching removes one card. A card can be returned to the top.
67. Discard pile: ordered, public, new cards on top. Only cards in hand can be discarded from hand.
68. Gear: unlimited per turn. Order is lock check → check → select (cancel keeps the card) → costs → effect → discard if still in hand.
69. Gear lock: set on the opponent player and lasts through their next turn. It survives switching and is set even if the attack was negated.
70. Attached +10 and −20 Gear cards are counted per slot. +10 is discarded at the end of the owner's turn. −20 is discarded at the end of the opponent's following turn. Both are discarded from every in-play slot, Bench included.
71. Effects are lists of (phase, handler). A missing phase counts as success. Handlers may fail with an error.
72. Coins are 50/50. A multi-flip flips all N and returns the heads count. Use a seedable RNG.
73. Powers: activated only (not passive). The flow is usability → select → effect. A Power doesn't end the turn and can be used on any turn before attacking.
74. Power blocker: while it is in play (Bench, or an Active without a nibble condition), all other Powers are off. It doesn't block itself.
75. Once-per-turn Powers: a per-slot flag that moves with the Hexon and is cleared at turn start, by awakening and by placement.
76. Optional settled-only Powers can't be used on the turn the Hexon was played or awakened, nor on either first turn.
77. Phase-7 on-play Powers fire on bench placement and on awaken unless a blocker is in play. A blocker entering play removes both sides' per-slot colour changes made by Powers (`00:3690 → 36A0` for each side).
78. Optional attack flag "once while in play", set at the cost phase.
79. Prevention hooks: a whole-attack prevention substatus or Power (negates damage, effect damage to the Active, and conditions), a coin-prevention Power (flips for damage, a queued condition or a placed effect; heads drops all three), and a retaliation Power (flat 10).
80. The AI must act only through engine actions, and every AI action must pass the same validation as a human action.

---

## 15. Open questions

- The linked-duel first-player and setup paths (`01:41F7`, `01:4CEB`). Not needed for single player.
- The 8-bit HP formula on Awakening when the new max is lower than the old one (it could wrap). The
  clean engine should use signed or saturating arithmetic.
- The full set of sources for the `cccd` prevention codes, and which effects set `+E7 = $16`,
  `+E8 = 9` and `+E8 ∈ {3,5,6,7,$12}`. For an original card set, the engine defines its own effects
  on these hooks.
- Which activated Powers skip the once-per-turn flag (only 6 set it; the colour-change Power is one
  of the six that do, R-POWER-04).
- The remaining AI Gear checks (search, revive, energy removal) and the deck-specific AI turn
  routines.
- The step between phases 2 and 6 in Gear play (`00:66FF` / link 6). It looks like link sync or a
  display step, not a rule.

**Settled since the first pass** (details in the rules named):

- When the attached ±damage Gear cards are discarded: R-GEAR-05, now CONFIRMED at runtime.
- Bit 6 of a card's location byte is the limbo state (`00:1045`, `00:1071`, `00:1090`): R-ZONE-04.
- Stage value 3, written by the stage-skip Gear (`0B:7716`), is read by the fall-back helper
  `01:70F2`: at `01:713B` it treats 1 and 3 alike and takes `ccd0`, the Basic underneath, so a
  stage-skipped Awaken 2 that falls back goes straight to its Basic (runtime: `C2CE = 3` gave the
  Basic, `C2CE = 2` the Awaken 1). Other `+CE` readers only test for zero (`00:334C`, `0B:7005`, `0B:5D59`);
  `01:6344` indexes a 4-entry table at `01:63D5`. The clean engine keeps the Awakening stack, so
  a fall-back pops back to whatever is underneath: the Basic.
- The damage high byte ≥ `$81` and halving above 255: R-DMG-07 (static answers).
- The AI's setup and replacement filters: R-AI-14 (setup places only real Basics) and R-KO-05
  (the default AI never picks 0 HP; the scripted practice AI can).
- The AI attack-hint flags: the attack's flag byte (`+$0F`, loaded to `ccba`) has bit 0 = poison,
  bit 1 = sleep, bit 2 = paralysis, bit 3 = confusion (flag n is tested by `00:1BB0` against `ccba`
  bit n). Scoring at `05:6D25-6DA0` against the defender: poison +2 if not poisoned (−2 if
  double-poisoned and flag `$0E` is set); sleep +1 unless already asleep; paralysis +1, or −1 if the
  defender is asleep; confusion +1, 0 if already confused, −1 if asleep; −1 if the attacker is
  Confused. Runtime: `05:6D25` with `wAIScore = $50` matched each case.
- SRAM `$A00A`: when nonzero, the weak-AI random skip is off for every opponent (`05:7426`,
  AIIsSkipEligible): R-AI-03.

---

## 16. AI policy notes

In our own words, this is the default AI's turn as a fixed pipeline. Every step is greedy: each
candidate gets an additive score from a base, and the AI acts when the score crosses a fixed
threshold.

1. Reset the per-turn AI flags.
2. Play "hand reset or gamble draw" Gear cards.
3. Use Powers. Each Power has its own heuristic. All are skipped if a blocker is in play.
4. Play search and draw Gear cards.
5. Bench Basics: always while fewer than 4 are in play, and at 4-5 in play only when every bonus applies (knock-out threat, usable energy, Awakening in hand and in deck).
6. Awaken, where it helps (a knock-out, survival, a cure, attack readiness).
7. Play disruption and support Gear cards: energy removal, revive, heal, force-switch, stage-skip.
8. Decide whether to retreat, at most once per turn (one opponent's alternate routine may retreat twice). If so, use a self-switch Gear when paying is
   expensive. The replacement is the best-scored Bench Hexon.
9. Play more heal and force-switch Gear cards, then energy recovery or energy search Gear cards.
10. Attach one energy, to the best target: the Active first when one more energy enables a knock-out.
11. Bench and awaken again, then use Powers again.
12. Play damage-buff and shield Gear cards, then (last) the discard-hand-draw-7 Gear. If that was
    played, re-run steps 2-11 once.
13. Score each attack. If the best is good enough (≥ base), play attack-dependent Gear cards, then
    attack. Otherwise end the turn.

**Difficulty levers** (optional in the clean-room AI):
- A random 1/4 (or 1/2) skip on Gear and Power plays for weaker opponents.
- Strong opponents get a few extra deterministic terms.
- The stacked-opening cheat must **not** be copied.

Prizes are picked at random. Setup places every real Basic in hand order (Gear-as-Basics are never placed by setup or the bench step).

**Styles** (R-AI-19, our own): a style changes a few weights of the steps above and nothing else.
Aggressive adds 25 to an energy target on the Active, attacks unless the best attack would give a
prize away, and counts only a knock-out threat as a reason to retreat. Stall plays heals from 10
damage, doubles the value of heals and of Sleep and Paralysis in an attack (1.5× for the other
conditions), also retreats an Active that has lost half its HP and wants a smaller edge from the
Bench to do it, and adds 15 to Bench energy targets. Bench sniper scores damage off the Active as
`n × (1 + 6n / hp)` and a knock-out there like an Active one, plays a force-switch when a Benched
target has less HP left than the defender, and then brings up the lowest HP.

---

## Appendix: Refuted claims

The verifier rejected no claim outright. These parts of the original claims were wrong and have been
replaced:

- **Done asks for confirmation.** False. That hook is for practice duels only (R-TURN-06).
- **`01:7227` ends the turn after a confusion self-hit.** False. It clears the opponent's
  last-attack variables. The turn ends because of the no-carry return (R-STATUS-06).
- **Attack blocks list.** The disabled-attack check `00:3398` was missing, and so were the coin
  failures that still end the turn (R-TURN-05).
- **Linked sudden death decides the first player from link data.** False. A coin still decides it
  (R-TURN-08).
- **Prize count 0..6.** False. It is 1 to 6 (R-SETUP-05).
- **Knock-out handler step 8 "result OR discard".** False. Discarding always happens (R-KO-04).
- **The free-attach exception uses a plain status test.** It was refined: the holder test is
  nibble-only, the blocker counting rule applies, the colour is the effective colour, and the AI
  executor always sets the flag, though one deck-specific AI still repeats free attachments
  (R-ENERGY-02).
- **The changed attacker colour is always used.** False. It is gated by the holder's condition and
  by the blocker (R-DMG-03).
- **Effect damage +10 and −20 details.** The +10 also applies to Power damage, and the Bench
  reduction Power applies after the clamp (R-DMG-04).
- **The defender's reduction effects and Powers all stack.** False. They exclude each other
  (R-DMG-09).
- **Effect-list example address `06:48BE` with pointer `$0D09`.** Wrong. It is `06:48B8` with
  pointer `$4D09` (R-EFFECT-01).
- **Force-switching the defender requires an opposing Bench.** False. With an empty Bench the
  attack still resolves (R-EFFECT-04).
- **On-play Powers fire only on bench placement.** False. They also fire on awaken (R-POWER-06).
- **Awakening lock lifted by the blocker under any condition.** The blocker counting rule applies
  (R-EVO-09).
- **`cc09 == $80` means "a duel against the AI".** False; this earlier verifier note was itself
  wrong. `$80` = AI opponent index 0 or 2 (a scripted practice duel, fixed RNG seed); other AI duels
  are `$81+`, link duels 1 (R-SETUP-01). Code that tests "any AI" uses `or a` (`01:6D59`, `0B:7A31`).
  The 15-turn exit needs `cc09 == $80` and the tutorial flag `cc13` (R-TURN-07).
- **The power-blocked message lists four conditions.** False. It lists three. The
  four-condition text is the cure message.
- **Status AI-hint and AI rules.** Several weightings and gates were corrected. See the CORRECTED
  rows in section 12.
