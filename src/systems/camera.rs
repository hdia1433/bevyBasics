use bevy::{prelude::*, input::mouse::AccumulatedMouseMotion};
use crate::components::Player;

pub fn spawnCamera(mut commands: Commands)
{
    commands.spawn((Camera3d::default(), Player));
}

pub fn playerLook(mut player: Single<&mut Transform, With<Player>>, mouseMotion: Res<AccumulatedMouseMotion>, time: Res<Time>)
{
    let dt: f32 = time.delta_secs();
    let sensitivity: f32 = 0.1;

    let (mut yaw, mut pitch, _) = player.rotation.to_euler(EulerRot::YXZ);
    pitch -= mouseMotion.delta.y * dt * sensitivity;
    yaw -= mouseMotion.delta.x * dt * sensitivity;
    pitch = pitch.clamp(-1.57, 1.57);
    player.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.);
}