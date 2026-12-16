use crate::combat::{attack, enemy_attack, handle_attack, select_weapon, targeting};
use crate::input::{choose_action, Action, choose_index};
use crate::sector::change_sector;
use crate::ship::{create_enemy_ship, EnemyKind, Ship};
use crate::state::GameState;

pub fn gaming(state: &mut GameState) {

    // Spawns 1 enemy patrol. Later sectors have their own forces that spawn but the first one comes like this.
    if state.enemies.is_empty() {
        state.enemies.push(create_enemy_ship(EnemyKind::Patrol));
    }

    // Start the game loop.
    loop {

        if state.player.hull_health == 0 {
            println!("Your ship has been destroyed. Better luck next time.");
            return;
        }

        // player loop
        while state.player.action_points < state.player.action_points_max {
            let current_location = &state.map.sectors[state.current_sector];

            if state.enemies.is_empty() {
                println!("No enemies.")
            } else {
                println!("Enemies: ");
                for enemy in &state.enemies {
                    println!("{} Hull: {} Shields: {}", enemy.name, enemy.hull_health, enemy.shields)
                }
                println!("------------------------------------")
            }
            println!("Your next move:\n\
        1. Attack\n\
        2. Change sector\n\
        3. Exit\n\
        Your status - Hull: {} Shields: {} | Remaining AP: {} | Current sector: {} | Round: {} \n\
        ====================",
                     state.player.hull_health, state.player.shields,
                     state.player.action_points_max - state.player.action_points,
                     current_location.name, state.round);

            let action = choose_action();
            match action {
                Action::Attack => { 
                    handle_attack(state);
                    if state.boss_destroyed == true {
                        println!("You win!");
                        return;
                    }
                },
                // Action::Move => { println!("ToDo") }
                Action::MoveToSec => { change_sector(state)}
                // Action::Save => {println!("ToDo"); }
                Action::Exit => {
                    println!("Exiting..");
                    return;
                }
                Action::Invalid => println!("Invalid input. Try again.")
            }


        //     End of player loop
        }

        for enemy in (&mut state.enemies) {


            while enemy.action_points < enemy.action_points_max {
                enemy_attack(enemy, &mut state.player);
                enemy.action_points += 1;
            }
            enemy.action_points = 0;

        }

        state.round_inc();
        state.player.action_points = 0;


    //     End of game loop
    }


}
