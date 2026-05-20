# Bevy Survivors

A small Vampire Survivors-style arena prototype built as Bevy learning material.

The goal is not content volume. The goal is to show the core Bevy loop clearly:
player movement, enemy spawning, chasing, collision damage, auto-weapons, XP gems,
level-up choices, pause, game-over, and restart.

## Run it

```sh
cargo run
```

Controls:

- `Space` / `Enter`: start from title
- `WASD` / arrow keys: move
- `Esc` / `P`: pause/resume
- `1`, `2`, `3`: choose level-up option
- `R`: restart from game-over
- `Esc`: return to title from game-over

## Validate it

```sh
cargo fmt -- --check
cargo check
cargo test
cargo clippy -- -D warnings
```

## File map

- `src/main.rs`
  - App entry point.
  - Configures the window, initial state, clear color, and installs plugins.
  - Kept small so the project structure is visible at a glance.

- `src/model.rs`
  - Shared ECS data: components, resources, game states, constants.
  - Mostly data-only by design. Behavior belongs in systems.

- `src/gameplay.rs`
  - Gameplay plugin and systems.
  - Owns camera setup, run setup, player input, enemy spawning, movement, combat,
    XP pickup, timer, HUD updates, and gameplay cleanup.

- `src/ui.rs`
  - UI plugin and state-specific screens.
  - Title, pause, level-up, and game-over UI are spawned on state enter and removed
    on state exit.

## Bevy concepts demonstrated

### Plugins

Bevy apps are composed from plugins. This project has two local plugins:

- `GameplayPlugin`: registers gameplay resources and systems.
- `UiPlugin`: registers menu/screen systems.

This keeps `main.rs` from becoming a long list of every system in the game.

### States

`GameState` controls which systems run:

```text
Title -> Playing -> Paused -> Playing
                 -> LevelUp -> Playing
                 -> GameOver -> Playing or Title
```

State-specific UI uses this pattern:

- `OnEnter(GameState::Title)` spawns title UI.
- `Update` systems handle input while in that state.
- `OnExit(GameState::Title)` despawns title UI.

Gameplay systems only run while `GameState::Playing`.

### Components

Components are data attached to entities:

- `Player`: marker for the player entity.
- `Enemy`: enemy speed, contact damage, XP value.
- `Health`: current/max health.
- `Projectile`: velocity, lifetime, damage.
- `XpGem`: pickup value.
- `GameplayEntity`: marker for run cleanup.

A marker component is an empty component used for queries and cleanup. Example:
all run-owned entities carry `GameplayEntity`, so restart can despawn them without
storing a list of entity IDs.

### Resources

Resources are singleton state:

- `RunClock`: elapsed time in the current run.
- `SpawnClock`: spawn cadence and deterministic spawn index.
- `AutoWeapon`: current weapon cooldown/damage/projectile count.
- `Progression`: level, XP, next threshold, enemies defeated.
- `LevelUpChoices`: current choices and movement/pickup bonuses.

Use resources when there is naturally one value for the whole world. Use components
when each entity may have its own value.

### Systems and system sets

Systems are normal Rust functions. Bevy calls them with the data they request:

```rust
fn enemy_chase(
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&Enemy, &mut Transform), With<Enemy>>,
)
```

`GameplayPlugin` groups systems into ordered sets:

1. `Input`
2. `Spawn`
3. `Movement`
4. `Combat`
5. `Progression`
6. `Presentation`

This is easier to learn from than implicit ordering. Input changes the player,
spawning creates enemies, movement updates transforms, combat applies damage,
progression can change state, and presentation updates HUD/camera.

### Commands are deferred

`commands.spawn(...)` and `commands.entity(entity).despawn()` do not mutate the world
immediately. Bevy applies commands later. This matters in `projectile_hits`: an enemy
queued for despawn can still appear in the query during the same system, so the system
tracks `dead_enemies` to avoid queueing duplicate despawns.

### Queries

Queries select entities by component:

- `Query<&Transform, With<Player>>`: find player transforms.
- `Query<(&Enemy, &mut Transform), With<Enemy>>`: read enemy data and move enemies.
- `Query<Entity, With<GameplayEntity>>`: find entities to clean up.

When this project expects one entity, it uses `single()` / `single_mut()` and returns
early if the entity is absent. This is boring but robust while states transition.

## Design choices

### Generated sprites

The first playable version uses `Sprite::from_color` rectangles instead of downloaded
assets. That keeps the project focused on Bevy ECS and avoids licensing/pipeline noise.
Swapping to texture assets later should not change the gameplay systems much.

### Variable timestep

Movement uses `time.delta_secs()` in `Update`. That is simple and suitable for this
prototype. A physics-heavy game would likely move deterministic simulation into
`FixedUpdate`; this project stays in `Update` to keep the learning path shorter.

### No event/message layer yet

Damage, XP, and deaths are handled directly in systems. Bevy messages/events would be
a good next learning step once the direct flow is understood. Adding them now would add
indirection before the project needs it.

### Bounded entities

Enemy, gem, and projectile counts have explicit caps. This keeps loops bounded and
protects experiments from accidentally creating runaway entity growth.

## Suggested reading order

1. `src/main.rs` — see how the app is assembled.
2. `src/model.rs` — learn the data vocabulary.
3. `GameplayPlugin` in `src/gameplay.rs` — see which systems run and in what order.
4. `setup_game_if_needed` — see entity spawning and initial resources.
5. `player_input`, `enemy_chase`, `auto_weapon_fire` — read basic gameplay systems.
6. `projectile_hits` — learn deferred command caveats.
7. `src/ui.rs` — learn state-scoped UI.

## Exercises

Good small changes for learning Bevy:

1. Add a second enemy type with a different color, speed, and XP value.
2. Add a health pickup gem using a new component.
3. Add a second weapon resource or a new projectile behavior.
4. Replace generated sprites with texture assets loaded through `AssetServer`.
5. Move combat into Bevy messages/events after understanding the direct version.
6. Add a `FixedUpdate` experiment and compare movement/combat feel.

## Current scope

Included:

- 5-minute run timer
- player movement
- enemies chase
- contact damage
- auto weapon
- XP gems
- level-up choices
- escalating spawn waves
- title, pause, game-over, restart
- desktop-first input with simple touch fallback

Intentionally not included:

- meta progression
- accounts
- shops
- complex art pipeline
- large content sets
