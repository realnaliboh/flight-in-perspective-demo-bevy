use bevy::prelude::*;

pub mod setup_system;
pub mod update_system;

#[derive(Resource)]
pub struct MovementTimer(pub Timer);

#[derive(Resource)]
pub struct Config {
    pub line_density: i32,
    pub color_hue_step: f32,
    pub color_saturation: f32,
    pub color_lightness: f32,
    pub duration_till_stable_view: f32,
    pub timer_duration_in_seconds: f32,
}

#[derive(Component)]
pub struct VisionLine {
    pub position: i32, // Positive for right lines, negative for left lines, determines the distance from the line x = 0
    pub angle: f32, // Current angle in radians under which the line is visible on the projection plane
    pub iteration: i32, // Counts how many updates have been applied to this vision line, i.e. holds its movement state
    pub translation_y: f32, // Current y-translation of the vision line
}

impl VisionLine {
    pub fn new(position: i32, translation_y: f32) -> Self {
        VisionLine {
            // Initial angle set based on position sign
            // Positive positions face right (0 radians), negative face left (PI radians)
            angle: if position > 0 {
                0.0
            } else {
                std::f32::consts::PI
            },
            translation_y,
            iteration: 1,
            position,
        }
    }
}

pub struct HandlerPlugin;

impl Plugin for HandlerPlugin {
    fn build(&self, app: &mut App) {
        let config = Config {
            line_density: 800,
            color_hue_step: 30.0,
            color_saturation: 0.95,
            color_lightness: 0.7,
            duration_till_stable_view: 5.0,
            timer_duration_in_seconds: 0.1,
        };
        app.insert_resource(MovementTimer(Timer::from_seconds(
            config.timer_duration_in_seconds,
            TimerMode::Repeating,
        )))
        .insert_resource(config)
        .add_systems(Startup, setup_system::setup)
        .add_systems(Update, update_system::update);
    }
}
