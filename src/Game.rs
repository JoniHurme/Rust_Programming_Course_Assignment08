use crate::combat::{attack, enemy_attack, handle_attack, select_weapon, targeting};
use crate::input::{choose_action, Action, choose_index};
use crate::sector::change_sector;
use crate::ship::{create_enemy_ship, EnemyKind, Ship};
use crate::state::GameState;

pub fn gaming(state: &mut GameState) {

    // Spawns 2 enemies before the game loop starts. Later the enemy spawns are tied to sectors.
    if state.enemies.is_empty() {
        state.enemies.push(create_enemy_ship(EnemyKind::Patrol));
        state.enemies.push(create_enemy_ship(EnemyKind::Patrol));
    }

    // Start the game loop.
    loop {

        if state.enemies.is_empty() {
            println!("No enemies.")
        } else {
            println!("Enemies: ");
            for enemy in &state.enemies {
                println!("{} Hull: {} Shields: {}", enemy.name, enemy.hull_health, enemy.shields)
            }
        }

        let current_location = &state.map.sectors[state.current_sector];

        println!("Your status - Hull: {}, Shields: {} \n\
        Current sector: {} \n\
        Round: {} \n\
        Your next move:\n\
        1. Attack\n\
        2. Move \n\
        3. Change sector\n\
        4. Save game\n\
        5. Exit\n\
        ====================", state.player.hull_health, state.player.shields, current_location.name, state.round);

        let action = choose_action();
        match action {
            Action::Attack => { handle_attack(state)},
            Action::Move => { println!("ToDo") }
            Action::MoveToSec => { change_sector(state)}
            Action::Save => {println!("ToDo"); }
            Action::Exit => {
                println!("Exiting..");
                break
            }
            Action::Invalid => println!("Invalid input. Try again.")
        }

    }


}
