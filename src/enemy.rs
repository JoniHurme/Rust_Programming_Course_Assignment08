use crate::ship::Ship;
use crate::weapons::MachineGun::MachineGun;
use crate::weapons::PlasmaCannon::PlasmaCannon;

impl Ship {


    // Function to create an enemy of the type Patrol
    pub fn enemy_patrol() -> Self {
        Self::new(
            "Enemy Patrol",
            50,
            50,
            vec![
                Box::new(MachineGun{
                    reserves: 5000,
                    ammo: 100,
                    hull_damage: 50,
                    shield_damage: 25,
                }),
                Box::new(
                    PlasmaCannon{
                        ammo: 50,
                        hull_damage: 25,
                        shield_damage: 50,
                    })
            ],
            0,
            1,
        )
    }

    // Function to create an enemy of the type Heavy Patrol
    pub fn enemy_heavy_patrol() -> Self {
        Self::new(
            "Enemy Heavy Patrol",
            200,
            100,
            vec![
                Box::new(
                    PlasmaCannon{
                        ammo: 50,
                        hull_damage: 25,
                        shield_damage: 50
                    })
            ],
            0,
            2,
        )
    }

    pub fn final_boss() -> Self {
        Self::new(
            "Final Boss",
            500,
            250,
            vec![

            ],
            0,
            4
        )
    }

}