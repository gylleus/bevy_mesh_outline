use bevy::prelude::*;

use bevy::asset::{Handle, uuid_handle};

pub(crate) const MASK_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("4c41a7eb-b802-4e76-97f1-3327d80743dd");

pub(crate) const FLOOD_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("a06a9919-18e3-4e91-a312-a1463bb6d719");

pub(crate) const COMPOSE_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("6fe0f3ef-e31f-40e7-a20a-ed002ac4bb3f");

/// Inserts an internal WESL shader under a stable `embedded://` path.
fn load_wesl_shader(app: &mut App, handle: Handle<Shader>, name: &str, source: &'static str) {
    app.world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(
            handle.id(),
            Shader::from_wesl(source, format!("embedded://bevy_mesh_outline/{name}")),
        )
        .unwrap();
}

pub(crate) fn load_shaders(app: &mut App) {
    load_wesl_shader(app, MASK_SHADER_HANDLE, "mask.wesl", include_str!("mask.wesl"));
    load_wesl_shader(app, FLOOD_SHADER_HANDLE, "flood.wesl", include_str!("flood.wesl"));
    load_wesl_shader(
        app,
        COMPOSE_SHADER_HANDLE,
        "compose_output.wesl",
        include_str!("compose_output.wesl"),
    );
}
