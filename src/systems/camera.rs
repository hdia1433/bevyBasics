use bevy::{prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowFocused}};
use crate::{components::Player, events::GrabEvent};

pub fn spawnCamera(mut commands: Commands)
{
    commands.spawn((Camera3d::default(), Player));
}

pub fn applyGrab(grab: On<GrabEvent>, mut cursorOptions: Single<&mut CursorOptions, With<PrimaryWindow>>)
{
    if **grab
    {
        cursorOptions.visible = false;
        cursorOptions.grab_mode = CursorGrabMode::Locked;
    }
    else 
    {
        cursorOptions.visible = true;
        cursorOptions.grab_mode = CursorGrabMode::None;    
    }
}

pub fn focusEvents(mut messages: MessageReader<WindowFocused>, mut commands: Commands)
{
    if let Some(message) = messages.read().last()
    {
        commands.trigger(GrabEvent::new(message.focused));
    }
}

pub fn toggleGrab(mut window: Single<&mut Window, With<PrimaryWindow>>, mut commands: Commands)
{
    window.focused = !window.focused;
    commands.trigger(GrabEvent::new(window.focused));
}