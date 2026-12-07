use avian3d::{
    collision::collider::Collider,
    dynamics::rigid_body::{
        RigidBody,
        forces::{Forces, WriteRigidBodyForces},
    },
    schedule::{PhysicsSchedule, PhysicsSystems},
};
use bevy::prelude::*;

pub struct ShipPlugin;

impl Plugin for ShipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, setup).add_systems(
            PhysicsSchedule,
            apply_thrusters.after(PhysicsSystems::StepSimulation),
        );
    }
}

#[derive(Component, Copy, Clone, Default)]
struct Ship;

#[derive(Component, Copy, Clone, Default)]
enum Thruster {
    #[default]
    Left,
    Right,
}

fn setup(mut commands: Commands, camera: Single<Entity, With<Camera3d>>) {
    commands
        .entity(*camera)
        .insert((Ship, RigidBody::Dynamic))
        .queue_spawn_related_scenes::<Children>(bsn_list! {
            Transform::from_xyz(0., -1., -3.)
            Mesh3d(asset_value(Cuboid::new(1., 0.1, 0.25)))
            Collider::cuboid(1., 0.1, 0.25)
            MeshMaterial3d::<StandardMaterial>(asset_value(Color::WHITE))
            Children [
                Thruster::Left
                Transform::from_xyz(-0.5, 0., 0.)
                --
                Thruster::Right
                Transform::from_xyz(0.5, 0., 0.)
            ]
        });
}

fn apply_thrusters(
    mut ship: Single<Forces, With<Ship>>,
    thrusters: Query<(&Thruster, &GlobalTransform)>,
    gamepads: Query<&Gamepad>,
) {
    for gamepad in &gamepads {
        for (thruster, thruster_transform) in &thrusters {
            let stick = match thruster {
                Thruster::Left => gamepad.left_stick(),
                Thruster::Right => gamepad.right_stick(),
            };
            if stick != Vec2::ZERO {
                // XXX need to convert stick to a force Vec3 taking into account any rotation of the ship
                ship.apply_force_at_point(force, thruster_transform.translation());
            }
        }
    }
}
