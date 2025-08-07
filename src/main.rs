use std::fmt::Display;

use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

fn main() -> AppExit {
    App::new()
        .add_plugins((DefaultPlugins, EnhancedInputPlugin))
        .add_systems(Startup, setup)
        .add_observer(update::<Zoom>)
        .add_observer(update::<Move>)
        .add_input_context::<MyCamera>()
        .run()
}

#[derive(Component)]
pub struct MyCamera;

#[derive(InputAction)]
#[action_output(Vec2)]
pub struct Move;

#[derive(InputAction)]
#[action_output(f32)]
pub struct Zoom;

pub fn setup(mut commands: Commands) {
    commands.spawn((
        MyCamera,
        actions![MyCamera[
            (
                Action::<Move>::new(),
                DeadZone::default(),
                SmoothNudge::default(),
                Bindings::spawn(Cardinal::wasd_keys())
            ),
            (
                Action::<Zoom>::new(),
                SwizzleAxis::YXZ,
                Binding::mouse_wheel()
            )
        ]],
    ));
}

pub fn update<K: InputAction>(trigger: Trigger<Fired<K>>)
where
    <K as InputAction>::Output: Display,
{
    info!("{}", trigger.value);
}
