use bevy::asset::weak_handle;
use bevy::{prelude::*, render::render_resource::TextureFormat};

// --------------------------------------
pub(crate) const COMMON_SHADER: Handle<Shader> =
    weak_handle!("00000000-001b-b882-3230-d3438c915981");
pub(crate) const SDF_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
pub(crate) const CASCADE_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
