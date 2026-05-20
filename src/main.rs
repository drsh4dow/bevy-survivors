//! Application entry point.
//!
//! Keep this file small on purpose: in Bevy, `main` should usually assemble plugins and
//! global app configuration, while gameplay code lives in systems inside feature modules.

use bevy::prelude::*;

mod gameplay;
mod model;
mod ui;

use gameplay::GameplayPlugin;
use model::GameState;
use ui::UiPlugin;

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
        .add_plugins((GameplayPlugin, UiPlugin))
        .run();
}
