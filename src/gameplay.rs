//! Gameplay systems: world setup, movement, spawning, combat, XP, and HUD updates.
//!
//! Bevy's ECS design is data-oriented:
//! - **Components** live on entities (`Player`, `Enemy`, `Health`).
//! - **Resources** are singleton state (`RunClock`, `AutoWeapon`).
//! - **Systems** are plain functions that read/write components and resources.
//! - **Schedules/system sets** decide when systems run.
//!
//! This module intentionally keeps systems explicit. A new Bevy user should be able to
//! read each function as one world transformation: input changes the player transform,
//! spawning creates enemies, projectiles damage enemies, and XP can change state.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::model::*;

/// Registers gameplay resources and systems.
///
/// Plugins are Bevy's normal feature boundary. `main.rs` installs this plugin instead
/// of listing every gameplay system itself.
pub(crate) struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpawnClock>()
            .init_resource::<AutoWeapon>()
            .init_resource::<RunClock>()
            .init_resource::<Progression>()
            .init_resource::<LevelUpChoices>()
            .configure_sets(
                Update,
                (
                    GameplaySet::Input,
                    GameplaySet::Spawn,
                    GameplaySet::Movement,
                    GameplaySet::Combat,
                    GameplaySet::Progression,
                    GameplaySet::Presentation,
                )
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(Startup, setup_camera)
            .add_systems(OnEnter(GameState::Playing), setup_game_if_needed)
            .add_systems(Update, pause_input.in_set(GameplaySet::Input))
            .add_systems(Update, player_input.in_set(GameplaySet::Input))
            .add_systems(Update, enemy_spawn.in_set(GameplaySet::Spawn))
            .add_systems(Update, enemy_chase.in_set(GameplaySet::Movement))
            .add_systems(Update, auto_weapon_fire.in_set(GameplaySet::Combat))
            .add_systems(Update, projectile_movement.in_set(GameplaySet::Combat))
            .add_systems(Update, projectile_hits.in_set(GameplaySet::Combat))
            .add_systems(Update, contact_damage.in_set(GameplaySet::Combat))
            .add_systems(Update, xp_pickup.in_set(GameplaySet::Progression))
            .add_systems(Update, run_timer.in_set(GameplaySet::Progression))
            .add_systems(Update, update_hud.in_set(GameplaySet::Presentation))
            .add_systems(Update, camera_follow.in_set(GameplaySet::Presentation));
    }
}

/// Ordered gameplay phases for the `Update` schedule while `GameState::Playing`.
///
/// System sets are useful teaching material because they make dependencies visible
/// without forcing every system into one giant tuple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, SystemSet)]
enum GameplaySet {
    Input,
    Spawn,
    Movement,
    Combat,
    Progression,
    Presentation,
}

pub(crate) fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Creates a fresh run when entering `Playing` from title or restart.
///
/// The guard keeps pause/level-up resumes cheap: those states return to `Playing`, but
/// the player still exists, so the run should not be reset.
pub(crate) fn setup_game_if_needed(
    mut commands: Commands,
    players: Query<Entity, With<Player>>,
    mut run_clock: ResMut<RunClock>,
    mut progression: ResMut<Progression>,
    mut spawn_clock: ResMut<SpawnClock>,
    mut weapon: ResMut<AutoWeapon>,
    mut choices: ResMut<LevelUpChoices>,
) {
    if !players.is_empty() {
        return;
    }

    *run_clock = RunClock::default();
    *progression = Progression::default();
    *spawn_clock = SpawnClock::default();
    *weapon = AutoWeapon::default();
    *choices = LevelUpChoices::default();

    commands.spawn((
        Sprite::from_color(
            Color::srgb(0.28, 0.72, 1.0),
            Vec2::splat(PLAYER_RADIUS * 2.0),
        ),
        Transform::from_xyz(0.0, 0.0, 10.0),
        Player,
        Health {
            current: 100.0,
            max: 100.0,
        },
        GameplayEntity,
    ));

    commands.spawn((
        Sprite::from_color(
            Color::srgb(0.09, 0.08, 0.13),
            Vec2::splat(ARENA_HALF_SIZE * 2.0),
        ),
        Transform::from_xyz(0.0, 0.0, -10.0),
        GameplayEntity,
    ));

    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.92, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: px(14),
            left: px(16),
            ..default()
        },
        HudText,
        GameplayEntity,
    ));
}

pub(crate) fn pause_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
        next_state.set(GameState::Paused);
    }
}

/// Converts desktop keyboard input and a simple touch fallback into player movement.
///
/// This is intentionally direct instead of using an input-mapping crate. For a small
/// learning project, seeing `ButtonInput<KeyCode>` in a system is more useful.
pub(crate) fn player_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    choices: Res<LevelUpChoices>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut player: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut transform) = player.single_mut() else {
        return;
    };

    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }

    if let (Some(touch), Ok(window)) = (touches.iter().next(), windows.single()) {
        let center = Vec2::new(window.width() * 0.5, window.height() * 0.5);
        let from_center = touch.position() - center;
        if from_center.length_squared() > 900.0 {
            direction = from_center.normalize();
        }
    }

    if direction.length_squared() > 1.0 {
        direction = direction.normalize();
    }

    let speed = PLAYER_SPEED * choices.move_speed_bonus;
    transform.translation += (direction * speed * time.delta_secs()).extend(0.0);
    transform.translation.x = transform
        .translation
        .x
        .clamp(-ARENA_HALF_SIZE, ARENA_HALF_SIZE);
    transform.translation.y = transform
        .translation
        .y
        .clamp(-ARENA_HALF_SIZE, ARENA_HALF_SIZE);
}

/// Spawns enemies around the player with pressure increasing once per minute.
///
/// The entity cap is not just performance paranoia: bounded resource growth keeps the
/// prototype predictable and avoids accidental runaway spawns while experimenting.
pub(crate) fn enemy_spawn(
    mut commands: Commands,
    time: Res<Time>,
    mut clock: ResMut<SpawnClock>,
    run_clock: Res<RunClock>,
    enemies: Query<Entity, With<Enemy>>,
    player: Query<&Transform, With<Player>>,
) {
    if enemies.iter().len() >= MAX_ENEMIES {
        return;
    }

    clock.timer.tick(time.delta());
    if !clock.timer.just_finished() {
        return;
    }

    let Ok(player_transform) = player.single() else {
        return;
    };

    let minute = (run_clock.elapsed / 60.0).floor() as u32;
    let count = (3 + minute * 2).min(14);
    clock.timer.set_duration(std::time::Duration::from_secs_f32(
        (1.15 - minute as f32 * 0.13).max(0.28),
    ));

    for _ in 0..count {
        if enemies.iter().len() >= MAX_ENEMIES {
            break;
        }
        clock.spawn_index += 1;
        let angle = clock.spawn_index as f32 * 2.399963;
        let distance = 430.0 + ((clock.spawn_index % 5) as f32 * 32.0);
        let position = player_transform.translation.truncate() + Vec2::from_angle(angle) * distance;
        let phase = minute.min(4) as f32;
        let tough = clock.spawn_index.is_multiple_of(11) && minute >= 2;
        let size = if tough {
            ENEMY_RADIUS * 1.45
        } else {
            ENEMY_RADIUS
        };
        let color = if tough {
            Color::srgb(0.8, 0.18, 0.38)
        } else {
            Color::srgb(0.76, 0.22, 0.18)
        };
        commands.spawn((
            Sprite::from_color(color, Vec2::splat(size * 2.0)),
            Transform::from_xyz(position.x, position.y, 5.0),
            Enemy {
                speed: if tough {
                    95.0 + phase * 9.0
                } else {
                    115.0 + phase * 13.0
                },
                contact_damage: if tough { 18.0 } else { 10.0 + phase },
                xp_value: if tough { 5 } else { 2 + minute / 2 },
            },
            Health {
                current: if tough {
                    80.0 + phase * 18.0
                } else {
                    34.0 + phase * 8.0
                },
                max: if tough {
                    80.0 + phase * 18.0
                } else {
                    34.0 + phase * 8.0
                },
            },
            ContactTimer(Timer::from_seconds(CONTACT_COOLDOWN, TimerMode::Repeating)),
            GameplayEntity,
        ));
    }
}

pub(crate) fn enemy_chase(
    time: Res<Time>,
    player: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&Enemy, &mut Transform), With<Enemy>>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = player_transform.translation.truncate();

    for (enemy, mut transform) in &mut enemies {
        let to_player = player_position - transform.translation.truncate();
        if to_player.length_squared() > 1.0 {
            transform.translation +=
                (to_player.normalize() * enemy.speed * time.delta_secs()).extend(0.0);
        }
    }
}

/// Fires at the nearest enemy on a cooldown.
///
/// Auto-weapons are a good ECS example: the weapon settings are a resource, target data
/// comes from enemy transforms, and each shot becomes a projectile entity.
pub(crate) fn auto_weapon_fire(
    mut commands: Commands,
    time: Res<Time>,
    mut weapon: ResMut<AutoWeapon>,
    projectiles: Query<Entity, With<Projectile>>,
    player: Query<&Transform, With<Player>>,
    enemies: Query<&Transform, With<Enemy>>,
) {
    if projectiles.iter().len() >= MAX_PROJECTILES {
        return;
    }

    weapon.cooldown.tick(time.delta());
    if !weapon.cooldown.just_finished() {
        return;
    }

    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = player_transform.translation.truncate();
    let mut nearest = None;
    let mut nearest_distance = f32::MAX;
    for enemy_transform in &enemies {
        let offset = enemy_transform.translation.truncate() - player_position;
        let distance = offset.length_squared();
        if distance < nearest_distance {
            nearest_distance = distance;
            nearest = Some(offset);
        }
    }

    let Some(target_offset) = nearest else {
        return;
    };
    let base_direction = target_offset.normalize_or_zero();
    for shot in 0..weapon.shots.min(5) {
        if projectiles.iter().len() >= MAX_PROJECTILES {
            break;
        }
        let spread = (shot as f32 - (weapon.shots.min(5) - 1) as f32 * 0.5) * 0.18;
        let direction = Mat2::from_angle(spread) * base_direction;
        commands.spawn((
            Sprite::from_color(
                Color::srgb(0.95, 0.85, 0.32),
                Vec2::splat(PROJECTILE_RADIUS * 2.0),
            ),
            Transform::from_xyz(player_position.x, player_position.y, 6.0),
            Projectile {
                velocity: direction * weapon.projectile_speed,
                lifetime: Timer::from_seconds(1.8, TimerMode::Once),
                damage: weapon.damage,
            },
            GameplayEntity,
        ));
    }
}

pub(crate) fn projectile_movement(
    mut commands: Commands,
    time: Res<Time>,
    mut projectiles: Query<(Entity, &mut Transform, &mut Projectile)>,
) {
    for (entity, mut transform, mut projectile) in &mut projectiles {
        projectile.lifetime.tick(time.delta());
        transform.translation += (projectile.velocity * time.delta_secs()).extend(0.0);
        if projectile.lifetime.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

/// Applies projectile damage and turns dead enemies into XP gems.
///
/// Bevy `Commands` are deferred until later in the schedule. That means an entity queued
/// for despawn can still appear in queries during this system. `dead_enemies` prevents
/// queueing duplicate despawns for the same enemy in one frame.
pub(crate) fn projectile_hits(
    mut commands: Commands,
    mut progression: ResMut<Progression>,
    projectiles: Query<(Entity, &Transform, &Projectile)>,
    mut enemies: Query<(Entity, &Transform, &mut Health, &Enemy), With<Enemy>>,
    gems: Query<Entity, With<XpGem>>,
) {
    let mut dead_enemies = Vec::with_capacity(MAX_ENEMIES);
    let mut spawned_gems = 0;

    for (projectile_entity, projectile_transform, projectile) in &projectiles {
        if projectile.lifetime.is_finished() {
            continue;
        }

        for (enemy_entity, enemy_transform, mut health, enemy) in &mut enemies {
            if dead_enemies.contains(&enemy_entity) {
                continue;
            }

            let hit_distance = PROJECTILE_RADIUS + ENEMY_RADIUS;
            if projectile_transform
                .translation
                .truncate()
                .distance_squared(enemy_transform.translation.truncate())
                > hit_distance * hit_distance
            {
                continue;
            }

            health.current -= projectile.damage;
            commands.entity(projectile_entity).despawn();
            if health.current <= 0.0 {
                dead_enemies.push(enemy_entity);
                progression.enemies_defeated += 1;
                if gems.iter().len() + spawned_gems < MAX_GEMS {
                    spawned_gems += 1;
                    commands.spawn((
                        Sprite::from_color(
                            Color::srgb(0.35, 0.95, 0.85),
                            Vec2::splat(GEM_RADIUS * 2.0),
                        ),
                        Transform::from_xyz(
                            enemy_transform.translation.x,
                            enemy_transform.translation.y,
                            4.0,
                        ),
                        XpGem {
                            value: enemy.xp_value,
                        },
                        GameplayEntity,
                    ));
                }
                commands.entity(enemy_entity).despawn();
            }
            break;
        }
    }
}

pub(crate) fn contact_damage(
    time: Res<Time>,
    mut next_state: ResMut<NextState<GameState>>,
    mut player: Query<(&Transform, &mut Health), With<Player>>,
    mut enemies: Query<(&Transform, &Enemy, &mut ContactTimer), With<Enemy>>,
) {
    let Ok((player_transform, mut player_health)) = player.single_mut() else {
        return;
    };
    let player_position = player_transform.translation.truncate();

    for (enemy_transform, enemy, mut timer) in &mut enemies {
        timer.0.tick(time.delta());
        let contact_distance = PLAYER_RADIUS + ENEMY_RADIUS;
        if player_position.distance_squared(enemy_transform.translation.truncate())
            <= contact_distance * contact_distance
            && timer.0.just_finished()
        {
            player_health.current -= enemy.contact_damage;
        }
    }

    if player_health.current <= 0.0 {
        next_state.set(GameState::GameOver);
    }
}

/// Picks up nearby gems and enters the `LevelUp` state when enough XP is collected.
///
/// Level-up is modeled as a game state so gameplay systems stop while the choice UI is
/// active. That is simpler than scattering `if level_up_open` checks through systems.
pub(crate) fn xp_pickup(
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
    mut progression: ResMut<Progression>,
    choices: Res<LevelUpChoices>,
    player: Query<&Transform, With<Player>>,
    gems: Query<(Entity, &Transform, &XpGem)>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_position = player_transform.translation.truncate();
    let pickup_radius = PICKUP_RADIUS * choices.pickup_bonus;

    for (entity, transform, gem) in &gems {
        if player_position.distance_squared(transform.translation.truncate())
            <= pickup_radius * pickup_radius
        {
            progression.xp += gem.value;
            commands.entity(entity).despawn();
        }
    }

    if progression.xp >= progression.next_level_xp {
        progression.xp -= progression.next_level_xp;
        progression.level += 1;
        progression.next_level_xp += 6 + progression.level * 2;
        next_state.set(GameState::LevelUp);
    }
}

pub(crate) fn run_timer(
    time: Res<Time>,
    mut clock: ResMut<RunClock>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    clock.elapsed += time.delta_secs();
    if clock.elapsed >= RUN_SECONDS {
        next_state.set(GameState::GameOver);
    }
}

pub(crate) fn update_hud(
    clock: Res<RunClock>,
    progression: Res<Progression>,
    player: Query<&Health, With<Player>>,
    mut hud: Query<&mut Text, With<HudText>>,
) {
    let Ok(player_health) = player.single() else {
        return;
    };
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    let remaining = (RUN_SECONDS - clock.elapsed).max(0.0);
    let minutes = (remaining / 60.0).floor() as u32;
    let seconds = (remaining % 60.0).floor() as u32;
    text.0 = format!(
        "Time {minutes}:{seconds:02}  HP {:.0}/{:.0}\nLevel {}  XP {}/{}  Defeated {}",
        player_health.current.max(0.0),
        player_health.max,
        progression.level,
        progression.xp,
        progression.next_level_xp,
        progression.enemies_defeated
    );
}

pub(crate) fn camera_follow(
    player: Query<&Transform, (With<Player>, Without<Camera2d>)>,
    mut camera: Query<&mut Transform, With<Camera2d>>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let Ok(mut camera_transform) = camera.single_mut() else {
        return;
    };
    camera_transform.translation.x = player_transform.translation.x;
    camera_transform.translation.y = player_transform.translation.y;
}

/// Despawns all entities that belong to the current run.
///
/// Marker components are the boring, reliable Bevy way to clean up a feature without
/// storing entity IDs in a resource.
pub(crate) fn cleanup_gameplay(
    commands: &mut Commands,
    query: &Query<Entity, With<GameplayEntity>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
