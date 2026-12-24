# Bet the Base

A war game with a winding path, towers and a casino in your base.
It mixes Age of War, Bloons Tower Defense, slots, blackjack, baccarat and roulette.
There are six ages: Stone, Bronze, Middle Ages, Civil War, Modern warfare and Space.
Points spent in the tech tree add up to the next age, which brings a new castle, a better casino and new forms to learn.
The Space Age comes at about round 90, and 100 rounds take about an hour and a quarter.
Rounds never end and keep getting harder. Between them you spend tech points on upgrades for each troop, and gold on upgrades for each single tower.
When a wave is beaten, the troops that are left storm the enemy base. Taking it pays 25% more, and Z calls them back.
The enemy castle grows stronger every round: archers from the start, a cannon from round 12 and boiling oil from round 25.
Kills pay at once, and every round pays a lump sum at its end.
All gold is in-game only.

Play it in your browser: https://markchristodoulou.github.io/BetTheBase/

## Diamonds

Every tenth round brings a Warlord, and each one you beat leaves a diamond.
Diamonds buy permanent upgrades that stay for all later runs: more starting gold and points, stronger troops, towers and castle, and more.

## Run it

- Install Rust from https://rustup.rs, then run `cargo run --release` in this folder.
- `./build-web.sh` makes the browser version in `dist/web`. It needs `rustup target add wasm32-unknown-unknown`.
- `cargo test --release balance -- --nocapture` has bots play whole games and prints the round each plan loses in.

## Troop types

Fighters beat shooters, shooters beat heavies, and heavies beat fighters: twice the damage one way, half the other.
There are nine troops, three of each type. Four are there from the start, and the others join in rounds 3, 5, 8, 11 and 14:

- Fighters: clubber (all-round), scout (cheap and very fast), shield bearer (stops arrows).
- Shooters: slinger (long reach), herbalist (heals), fire thrower (hits groups).
- Heavies: mammoth (hits groups, 3 army places), strongman (one very hard blow, 2 places), dinosaur, later a Trojan horse, siege tower, war train, wrecking ball and star drill (breaks bases, 2 places).

Every troop has its own six forms, one for each age, and a skill in the tech tree.
Troops train one after another in the queue above the cards, also between rounds. Click one in the queue to cancel it: 80% of its gold comes back.
Between rounds, the minus on a troop card sends one home for a little gold.

## Heroes

Figures from history and legend, from the Bronze Age on:

- Bronze Age: Ötzi, Gilgamesh, Ramesses, Leonidas
- Middle Ages: Joan of Arc, Leonardo da Vinci
- Civil War: Lincoln, Napoleon
- Modern warfare: Alan Turing, Teddy Roosevelt
- Space Age: Armstrong

One hero at a time stands beside the path, shoots, and gives a bonus to your side. Moving the hero is free.
Every age raises what heroes cost, faster than your income grows. Heroes from earlier ages stay cheaper than the newest.
A hero gains a level every five rounds. From level 3 the hero has a power that covers the whole map: ready 6 seconds into each round, and again after 40.
Point at a hero's card, or at the power button on the map, to see exactly what it does.

## Towers

Four towers fight: spears, boulders, tar and lightning. Three only help:

- Whetstone: towers in its reach hit 20% harder.
- War drum: troops in its reach hit 20% harder.
- Shell trader: pays gold after each round.

Several helpers of the same kind do not add up, except for the gold. Each upgrade adds about 10%.
From round 15 on, wreckers take apart towers on the enemy's half of the map. A lost tower pays back 30% of its gold.

## Castle defences

The Castle page of the tech tree arms your base: archers on the wall, a cannon, and boiling oil at the gate.
Each can be levelled without limit. Thick walls, an iron gate, repairs and spikes keep it standing longer.

## On a phone

The page works on phones and tablets, held sideways. Held upright, a phone shows the game on its side.
Phones get a layout of their own: bigger cards and buttons, the casino always as a room of its own, and pages that slide up and down.
Tap a card to buy, hold a finger on it to read about it, and tap or slide to the place for a tower or hero.
On Android, Settings can turn on the full screen. On an iPhone, Share and then "Add to Home Screen" opens the game without the browser's bars.

## Controls

Everything can be clicked. To place a tower, pick its card, then click anywhere beside the path, on either side of the river.
Click a tower to upgrade that one or sell it.

- To place a hero, open the Heroes cards, pick one, and click beside the path. X uses the hero's power.
- 1 to 9: buy troops. Q, W, E, R, Y, U, I: pick a tower. Z: call the troops back from the enemy base. Right click or Escape: cancel. Backspace: take the last troop out of the queue.
- Enter: start the round. T: tech tree. F: battle speed (1x, 2x, 3x). G: start rounds automatically.
- C: change casino game. Space: spin or deal. O: odds.
- Bet: drag the bar, use the mouse wheel on it, or press the arrow keys (left and right 1 gold, up and down 10). B: all in.
- Blackjack: H hit, S stand, D double, V split a pair (up to three hands). Baccarat and roulette: A changes what you bet on.
- P: pause. M: mute everything. F11: full screen on or off.

## Settings

On the home page and in the pause menu: separate switches for fighting and gambling sounds, rounds that start by themselves,
and the casino either beside the battle or as a pop-up: a room of its own with a slot machine, a large card table and a full roulette layout. The battle stops until you leave it.

## Where things are

- `src/units.rs`: every troop, enemy and tower with its numbers. Start here to tune the game.
- `src/hero.rs`: the heroes, with their prices, bonuses and powers.
- `src/gems.rs`: the permanent upgrades and their prices.
- `src/rounds.rs`: what each round sends, how fast enemies grow, and what a round pays.
- `src/tech.rs`: the tech tree, with prices and limits.
- `src/slots.rs`: slot machine odds and prizes.
- `src/sim.rs`: the rules that tie it together: battle, gold, bets, saving. `src/tests.rs` checks them.
- `src/cards.rs`: blackjack, baccarat and roulette.
- `src/stats.rs`: counts what players do in a round. The page on github.io sends it to PostHog, without anything about who plays, and the home page has a switch for it. See the end of `web/index.html`.
- `src/map.rs`: the path and where towers may stand.
- `src/art.rs`: the pictures, drawn in code.
- `src/audio.rs`: the sounds, made in code.
- `src/main.rs`: window, battle screen, casino and effects. `src/pages.rs`: home page, tech tree and other pages.
- `src/phone.rs`: touch screens, and the layout for phones.
- `src/casino.rs`: the casino room of the pop-up setting.
- `.github/workflows/pages.yml`: tests the game and publishes the browser version on every push.
- `src/save.rs`: keeps your run, best round, diamonds and settings (in `%APPDATA%\bet-the-base` on Windows, in the browser's own storage on the web).

The font is Lilita One, under the SIL Open Font License (see `assets/LilitaOne-OFL.txt`).
`web/mq_js_bundle.js` comes from macroquad (MIT or Apache-2.0).
