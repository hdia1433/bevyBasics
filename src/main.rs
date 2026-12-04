#![allow(non_snake_case)]

use bevy::prelude::*;

mod systems;
pub mod components;

use systems::{camera, map};

fn main()
{
    let mut app:App = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, (camera::spawnCamera, map::spawnMap));
    app.add_systems(Update, camera::playerLook);
    app.run();
}
