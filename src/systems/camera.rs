use bevy::prelude::*;

pub fn spawnCamera(mut commands: Commands)
{
    commands.spawn(Camera3d::default());
}