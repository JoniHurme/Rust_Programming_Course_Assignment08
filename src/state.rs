use crate::ship::{EnemyKind, Ship};

pub struct GameState{
    pub player: Ship,
    pub enemy: Option<Ship>

}


impl GameState {

    pub fn new(player: Ship) -> Self {

        Self{player, enemy: None}

    }
}