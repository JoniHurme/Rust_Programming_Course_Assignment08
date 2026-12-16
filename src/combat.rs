use crate::input::choose_index;
use crate::ship::Ship;
use crate::state::GameState;
use crate::weapons::{Damage, Weapon};


pub fn attack(attacker: &mut Ship, defender: &mut Ship) {
    let chosen_one = select_weapon(attacker);
    let weapon = attacker.weapons.get_mut(chosen_one).unwrap();

    match weapon.fire() {
        Some(damage) => {

            defender.take_damage(&damage);

            let ammo = weapon.ammo_count();
            // println!("{} has {} hull and {} shields left", defender.name, defender.hull_health, defender.shields);
            // println!("Attacking party ({}) has {} ammo left.",attacker.name, ammo );
            println!("-----------------------------------------");
        }
        None => {
            println!("Can not fire. Out of ammo.");
            return;
        }
    }
}

pub fn enemy_weapon_select(attacker: &Ship, player: &Ship) -> usize {

    // If player has shields else they don't
    if player.shields > 0 {

        /*
        iterate over the attacker.weapons vector.
        Enumerate it and find the max shield damage. Grab the weapon and the index.
        Only keep the index.

        Match the weapon option to return the index in Some and default to index 0 if None
        */
        let shield_buster = attacker.weapons.iter().enumerate().max_by_key(|(_,weapon)| weapon.shield_damage()).map(|(index,_) | index);

        match shield_buster {
            Some(weapon_index) => {
                weapon_index
            }
            None => {
                0
            }
        }

    } else {

        let hull_buster = attacker.weapons.iter().enumerate().max_by_key(|(_,weapon)| weapon.hull_damage()).map(|(index,_) | index);

        match hull_buster {
            Some(weapon_index) => {
                weapon_index
            }
            None => {
                0
            }
        }
    }
}

pub fn enemy_attack(attacker: &mut Ship, player: &mut Ship) {


    let weapon_index = enemy_weapon_select(attacker, player);

    let weapon = &mut attacker.weapons.get_mut(weapon_index).unwrap();

    match weapon.fire() {
        Some(damage) => {
            player.take_damage(&damage);
            attacker.action_points += 1;
        }
        None => {
            weapon.reload();
            attacker.action_points += 1;
            println!("{} reloaded.", attacker.name)
        }
    }
}

pub fn select_weapon(shooter: &Ship) -> usize {


    let mut index = 0;
    println!("Available weapons: ");
    (&shooter.weapons).iter().for_each(|weapon| {
        println!("{} {} | {} ammo left.", index, weapon.name(), weapon.ammo_count());
        index += 1
    });

    loop {

        println!("Select your weapon.");
        let &input_range = &shooter.weapons.len();
        let chosen_one = choose_index();

        if chosen_one < input_range {
            return chosen_one
        } else {
            println!("Invalid value.");
        }
    }
}

pub fn targeting(state: &mut GameState) -> usize {

    println!("Select target: ", );
    let mut index = 0;
    for enemy in &state.enemies {
        println!("{} {} Hull: {} Shields: {}",index, enemy.name, enemy.hull_health, enemy.shields);
        index += 1;
    }

    loop {

        let input_range = state.enemies.len();
        let chosen_one = choose_index();

        if chosen_one < input_range {
            return chosen_one
        } else {
            println!("Invalid value.")
        }
    }
}

pub fn handle_attack(state: &mut GameState) {
    // Check if enemy exists
    if !state.enemies.is_empty()
    {
        // If enemy exists then attack.
        let target_index = targeting(state);
        let mut target_ship = &mut state.enemies[target_index];
        attack(&mut state.player, &mut target_ship
        );
        // Check if enemy has 0 hull health and destroy if it so.
        if !state.enemy_destruction(target_index) {
            state.enemies.remove(target_index);
            println!("Ship destroyed.")
        }
        state.player.action_points += 1;
    }
    else {
        println!("No enemies remain.") }
}
