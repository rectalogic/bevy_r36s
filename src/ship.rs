use bevy::prelude::*;

pub struct ShipPlugin;

impl Plugin for ShipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, setup);
    }
}

fn setup(mut commands: Commands, camera: Single<Entity, With<Camera3d>>) {
    commands
        .entity(*camera)
        .queue_spawn_related_scenes::<Children>(bsn_list! {
            Transform::from_xyz(0., -1., -3.)
            Mesh3d(asset_value(Cuboid::new(1., 0.1, 0.25)))
            MeshMaterial3d::<StandardMaterial>(asset_value(Color::WHITE))
        });
}
