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
        Transform::from_xyz(4., 15., 20.).looking_at(Vec3::ZERO, Dir3::Y)
        --
        @axes()
        --
        Mesh3d(asset_value(Cuboid::new(1., 1.,1.)))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::from(bevy::color::palettes::basic::RED)))
        --
        PointLight
        Transform::from_xyz(3.0, 3.0, 2.0)
    });
}

fn axes() -> impl Scene {
    let mut gizmo_asset = GizmoAsset::default();
    let cells = UVec2::splat(100);
    let spacing = Vec2::splat(1.);
    let alpha = 0.3;

    gizmo_asset
        .grid(
            Isometry3d::IDENTITY,
            cells,
            spacing,
            Srgba::new(1.0, 0.0, 0.0, alpha),
        )
        .outer_edges();

    let xz_iso = Isometry3d::new(
        -Vec3::ZERO,
        -Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
    );
    gizmo_asset
        .grid(xz_iso, cells, spacing, Srgba::new(0.0, 1.0, 0.0, alpha))
        .outer_edges();

    let yz_iso = Isometry3d::new(
        -Vec3::ZERO,
        -Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
    );
    gizmo_asset
        .grid(yz_iso, cells, spacing, Srgba::new(0.0, 0.0, 1.0, alpha))
        .outer_edges();

    bsn! {
        Gizmo {
            handle: asset_value(gizmo_asset),
            line_config: GizmoLineConfig { width: 3.0, perspective: true }
        }
    }
}
