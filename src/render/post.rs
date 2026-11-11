//! Fullscreen PS2 / CRT post stack — dither, pixelate, chroma, scanlines, vignette.

// ShaderType generates unused `check` helpers for uniform layout validation.
#![allow(dead_code)]

use bevy::asset::{load_internal_asset, weak_handle, RenderAssetUsages};
use bevy::core_pipeline::core_3d::graph::{Core3d, Node3d};
use bevy::core_pipeline::fullscreen_vertex_shader::fullscreen_shader_vertex_state;
use bevy::ecs::query::QueryItem;
use bevy::image::ImageSampler;
use bevy::picking::prelude::Pickable;
use bevy::prelude::*;
use bevy::render::extract_component::{
    ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
    UniformComponentPlugin,
};
use bevy::render::render_graph::{
    NodeRunError, RenderGraphApp, RenderGraphContext, RenderLabel, ViewNode, ViewNodeRunner,
};
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderDevice};
use bevy::render::view::ViewTarget;
use bevy::render::RenderApp;
use bevy::ui::FocusPolicy;

const PS2_POST_SHADER: Handle<Shader> = weak_handle!("a7c91e2b-4f08-4d55-9e1a-6b2c8d0f3a11");

/// Camera component that enables the PS2 retro post stack.
#[derive(Component, Clone, Copy, ExtractComponent, ShaderType)]
pub struct Ps2PostSettings {
    pub intensity: f32,
    pub pixel_scale: f32,
    pub color_steps: f32,
    pub aberration: f32,
    pub scanline: f32,
    pub vignette: f32,
    pub dither: f32,
    pub grain: f32,
    pub time: f32,
    pub _pad0: f32,
    pub _pad1: f32,
    pub _pad2: f32,
}

impl Default for Ps2PostSettings {
    fn default() -> Self {
        Self {
            intensity: 1.0,
            pixel_scale: 2.75,
            color_steps: 18.0,
            aberration: 0.0018,
            scanline: 0.18,
            vignette: 0.42,
            dither: 0.55,
            grain: 0.045,
            time: 0.0,
            _pad0: 0.0,
            _pad1: 0.0,
            _pad2: 0.0,
        }
    }
}

#[derive(Component)]
struct CrtOverlay;

fn spawn_crt_overlay(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Tiny repeating scanline strip over the whole UI stack (menus + HUD).
    let mut img = Image::new_fill(
        Extent3d {
            width: 2,
            height: 4,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    for y in 0..4u32 {
        for x in 0..2u32 {
            let i = ((y * 2 + x) * 4) as usize;
            let dark = y % 2 == 1;
            let a = if dark { 42u8 } else { 0u8 };
            img.data.as_mut().unwrap()[i..i + 4].copy_from_slice(&[8, 14, 10, a]);
        }
    }
    img.sampler = ImageSampler::nearest();
    let handle = images.add(img);

    commands.spawn((
        CrtOverlay,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        ImageNode {
            image: handle,
            color: Color::srgba(0.75, 1.0, 0.7, 0.16),
            image_mode: NodeImageMode::Tiled {
                tile_x: true,
                tile_y: true,
                stretch_value: 1.0,
            },
            ..default()
        },
        ZIndex(900),
        FocusPolicy::Pass,
        // Fullscreen chrome must not steal UI hits / hover from HUD or shop.
        Pickable::IGNORE,
    ));

    // Soft CRT corner shade.
    commands.spawn((
        CrtOverlay,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.05, 0.03, 0.08)),
        ZIndex(901),
        FocusPolicy::Pass,
        Pickable::IGNORE,
    ));
}

pub struct Ps2PostPlugin;

impl Plugin for Ps2PostPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, PS2_POST_SHADER, "ps2_post.wgsl", Shader::from_wgsl);
        app.add_plugins((
            ExtractComponentPlugin::<Ps2PostSettings>::default(),
            UniformComponentPlugin::<Ps2PostSettings>::default(),
        ))
        .add_systems(Startup, spawn_crt_overlay)
        .add_systems(Update, tick_ps2_time);

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_render_graph_node::<ViewNodeRunner<Ps2PostNode>>(Core3d, Ps2PostLabel)
            .add_render_graph_edges(
                Core3d,
                (
                    Node3d::Tonemapping,
                    Ps2PostLabel,
                    Node3d::EndMainPassPostProcessing,
                ),
            );
    }

    fn finish(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app.init_resource::<Ps2PostPipeline>();
    }
}

fn tick_ps2_time(time: Res<Time>, mut q: Query<&mut Ps2PostSettings>) {
    for mut s in &mut q {
        s.time = time.elapsed_secs();
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
struct Ps2PostLabel;

#[derive(Default)]
struct Ps2PostNode;

impl ViewNode for Ps2PostNode {
    type ViewQuery = (
        &'static ViewTarget,
        &'static Ps2PostSettings,
        &'static DynamicUniformIndex<Ps2PostSettings>,
    );

    fn run(
        &self,
        _graph: &mut RenderGraphContext,
        render_context: &mut RenderContext,
        (view_target, _settings, settings_index): QueryItem<Self::ViewQuery>,
        world: &World,
    ) -> Result<(), NodeRunError> {
        let pipeline_res = world.resource::<Ps2PostPipeline>();
        let pipeline_cache = world.resource::<PipelineCache>();
        let Some(pipeline) = pipeline_cache.get_render_pipeline(pipeline_res.pipeline_id) else {
            return Ok(());
        };

        let settings_uniforms = world.resource::<ComponentUniforms<Ps2PostSettings>>();
        let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
            return Ok(());
        };

        let post_process = view_target.post_process_write();
        let bind_group = render_context.render_device().create_bind_group(
            "ps2_post_bind_group",
            &pipeline_res.layout,
            &BindGroupEntries::sequential((
                post_process.source,
                &pipeline_res.sampler,
                settings_binding.clone(),
            )),
        );

        let mut render_pass = render_context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("ps2_post_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post_process.destination,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        render_pass.set_render_pipeline(pipeline);
        render_pass.set_bind_group(0, &bind_group, &[settings_index.index()]);
        render_pass.draw(0..3, 0..1);
        Ok(())
    }
}

#[derive(Resource)]
struct Ps2PostPipeline {
    layout: BindGroupLayout,
    sampler: Sampler,
    pipeline_id: CachedRenderPipelineId,
}

impl FromWorld for Ps2PostPipeline {
    fn from_world(world: &mut World) -> Self {
        let render_device = world.resource::<RenderDevice>();
        let layout = render_device.create_bind_group_layout(
            "ps2_post_bind_group_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    uniform_buffer::<Ps2PostSettings>(true),
                ),
            ),
        );

        let sampler = render_device.create_sampler(&SamplerDescriptor {
            label: Some("ps2_post_sampler"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        });

        let pipeline_id =
            world
                .resource_mut::<PipelineCache>()
                .queue_render_pipeline(RenderPipelineDescriptor {
                    label: Some("ps2_post_pipeline".into()),
                    layout: vec![layout.clone()],
                    vertex: fullscreen_shader_vertex_state(),
                    fragment: Some(FragmentState {
                        shader: PS2_POST_SHADER.clone(),
                        shader_defs: vec![],
                        entry_point: "fragment".into(),
                        targets: vec![Some(ColorTargetState {
                            // Camera uses HDR + Bloom.
                            format: ViewTarget::TEXTURE_FORMAT_HDR,
                            blend: None,
                            write_mask: ColorWrites::ALL,
                        })],
                    }),
                    primitive: PrimitiveState::default(),
                    depth_stencil: None,
                    multisample: MultisampleState::default(),
                    push_constant_ranges: vec![],
                    zero_initialize_workgroup_memory: false,
                });

        Self {
            layout,
            sampler,
            pipeline_id,
        }
    }
}
