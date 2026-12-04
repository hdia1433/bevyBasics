use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, window::PrimaryWindow};
use crate::components::Player;

pub fn playerLook
(
    mut player: Single<&mut Transform, With<Player>>, 
    mouseMotion: Res<AccumulatedMouseMotion>, 
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>
)
{
    if !window.focused
    {
        return;
    }

    let dt: f32 = time.delta_secs();
    let sensitivity: f32 = 100. / window.width().min(window.height());

    let (mut yaw, mut pitch, _) = player.rotation.to_euler(EulerRot::YXZ);
    pitch -= mouseMotion.delta.y * dt * sensitivity;
    yaw -= mouseMotion.delta.x * dt * sensitivity;
    pitch = pitch.clamp(-1.57, 1.57);
    player.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.);
}