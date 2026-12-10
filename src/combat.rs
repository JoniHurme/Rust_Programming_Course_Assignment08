use crate::input::choose_index;
use crate::ship::Ship;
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

pub fn enemy_attack(attacker: &mut Ship, player: &mut Ship) {
    let weapon = attacker.weapons.get_mut(0).unwrap();
    match weapon.fire() {
        Some(damage) => {
            player.take_damage(&damage);
        }
        None => {
            return;
        }
    }
}

pub fn select_weapon(shooter: &Ship) -> usize {

    // ToDo add a check to see if user input is within range. Same for targeting once that is done.

    let mut index = 0;
    println!("Available weapons: ");
    (&shooter.weapons).iter().for_each(|weapon| {
        println!("{} {} | {} ammo left.", index, weapon.name(), weapon.ammo_count());
        index += 1
    });
    println!("Select your weapon.");
    choose_index()

}

pub fn targeting(target: &Ship) {

    println!("Select target: {}", target.name);


}