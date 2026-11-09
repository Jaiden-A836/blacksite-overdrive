//! Retro surface shading via Bevy ExtendedMaterial (quantize + dither).
//! WGSL: `src/render/retro_surface.wgsl` (loaded as an internal asset).

use bevy::asset::{load_internal_asset, weak_handle};
use bevy::pbr::{ExtendedMaterial, MaterialExtension, OpaqueRendererMethod};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef};

const RETRO_SHADER_HANDLE: Handle<Shader> = weak_handle!("1347c9b7-c46a-48e7-b7b8-023a354b7cac");

pub type RetroMaterial = ExtendedMaterial<StandardMaterial, RetroExtension>;

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct RetroExtension {
    #[uniform(100)]
    pub quantize_steps: u32,
}

impl MaterialExtension for RetroExtension {
    fn fragment_shader() -> ShaderRef {
        RETRO_SHADER_HANDLE.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        RETRO_SHADER_HANDLE.into()
    }
}

pub fn retro_textured(tex: Handle<Image>, metallic: f32, roughness: f32) -> RetroMaterial {
    RetroMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex),
            perceptual_roughness: roughness,
            metallic,
            reflectance: 0.08,
            opaque_render_method: OpaqueRendererMethod::Forward,
            ..default()
        },
        extension: RetroExtension { quantize_steps: 12 },
    }
}

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            RETRO_SHADER_HANDLE,
            "render/retro_surface.wgsl",
            Shader::from_wgsl
        );
        app.add_plugins(MaterialPlugin::<RetroMaterial>::default());
    }
}
