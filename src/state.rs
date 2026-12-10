use crate::sector::{Map, Sector};
use crate::ship::{EnemyKind, Ship};

pub struct GameState{
    pub player: Ship,
    pub enemy: Option<Ship>,
    pub round: u32,
    pub map: Map,
    pub current_sector: usize,

}


impl GameState {

    pub fn new(player: Ship, map: Map) -> Self {
        Self{
            player,
            enemy: None,
            round: 1,
            map,
            current_sector: 0
    }}

    pub fn enemy_destruction(&self) -> bool {
        self.enemy.as_ref().unwrap().hull_health > 0
    }

    pub fn enemy_exists(&self) -> bool {
        self.enemy.is_some()
    }

    pub fn round_inc(&mut self) {
        self.round += 1;

    }

    pub fn move_to_sec(&mut self, sector: usize) {
        self.current_sector = sector
    }
}