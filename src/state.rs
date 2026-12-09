use crate::ship::{EnemyKind, Ship};

pub struct GameState{
    pub player: Ship,
    pub enemy: Option<Ship>

}


impl GameState {

    pub fn new(player: Ship) -> Self {
        Self{player, enemy: None}
    }

    pub fn enemy_destruction(&self) -> bool {
        self.enemy.as_ref().unwrap().hull_health > 0
    }

    pub fn enemy_exists(&self) -> bool {
        self.enemy.is_some()
    }

}