use bevy::prelude::*;

pub mod handler;

fn main() {
    let mut app = App::new();
    app.add_plugins((DefaultPlugins, handler::HandlerPlugin));
    #[cfg(not(target_arch = "wasm32"))]
    app.run();
}
