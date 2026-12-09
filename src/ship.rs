use std::f32::consts::FRAC_PI_2;

use avian3d::{
    collision::collider::Collider,
    dynamics::rigid_body::{
        RigidBody,
        forces::{Forces, WriteRigidBodyForces},
        mass_properties::components::ComputedCenterOfMass,
    },
    schedule::{PhysicsSchedule, PhysicsStepSystems},
};
use bevy::{color::palettes::basic, prelude::*};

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
            Mesh3d(asset_value(Cuboid::new(10., 1., 2.)))
            Collider::cuboid(10., 1., 2.)
            MeshMaterial3d::<StandardMaterial>(asset_value(Color::WHITE))
            Children [
                Camera3d
                Transform::from_xyz(0., 5., 15.)
                --
                Thruster::Left
                Transform::from_xyz(-6., 0., 0.)
                @Ship::thruster()
                --
                Thruster::Right
                Transform::from_xyz(6., 0., 0.)
                @Ship::thruster()
            ]
        }
    }

    fn thruster() -> impl Scene {
        bsn! {
            Mesh3d(asset_value(Cylinder::new(0.2, 1.5)))
            Collider::cylinder(0.2, 1.5)
            MeshMaterial3d::<StandardMaterial>(asset_value(Color::from(basic::RED)))
        }
    }
}

const STICK_DEADZONE: f32 = 0.1;
const THRUST: f32 = 1.0;

fn apply_deadzone(stick: Vec2) -> Vec2 {
    let length = stick.length();
    if length < STICK_DEADZONE {
        Vec2::ZERO
    } else {
        stick.normalize() * ((length - STICK_DEADZONE) / (1.0 - STICK_DEADZONE))
    }
}

fn apply_thrusters(
    ship: Single<(Forces, &ComputedCenterOfMass, &GlobalTransform), With<Ship>>,
    mut thrusters: Query<(&Thruster, &mut Transform, &GlobalTransform)>,
    gamepads: Query<&Gamepad>,
    mut gizmos: Gizmos,
) {
    let (mut forces, ship_com, ship_global_transform) = ship.into_inner();
    for gamepad in &gamepads {
        for (thruster, mut thruster_transform, thruster_global_transform) in &mut thrusters {
            match thruster {
                Thruster::Left => {
                    if !gamepad
                        .any_pressed([GamepadButton::LeftTrigger, GamepadButton::LeftTrigger2])
                    {
                        thruster_transform.rotation = Quat::IDENTITY;
                        continue;
                    }
                }
                Thruster::Right => {
                    if !gamepad
                        .any_pressed([GamepadButton::RightTrigger, GamepadButton::RightTrigger2])
                    {
                        thruster_transform.rotation = Quat::IDENTITY;
                        continue;
                    }
                }
            };

            let tilt = apply_deadzone(gamepad.right_stick());
            if tilt != Vec2::ZERO {
                thruster_transform.rotation = Quat::from_axis_angle(
                    Vec3::new(-tilt.y, 0., -tilt.x),
                    tilt.length() * FRAC_PI_2,
                );
            }

            let force = apply_deadzone(gamepad.left_stick());
            if force != Vec2::ZERO {
                // Direction the thruster points (exhaust), in the ship's local frame.
                // It lies parallel to the disc surface.
                let exhaust = thruster_transform
                    .rotation
                    .mul_vec3(Vec3::new(force.x, 0., -force.y));
                let thrust = -exhaust * THRUST;

                let origin = thruster_global_transform.transform_point(Vec3::new(0., 0.15, 0.));
                gizmos.arrow(
                    origin,
                    origin + ship_global_transform.rotation() * exhaust * 2.,
                    basic::YELLOW,
                );

                // Apply force in local space instead of `apply_force_at_point` to avoid
                // https://github.com/avianphysics/avian/discussions/910
                let thruster_ship_local = thruster_global_transform
                    .reparented_to(ship_global_transform)
                    .translation;
                let r = thruster_ship_local - ship_com.0;
                forces.apply_local_force(thrust);
                forces.apply_local_torque(r.cross(thrust));
            }
        }
    }
}
