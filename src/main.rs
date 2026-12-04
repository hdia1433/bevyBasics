#![allow(non_snake_case)]

use bevy::{input::common_conditions, prelude::*};

mod systems;
pub mod components;
pub mod events;

use systems::{player, map, camera};

fn main()
{
    let mut app:App = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, (camera::spawnCamera, map::spawnMap));
    app.add_systems(Update, 
        (
            player::playerLook,
            camera::focusEvents,
            camera::toggleGrab.run_if(common_conditions::input_just_released(KeyCode::Escape))
        ));
    app.add_observer(camera::applyGrab);
    app.run();
}
