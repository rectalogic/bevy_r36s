use avian3d::{PhysicsPlugins, collision::collider::Collider, dynamics::rigid_body::RigidBody};
use bevy::{
    color::palettes::basic,
    dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin, InfiniteGridSettings},
    prelude::*,
};

use crate::ship::{Ship, ShipPlugin};

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((PhysicsPlugins::default(), InfiniteGridPlugin, ShipPlugin))
            .insert_resource(avian3d::dynamics::integrator::Gravity::ZERO)
            .add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn_scene_list(bsn_list! {
        @Ship
        Transform::from_xyz(4., 5., 20.).looking_at(Vec3::ZERO, Dir3::Y)
        --
        Mesh3d(asset_value(Cuboid::new(1., 1.,1.)))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::from(basic::RED)))
        --
        PointLight
        Transform::from_xyz(3.0, 3.0, 2.0)
    });
    commands.spawn_scene_list(world());
}

fn world() -> impl SceneList {
    bsn_list! {
        @axes()
        --
        InfiniteGrid
        InfiniteGridSettings {
            x_axis_color: basic::RED,
            z_axis_color: basic::BLUE,
            minor_line_color: Color::srgb(0.3, 0.3, 0.3),
            major_line_color: Color::srgb(0.0, 0.0, 0.0),
            major_line_interval: 3,
        }
        RigidBody::Static
        Collider::half_space(Vec3::Y)
    }
}

fn axes() -> impl Scene {
    let mut gizmo_asset = GizmoAsset::default();
    const CELLS: u32 = 100;
    const SPACING: f32 = 1.;
    let cells = UVec2::splat(CELLS);
    let spacing = Vec2::splat(SPACING);
    let alpha = 0.3;

    let translation = Vec3::new(0., (CELLS as f32 * SPACING) / 2., 0.);

    let xy_iso = Isometry3d::from_translation(translation);
    gizmo_asset
        .grid(xy_iso, cells, spacing, Srgba::new(1.0, 0.0, 0.0, alpha))
        .outer_edges();

    let yz_iso = Isometry3d::new(
        translation,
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
