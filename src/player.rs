use crate::input::name_ship;
use crate::ship::Ship;
use crate::weapons::MachineGun::MachineGun;

pub fn create_player() -> Ship {

    Ship::new(
        &*name_ship(),
        250,
        50,
        vec![
            Box::new(
                MachineGun{
                    reserves: 1000,
                    ammo: 200,
                    hull_damage: 50,
                    shield_damage: 25
                }
            )
        ]
    )
}