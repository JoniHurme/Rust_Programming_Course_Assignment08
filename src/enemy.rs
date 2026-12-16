use crate::ship::Ship;
use crate::weapons::machine_gun::MachineGun;
use crate::weapons::plasma_cannon::PlasmaCannon;
use crate::weapons::missiles::Missiles;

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
                    hull_damage: 30,
                    shield_damage: 15,
                }),
            ],
            0,
            1,
            false,
        )
    }

    // Function to create an enemy of the type Heavy Patrol
    pub fn enemy_heavy_patrol() -> Self {
        Self::new(
            "Enemy Heavy Patrol",
            150,
            100,
            vec![
                Box::new(
                    MachineGun{
                        reserves: 1000,
                        ammo: 200,
                        hull_damage: 30,
                        shield_damage: 15,
                    }
                ),
                Box::new(
                    PlasmaCannon{
                        ammo: 50,
                        hull_damage: 15,
                        shield_damage: 50
                    })
            ],
            0,
            2,
            false,
        )
    }

    pub fn final_boss() -> Self {
        Self::new(
            "Final Boss",
           200,
            150,
            vec![
                Box::new(
                    PlasmaCannon{
                        ammo: 50,
                        hull_damage: 25,
                        shield_damage: 75,
                    }
                ),
                Box::new(
                    Missiles{
                        ammo: 20,
                        hull_damage: 75,
                        shield_damage: 50,
                    }
                )
            ],
            0,
            3,
            true,
        )
    }

}