use avian3d::PhysicsPlugins;
use bevy::prelude::*;

use crate::ship::ShipPlugin;

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((PhysicsPlugins::default(), ShipPlugin))
            .add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn_scene_list(bsn_list! {
        Camera3d
        --
        PointLight
        Transform::from_xyz(3.0, 3.0, 2.0)
    });
}
