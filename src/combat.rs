use crate::ship::Ship;
use crate::weapons::{Damage, Weapon};


pub fn attack(attacker: &mut Ship, defender: &mut Ship) {
    let weapon = attacker.weapons.get_mut(0).unwrap();

    match weapon.fire() {
        Some(damage) => {

            defender.take_damage(&damage);

            println!("{} has {} hull and {} shields left", defender.name, defender.hull_health, defender.shields)


        }
        None => {
            println!("Can not fire. Out of ammo.");
            return;
        }
    }

}

pub fn select_weapon() {


    todo!()
}

pub fn targeting(target: &mut Ship) {

    // println!("Select target:");
    todo!()


}