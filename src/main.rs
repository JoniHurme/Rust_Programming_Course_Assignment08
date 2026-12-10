use ship::{EnemyKind};
use crate::combat::{attack, };
use crate::Game::gaming;
use crate::input::name_ship;
use crate::player::create_player;
use crate::ship::{create_enemy_ship};
use crate::state::GameState;
use crate::weapons::{Weapon};

mod ship;
mod enemy;
mod weapons;
mod player;
mod sectors;
mod combat;
mod input;
mod Game;
mod state;

fn main() {


    println!("WELCOME TO SOLAR COMMANDER");


    
    let player_ship = create_player();
    
    
    println!("Welcome: {}\n------------------------------------", player_ship.name);

    // Initialize the game state with the player ship. Then give the state to the gaming loop.
    let mut state = GameState::new(player_ship);

    gaming(&mut state);


}
