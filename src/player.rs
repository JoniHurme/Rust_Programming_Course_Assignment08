use crate::input::name_ship;
use crate::ship::Ship;
use crate::weapons::MachineGun::MachineGun;
use crate::weapons::Missiles::Missiles;
use crate::weapons::PlasmaCannon::PlasmaCannon;

pub fn create_player() -> Ship {

    Ship::new(
        &*name_ship(),
        250,
        250,
        vec![
            Box::new(
                MachineGun{
                    reserves: 1000,
                    ammo: 500,
                    hull_damage: 50,
                    shield_damage: 10
                }),
            Box::new(
                PlasmaCannon {
                    ammo: 20,
                    hull_damage: 10,
                    shield_damage: 50,
                }),
            Box::new(
                Missiles {
                    ammo: 10,
                    hull_damage: 75,
                    shield_damage: 75,
                }
            )
        ],
        0,
        2,
        false,
    )
}