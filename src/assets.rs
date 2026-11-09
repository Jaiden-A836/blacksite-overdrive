//! Shared meshes and materials used for props, particles, enemies and viewmodels.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;

#[derive(Resource)]
pub struct GameAssets {
    pub cube: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    /// Upright quad for Doom-style enemy billboards (XY plane, faces +Z).
    pub quad: Handle<Mesh>,
    pub spark: Handle<StandardMaterial>,
    pub fire: Handle<StandardMaterial>,
    pub blood: Handle<StandardMaterial>,
    /// Flat matte pools / wall smears (not emissive).
    pub blood_pool: Handle<StandardMaterial>,
    /// Darker dried-blood smear.
    pub blood_dark: Handle<StandardMaterial>,
    /// Bright arterial spray.
    pub arterial: Handle<StandardMaterial>,
    /// Soft flesh/gib chunk tone.
    pub flesh: Handle<StandardMaterial>,
    /// Wall bullet pockmark.
    pub bullet_hole: Handle<StandardMaterial>,
    /// Explosion / rocket scorch.
    pub scorch: Handle<StandardMaterial>,
    pub smoke: Handle<StandardMaterial>,
    pub white: Handle<StandardMaterial>,
    pub cyan: Handle<StandardMaterial>,
    pub green: Handle<StandardMaterial>,
    pub red: Handle<StandardMaterial>,
    pub debris: Handle<StandardMaterial>,
    pub gold: Handle<StandardMaterial>,
    pub magenta: Handle<StandardMaterial>,
    pub gun_dark: Handle<StandardMaterial>,
    pub gun_mid: Handle<StandardMaterial>,
    pub head: Handle<StandardMaterial>,
}

pub fn glow(materials: &mut Assets<StandardMaterial>, color: Color) -> Handle<StandardMaterial> {
    let linear = color.to_linear();
    materials.add(StandardMaterial {
        base_color: color,
        emissive: linear * 5.5,
        unlit: true,
        ..default()
    })
}

pub fn matte(materials: &mut Assets<StandardMaterial>, color: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.05,
        ..default()
    })
}

pub fn setup_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let render_only = |mut mesh: Mesh| {
        mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
        mesh
    };
    let assets = GameAssets {
        cube: meshes.add(render_only(Cuboid::new(1.0, 1.0, 1.0).mesh().build())),
        sphere: meshes.add(render_only(
            Sphere::new(0.5)
                .mesh()
                .ico(0)
                .unwrap_or_else(|_| Sphere::new(0.5).mesh().uv(6, 4)),
        )),
        cylinder: meshes.add(render_only(
            Cylinder::new(0.5, 1.0).mesh().resolution(8).build(),
        )),
        quad: meshes.add(render_only(Rectangle::new(1.0, 1.0).mesh().build())),
        spark: glow(&mut materials, Color::srgb(1.0, 0.9, 0.35)),
        fire: glow(&mut materials, Color::srgb(1.0, 0.45, 0.08)),
        blood: glow(&mut materials, Color::srgb(0.85, 0.04, 0.05)),
        blood_pool: matte(&mut materials, Color::srgb(0.52, 0.02, 0.03)),
        blood_dark: matte(&mut materials, Color::srgb(0.28, 0.02, 0.03)),
        arterial: glow(&mut materials, Color::srgb(1.0, 0.08, 0.05)),
        flesh: matte(&mut materials, Color::srgb(0.62, 0.22, 0.2)),
        bullet_hole: matte(&mut materials, Color::srgb(0.08, 0.07, 0.07)),
        scorch: matte(&mut materials, Color::srgb(0.12, 0.09, 0.07)),
        smoke: glow(&mut materials, Color::srgb(0.25, 0.25, 0.27)),
        white: glow(&mut materials, Color::srgb(1.0, 1.0, 1.0)),
        cyan: glow(&mut materials, Color::srgb(0.2, 0.9, 1.0)),
        green: glow(&mut materials, Color::srgb(0.2, 1.0, 0.4)),
        red: glow(&mut materials, Color::srgb(1.0, 0.1, 0.1)),
        debris: matte(&mut materials, Color::srgb(0.3, 0.28, 0.25)),
        gold: glow(&mut materials, Color::srgb(1.0, 0.78, 0.15)),
        magenta: glow(&mut materials, Color::srgb(1.0, 0.15, 0.85)),
        gun_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.1, 0.1, 0.12),
            perceptual_roughness: 0.45,
            metallic: 0.82,
            reflectance: 0.35,
            ..default()
        }),
        gun_mid: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.3, 0.33),
            perceptual_roughness: 0.55,
            metallic: 0.65,
            reflectance: 0.28,
            ..default()
        }),
        head: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.18, 0.16),
            perceptual_roughness: 0.85,
            metallic: 0.05,
            reflectance: 0.08,
            ..default()
        }),
    };
    commands.insert_resource(assets);
}
