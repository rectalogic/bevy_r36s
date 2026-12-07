use bevy::prelude::*;
use bevy_r36s::AppPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: (640, 480).into(),
                    ..default()
                }),
                ..default()
            }),
            AppPlugin,
        ))
        .run();
}
