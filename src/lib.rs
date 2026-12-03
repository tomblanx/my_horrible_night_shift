use bevy::prelude::*;
use bevy_enhanced_input::{EnhancedInputPlugin, context::InputContextAppExt};
use setup::*;

mod asset_loader;
mod setup;

pub fn app() -> App {
    let mut app = App::new();
    app.add_plugins(EnhancedInputPlugin)
        .add_input_context::<FlyCam>()
        .add_observer(apply_movement)
        .add_observer(rotate)
        .add_observer(zoom)
        .add_observer(capture_cursor)
        .add_observer(release_cursor)
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (setup_scene, setup_controller));

    app
}
