use bevy::prelude::*;

mod gameplay;
mod model;
mod ui;

use gameplay::*;
use model::*;
use ui::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy Survivors".to_string(),
                resolution: (1280, 720).into(),
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        .init_state::<GameState>()
        .insert_resource(ClearColor(Color::srgb(0.03, 0.025, 0.045)))
        .insert_resource(SpawnClock::default())
        .insert_resource(AutoWeapon::default())
        .insert_resource(RunClock::default())
        .insert_resource(Progression::default())
        .insert_resource(LevelUpChoices::default())
        .add_systems(Startup, setup_camera)
        .add_systems(OnEnter(GameState::Title), setup_title)
        .add_systems(Update, title_input.run_if(in_state(GameState::Title)))
        .add_systems(OnExit(GameState::Title), cleanup_title)
        .add_systems(OnEnter(GameState::Playing), setup_game_if_needed)
        .add_systems(
            Update,
            (
                pause_input,
                player_input,
                enemy_spawn,
                enemy_chase,
                auto_weapon_fire,
                projectile_movement,
                projectile_hits,
                contact_damage,
                xp_pickup,
                run_timer,
                update_hud,
                camera_follow,
            )
                .chain()
                .run_if(in_state(GameState::Playing)),
        )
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
        .add_systems(OnExit(GameState::GameOver), cleanup_game_over)
        .run();
}
