//! UI and menu systems.
//!
//! This module demonstrates state-scoped UI. Each screen is spawned in an `OnEnter`
//! schedule and despawned in the matching `OnExit` schedule. The pattern keeps UI
//! lifetime local to the state that owns it.

use bevy::prelude::*;

use crate::gameplay::cleanup_gameplay;
use crate::model::*;

/// Registers screens and menu input for non-playing states.
pub(crate) struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Title), setup_title)
            .add_systems(Update, title_input.run_if(in_state(GameState::Title)))
            .add_systems(OnExit(GameState::Title), cleanup_title)
            .add_systems(OnEnter(GameState::Paused), setup_pause)
            .add_systems(Update, pause_menu_input.run_if(in_state(GameState::Paused)))
            .add_systems(OnExit(GameState::Paused), cleanup_pause)
            .add_systems(OnEnter(GameState::LevelUp), setup_level_up)
            .add_systems(Update, level_up_input.run_if(in_state(GameState::LevelUp)))
            .add_systems(OnExit(GameState::LevelUp), cleanup_level_up)
            .add_systems(OnEnter(GameState::GameOver), setup_game_over)
            .add_systems(
                Update,
                game_over_input.run_if(in_state(GameState::GameOver)),
            )
            .add_systems(OnExit(GameState::GameOver), cleanup_game_over);
    }
}

pub(crate) fn setup_title(mut commands: Commands) {
    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(18),
            ..default()
        },
        TitleUi,
        children![
            (
                Text::new("BEVY SURVIVORS"),
                TextFont { font_size: 64.0, ..default() },
                TextColor(Color::srgb(0.95, 0.9, 1.0)),
            ),
            (
                Text::new("5-minute arena survival\nWASD/Arrows move • Esc pauses\nAuto weapon targets nearest enemy"),
                TextFont { font_size: 25.0, ..default() },
                TextColor(Color::srgb(0.75, 0.78, 0.9)),
                TextLayout::new_with_justify(Justify::Center),
            ),
            (
                Text::new("Press Space or Enter to start"),
                TextFont { font_size: 30.0, ..default() },
                TextColor(Color::srgb(0.55, 0.95, 0.75)),
            ),
        ],
    ));
}

pub(crate) fn cleanup_title(mut commands: Commands, query: Query<Entity, With<TitleUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

pub(crate) fn title_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Playing);
    }
}

pub(crate) fn setup_pause(mut commands: Commands) {
    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        PauseUi,
        children![(
            Text::new("PAUSED\nEsc/P to resume"),
            TextFont {
                font_size: 42.0,
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.95, 1.0)),
            TextLayout::new_with_justify(Justify::Center),
        )],
    ));
}

pub(crate) fn pause_menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
        next_state.set(GameState::Playing);
    }
}

pub(crate) fn cleanup_pause(mut commands: Commands, query: Query<Entity, With<PauseUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

/// Opens the level-up screen and rotates through a tiny set of upgrade choices.
///
/// Real games usually data-drive upgrades. Here the rotation is kept in code so the
/// mechanic is visible to someone learning ECS first.
pub(crate) fn setup_level_up(
    mut commands: Commands,
    progression: Res<Progression>,
    mut choices: ResMut<LevelUpChoices>,
) {
    let rotations = [
        [Upgrade::Damage, Upgrade::FireRate, Upgrade::MoveSpeed],
        [Upgrade::ExtraShot, Upgrade::Damage, Upgrade::PickupRange],
        [Upgrade::FireRate, Upgrade::MoveSpeed, Upgrade::ExtraShot],
    ];
    choices.choices = rotations[(progression.level as usize) % rotations.len()];

    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(12),
            ..default()
        },
        LevelUpUi,
        children![
            (
                Text::new(format!("LEVEL {}", progression.level)),
                TextFont {
                    font_size: 52.0,
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.85, 0.35)),
            ),
            (
                Text::new(format!(
                    "Choose an upgrade:\n1. {}\n2. {}\n3. {}",
                    choices.choices[0].label(),
                    choices.choices[1].label(),
                    choices.choices[2].label()
                )),
                TextFont {
                    font_size: 30.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.92, 1.0)),
                TextLayout::new_with_justify(Justify::Center),
            ),
        ],
    ));
}

pub(crate) fn level_up_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut weapon: ResMut<AutoWeapon>,
    mut choices: ResMut<LevelUpChoices>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let selected = if keys.just_pressed(KeyCode::Digit1) {
        Some(choices.choices[0])
    } else if keys.just_pressed(KeyCode::Digit2) {
        Some(choices.choices[1])
    } else if keys.just_pressed(KeyCode::Digit3) {
        Some(choices.choices[2])
    } else {
        None
    };

    let Some(upgrade) = selected else {
        return;
    };

    match upgrade {
        Upgrade::Damage => weapon.damage *= 1.25,
        Upgrade::FireRate => {
            let new_duration = (weapon.cooldown.duration().as_secs_f32() * 0.8).max(0.16);
            weapon
                .cooldown
                .set_duration(std::time::Duration::from_secs_f32(new_duration));
        }
        Upgrade::MoveSpeed => choices.move_speed_bonus *= 1.12,
        Upgrade::ExtraShot => weapon.shots = (weapon.shots + 1).min(5),
        Upgrade::PickupRange => choices.pickup_bonus *= 1.35,
    }
    next_state.set(GameState::Playing);
}

pub(crate) fn cleanup_level_up(mut commands: Commands, query: Query<Entity, With<LevelUpUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

pub(crate) fn setup_game_over(
    mut commands: Commands,
    clock: Res<RunClock>,
    progression: Res<Progression>,
    player: Query<&Health, With<Player>>,
) {
    let survived = clock.elapsed >= RUN_SECONDS;
    let hp = player
        .single()
        .map(|health| health.current.max(0.0))
        .unwrap_or(0.0);
    let heading = if survived { "VICTORY" } else { "GAME OVER" };
    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(14),
            ..default()
        },
        GameOverUi,
        children![
            (
                Text::new(heading),
                TextFont { font_size: 62.0, ..default() },
                TextColor(Color::srgb(1.0, 0.45, 0.45)),
            ),
            (
                Text::new(format!(
                    "Survived {:.0}s • HP {:.0}\nLevel {} • Defeated {}\nPress R to restart or Esc for title",
                    clock.elapsed.min(RUN_SECONDS),
                    hp,
                    progression.level,
                    progression.enemies_defeated
                )),
                TextFont { font_size: 28.0, ..default() },
                TextColor(Color::srgb(0.9, 0.92, 1.0)),
                TextLayout::new_with_justify(Justify::Center),
            ),
        ],
    ));
}

/// Handles run cleanup before moving to a new state.
///
/// State changes do not automatically remove gameplay entities. We explicitly clean up
/// entities marked with `GameplayEntity` before restarting or returning to title.
pub(crate) fn game_over_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    gameplay: Query<Entity, With<GameplayEntity>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        cleanup_gameplay(&mut commands, &gameplay);
        next_state.set(GameState::Playing);
    } else if keys.just_pressed(KeyCode::Escape) {
        cleanup_gameplay(&mut commands, &gameplay);
        next_state.set(GameState::Title);
    }
}

pub(crate) fn cleanup_game_over(mut commands: Commands, query: Query<Entity, With<GameOverUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
