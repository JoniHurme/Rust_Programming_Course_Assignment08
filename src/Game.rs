use crate::combat::{attack, enemy_attack, select_weapon, targeting};
use crate::input::{choose_action, Action, choose_index};
use crate::ship::{create_enemy_ship, EnemyKind, Ship};
use crate::state::GameState;

pub fn gaming(state: &mut GameState) {


    // Spawns the enemy. Right now the game is just about shooting at 1 enemy ship so this will do.
    if state.enemy.is_none() {
        state.enemy = Some(create_enemy_ship(EnemyKind::Patrol));
        println!("Hostile ship spotted:\n\
        Type: {}! \n------------------", state.enemy.as_ref().unwrap().name);
    }

    // Start the game loop.
    loop {

        if state.enemy.is_none() {
            println!("No enemies.")
        } else {
            println!("Hostiles: \n\
            {} Hull {} Shield {}",
                     state.enemy.as_ref().unwrap().name, state.enemy.as_ref().unwrap().hull_health, state.enemy.as_ref().unwrap().shields)
        }

        println!("Your status - Hull: {}, Shields: {} \n\
        Your next move:\n\
        1. Attack\n\
        2. Move \n\
        3. Change sectorn\n\
        4. Save game\n\
        5. Exit\n\
        ====================", state.player.hull_health, state.player.shields);

        let action = choose_action();
        match action {
            Action::Attack => {
                // Check if enemy exists
                if state.enemy_exists() == true {
                    // If enemy exists then attack.
                    attack(&mut state.player, &mut state.enemy.as_mut().unwrap());
                    // Check if enemy has 0 hull health and destroy if it so.
                    if !state.enemy_destruction() {
                        state.enemy.take();
                        println!("Ship destroyed.")
                    }
                    state.round_inc();
                }
                else {
                    println!("No enemies remain.")
                }},
            Action::Move => {
                if state.enemy_exists() == true {
                    targeting(&state.enemy.as_ref().unwrap())
                }
            }
            Action::MoveToSec => {
                let current_location = &state.map.sectors[state.current_sector];
                println!("Your current location: {}", current_location.name);

                for &destination in &current_location.connections {
                    // Get the state, find the map, find its sectors and finally search the index of destination value.
                    let go_to = &state.map.sectors[destination];
                    println!("[{destination}] {}", go_to.name );
                }
                println!("Select destination by index:");
                let dest_index = choose_index();
                state.move_to_sec(dest_index);

            }
            Action::Save => {println!("ToDo"); todo!()}
            Action::Exit => {
                println!("Exiting..");
                break
            }
            Action::Invalid => println!("Invalid input. Try again.")
        }


        if state.round % 2 == 0 {
            if state.enemy_exists() == true {
                println!("Enemy turn");
                enemy_attack(state.enemy.as_mut().unwrap(), &mut state.player);
                state.round_inc();
            }
        }
    }


}
