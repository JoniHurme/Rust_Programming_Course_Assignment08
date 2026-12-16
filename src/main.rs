use crate::game::gaming;
use crate::player::create_player;
use crate::sector::{Map};
use crate::state::GameState;

mod ship;
mod enemy;
mod weapons;
mod player;
mod sector;
mod combat;
mod input;
mod game;
mod state;

fn main() {


    println!("WELCOME TO SOLAR COMMANDER");


    
    let player_ship = create_player();
    
    
    println!("Welcome: {}\n------------------------------------", player_ship.name);

    let map = Map::starter();
    // Initialize the game state with the player ship. Then give the state to the gaming loop.
    let mut state = GameState::new(player_ship, map);

    gaming(&mut state);


}
