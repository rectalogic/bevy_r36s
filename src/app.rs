use avian3d::{PhysicsPlugins, dynamics::integrator::Gravity};
use bevy::prelude::*;

use crate::ship::{Ship, ShipPlugin};

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((PhysicsPlugins::default(), ShipPlugin))
            .insert_resource(Gravity::ZERO)
            .add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn_scene_list(bsn_list! {
        @Ship
        --
        Transform::from_xyz(0., 0., -5.)
        Mesh3d(asset_value(Cuboid::new(1., 1.,1.)))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::from(bevy::color::palettes::basic::RED)))
        --
        PointLight
        Transform::from_xyz(3.0, 3.0, 2.0)
    });
}
