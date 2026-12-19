#![forbid(unsafe_code)]

pub mod anatomy;
pub mod anatomy_rig;
pub mod bindings;
pub mod bridge;
pub mod combat_feedback;
pub mod controls;
pub mod frame;
pub mod hybrid;
pub mod gpu_scene;
pub mod interface;
mod materials;
pub mod graphics_profile;
pub mod industrial;
pub mod movement_config;
pub mod native;
pub mod native_core;
pub mod native_map;
pub mod native_player;
pub mod native_presentation;
pub mod native_world;
mod navigation;
pub mod pacing;
mod runtime_anatomy;
pub mod spatial;
pub mod spatial_protocol;
mod viewmodel;
pub use viewmodel::volume::GpuViewmodel;
