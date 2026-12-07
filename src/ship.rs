use avian3d::{
    collision::collider::Collider,
    dynamics::rigid_body::{
        RigidBody,
        forces::{Forces, WriteRigidBodyForces},
        mass_properties::components::ComputedCenterOfMass,
    },
    schedule::{PhysicsSchedule, PhysicsStepSystems},
};
use bevy::prelude::*;

pub struct ShipPlugin;

impl Plugin for ShipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PhysicsSchedule,
            apply_thrusters
                .in_set(PhysicsStepSystems::First)
                .ambiguous_with_all(),
        );
    }
}

#[derive(Component, Copy, Clone, Default)]
enum Thruster {
    #[default]
    Left,
    Right,
}

#[derive(SceneComponent, Copy, Clone, Default)]
pub struct Ship;

impl Ship {
    fn scene() -> impl Scene {
        bsn! {
            Ship
            RigidBody::Dynamic
            Camera3d
            Children [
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
            ]
        }
    }
}

const MAX_THRUST: f32 = 0.1; // newtons
const STICK_DEADZONE: f32 = 0.15;

fn apply_deadzone(stick: Vec2) -> Vec2 {
    let magnitude = stick.length();
    if magnitude <= STICK_DEADZONE {
        Vec2::ZERO
    } else {
        let scaled = (magnitude - STICK_DEADZONE) / (1.0 - STICK_DEADZONE);
        stick / magnitude * scaled
    }
}

fn apply_thrusters(
    ship: Single<(Forces, &ComputedCenterOfMass, &GlobalTransform), With<Ship>>,
    thrusters: Query<(&Thruster, &GlobalTransform)>,
    gamepads: Query<&Gamepad>,
) {
    let (mut forces, com, ship_transform) = ship.into_inner();
    for gamepad in &gamepads {
        for (thruster, thruster_transform) in &thrusters {
            let (stick, button_modifier) = match thruster {
                Thruster::Left => (
                    apply_deadzone(gamepad.left_stick()),
                    [GamepadButton::LeftTrigger, GamepadButton::LeftTrigger2],
                ),
                Thruster::Right => (
                    apply_deadzone(gamepad.right_stick()),
                    [GamepadButton::RightTrigger, GamepadButton::RightTrigger2],
                ),
            };
            if stick != Vec2::ZERO {
                let local_force = if gamepad.any_pressed(button_modifier) {
                    // Force in YZ plane
                    Vec3::new(0.0, stick.x, stick.y) * MAX_THRUST
                } else {
                    // Force in XZ plane
                    Vec3::new(stick.x, 0.0, stick.y) * MAX_THRUST
                };

                // Apply force/torque in local space instead of `apply_force_at_point` to avoid
                // https://github.com/avianphysics/avian/discussions/910
                let thruster_local = thruster_transform.reparented_to(ship_transform).translation;
                let local_offset = thruster_local - com.0;
                let local_torque = local_offset.cross(local_force);

                forces.apply_local_force(local_force);
                forces.apply_local_torque(local_torque);
            }
        }
    }
}
