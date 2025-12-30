use bevy::prelude::*;

use crate::handler::{Config, VisionLine};

pub fn setup(
    config: Res<Config>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window_query: Query<&Window>,
) {
    commands.spawn(Camera2d);

    let Ok(window) = window_query.single() else {
        warn!("Window not available yet, skipping setup");
        return;
    };

    // Function to create a horizontal vision line segment, should be long enough to cover the window diagonally, hence we use sqrt(width^2 + height^2)/2
    // We create left and right vision lines based on the sign of position
    let half_diagonal = (window.width().powi(2) + window.height().powi(2)).sqrt() / 2.0;
    let vision_line_setup = |i: i32| {
        Segment2d::new(
            Vec2::new(i.signum() as f32 * half_diagonal, 0.0),
            Vec2::new(0.0, 0.0),
        )
    };

    // Start visualization at the bottom center of the window
    let translation_vector_setup = Vec3::new(0.0, -window.height() / 2.0, 0.0);

    // Add horizontal vision lines to be moved in the update system
    let vision_lines = (-config.line_density..0)
        .chain(1..=config.line_density)
        .map(move |i| {
            (
                Transform::from_translation(translation_vector_setup),
                Mesh2d(meshes.add(vision_line_setup(i))),
                MeshMaterial2d(materials.add(Color::hsl(
                    i.abs() as f32 * config.color_hue_step % 360.0,
                    config.color_saturation,
                    config.color_lightness,
                ))),
                VisionLine::new(i, translation_vector_setup.y),
            )
        })
        .collect::<Vec<_>>();

    commands.spawn_batch(vision_lines);
}
