use bevy::prelude::*;

use crate::handler::{Config, MovementTimer, VisionLine};

pub fn update(
    time: Res<Time>,
    config: Res<Config>,
    mut timer: ResMut<MovementTimer>,
    mut entity_query: Query<(&mut Transform, &mut VisionLine)>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    for (mut transform, mut vision_line) in entity_query.iter_mut() {
        // First define the old and new parameter that controls both translation and rotation for the perspective vision
        let old_parameter = config.timer_duration_in_seconds * vision_line.iteration as f32;
        let new_parameter = old_parameter + config.timer_duration_in_seconds;

        // Handle translation along y-axis
        let old_translation_y = vision_line.translation_y;
        // Calculate height based on old parameter to ensure consistent movement speed
        let height = if old_parameter < config.duration_till_stable_view {
            // For the setup frame, old_parameter is 0, and old_translation_y is - half height of the window, so we get correct height
            // For further frames, it follows from the translation_y update for the new parameter below
            -old_translation_y / (config.duration_till_stable_view - old_parameter)
        } else {
            0.0
        };

        if new_parameter <= config.duration_till_stable_view {
            // This formula ensures that at new_parameter == duration_till_stable_view, translation_y becomes 0
            vision_line.translation_y = -height * (config.duration_till_stable_view - new_parameter);
            transform.translation.y += config.timer_duration_in_seconds * height;
        }

        // Handle rotation
        let position = vision_line.position;
        let old_angle = vision_line.angle;
        let rotation_angle = if position > 0 {
            // This angle calculation ensures that the vision line is exactly a projection
            // Position is never 0 here as we skip i = 0 in setup
            vision_line.angle = -f32::atan(new_parameter / position as f32);
            vision_line.angle - old_angle
        } else {
            vision_line.angle = std::f32::consts::PI + f32::atan(new_parameter / position as f32);
            old_angle - vision_line.angle
        };
        transform.rotate_z(rotation_angle);

        // Increment iteration count
        vision_line.iteration += 1;
    }
}
