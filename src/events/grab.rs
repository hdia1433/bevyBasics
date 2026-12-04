use bevy::prelude::*;

#[derive(Event, Deref)]
pub struct GrabEvent(bool);

impl GrabEvent
{
    pub fn new(focused: bool) -> Self
    {
        GrabEvent(focused)
    }
}