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

            let tilt = gamepad.right_stick();
            if tilt != Vec2::ZERO {
                thruster_transform.rotation =
                    Quat::from_axis_angle(Vec3::new(-tilt.y, 0., -tilt.x), tilt.length());
            }

            let force = gamepad.left_stick();
            if force != Vec2::ZERO {
                let rotated_force = thruster_transform
                    .rotation
                    .mul_vec3(Vec3::new(force.x, 0., -force.y));
                let origin = thruster_global_transform.transform_point(Vec3::new(0., 0.15, 0.));
                gizmos.arrow(origin, origin + rotated_force * 2., basic::YELLOW);

                // Apply force in local space instead of `apply_force_at_point` to avoid
                // https://github.com/avianphysics/avian/discussions/910
                let thruster_ship_local = thruster_global_transform
                    .reparented_to(ship_global_transform)
                    .translation;
                forces.apply_local_force(thruster_ship_local - ship_com.0 - rotated_force);
            }
        }
    }
}
