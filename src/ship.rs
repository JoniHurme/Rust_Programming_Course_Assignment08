use crate::weapons::PlasmaCannon::PlasmaCannon;
use crate::weapons::MachineGun::MachineGun;
use crate::weapons::{Damage, Weapon};

pub struct Ship {
    // Will add a level or a type of the ship as well,
    // which will determinate some of the characteristics of the enemy ship.
    // Such as shield and hull_health values.

    pub name: String,
    pub hull_health: u32,
    pub shields: u32,
    pub alive: bool,
    
    // They are in their own file and have their own stats and behavior.
    // We need the Box and dyn keywords because the compiler does not know the size of these things at compile time, nor does it know what type the vec will ultimately have.
    pub weapons: Vec<Box<dyn Weapon>>,

    // Action points. Similar to something like Xenonauts where your unit has a certain amount of points that they can use.
    // For example shooting a pistol could cost 1 point and the units has 5. It can shoot the pistol 5 times in one round.
    pub action_points: u32,
    pub action_points_max: u32,

}

impl Ship {

    pub fn take_damage(&mut self, damage: &Damage) {

        if self.shields > 0 {
            self.shields = self.shields.saturating_sub(damage.shield_damage);
            println!("{} takes {} shield damage.", self.name, damage.shield_damage);
        } else {
            self.hull_health = self.hull_health.saturating_sub(damage.hull_damage);
            println!("{} takes {} hull damage.", self.name, damage.hull_damage)
        }

    }

    pub fn new(name: &str, hull_health: u32, shields: u32 , weapons: Vec<Box<dyn Weapon>>, action_points: u32, action_points_max: u32) -> Ship {
        Self {
            name: name.to_string(),
            hull_health,
            shields,
            alive: true,
            weapons,
            action_points,
            action_points_max
        }
    }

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
// Enum to hold the possible enemy variants. The enum is also used for the create_enemy_ship "factory"
pub enum EnemyKind {
    Patrol,
    HeavyPatrol,
    Boss,
}

// function to spawn enemy ships.
pub fn create_enemy_ship(kind: EnemyKind) -> Ship {
    match kind {
        EnemyKind::Patrol => Ship::enemy_patrol(),
        EnemyKind::HeavyPatrol => Ship::enemy_heavy_patrol(),
        EnemyKind::Boss => Ship::final_boss(),
    }
}
