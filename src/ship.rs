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
            Camera3d
            Children [
                Transform::from_xyz(0., -5., -15.)
                Mesh3d(asset_value(Cuboid::new(10., 1., 2.)))
                Collider::cuboid(10., 1., 2.)
                MeshMaterial3d::<StandardMaterial>(asset_value(Color::WHITE))
                Children [
                    Thruster::Left
                    Transform::from_xyz(-6., 0., 0.)
                    @Ship::thruster()
                    --
                    Thruster::Right
                    Transform::from_xyz(6., 0., 0.)
                    @Ship::thruster()
                ]
            ]
        }
    }

    fn thruster() -> impl Scene {
        bsn! {
            Mesh3d(asset_value(Cylinder::new(1., 0.2)))
            Collider::cylinder(1., 0.2)
            MeshMaterial3d::<StandardMaterial>(asset_value(Color::from(basic::RED)))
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
    mut thrusters: Query<(&Thruster, &mut Transform, &GlobalTransform)>,
    gamepads: Query<&Gamepad>,
    mut gizmos: Gizmos,
) {
    let (mut forces, com, ship_global_transform) = ship.into_inner();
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
            let tilt = gamepad.right_stick();
            if tilt != Vec2::ZERO {
                thruster_transform.rotation =
                    Quat::from_axis_angle(Vec3::new(-tilt.y, 0., -tilt.x), tilt.length());
            }

            let force = gamepad.left_stick();
            if force != Vec2::ZERO {
                let force_xz = Vec3::new(force.x, 0., -force.y);
                let force_xz = thruster_transform.rotation.mul_vec3(force_xz);
                let origin = thruster_global_transform.translation();
                let end = origin + force_xz * 5.;
                gizmos.arrow(origin, end, basic::YELLOW);
            }

            //             if gamepad.any_pressed([GamepadButton::LeftTrigger, GamepadButton::LeftTrigger2]) {
            //                 let stick = gamepad.left_stick();
            //             }
            //             let (stick, button_modifier) = match thruster {
            //                 Thruster::Left => (
            //                     apply_deadzone(gamepad.left_stick()),
            //                     [GamepadButton::LeftTrigger, GamepadButton::LeftTrigger2],
            //                 ),
            //                 Thruster::Right => (
            //                     apply_deadzone(gamepad.right_stick()),
            //                     [GamepadButton::RightTrigger, GamepadButton::RightTrigger2],
            //                 ),
            //             };
            //             if stick != Vec2::ZERO {
            //                 let local_force = if gamepad.any_pressed(button_modifier) {
            //                     // Force in YZ plane
            //                     Vec3::new(0.0, stick.x, stick.y) * MAX_THRUST
            //                 } else {
            //                     // Force in XZ plane
            //                     Vec3::new(stick.x, 0.0, stick.y) * MAX_THRUST
            //                 };
            //
            //                 // Apply force/torque in local space instead of `apply_force_at_point` to avoid
            //                 // https://github.com/avianphysics/avian/discussions/910
            //                 let thruster_local = thruster_global_transform.reparented_to(ship_global_transform).translation;
            //                 let local_offset = thruster_local - com.0;
            //                 let local_torque = local_offset.cross(local_force);
            //
            //                 forces.apply_local_force(local_force);
            //                 forces.apply_local_torque(local_torque);
            //             }
        }
    }
}
