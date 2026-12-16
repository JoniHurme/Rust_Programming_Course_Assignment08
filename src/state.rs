use crate::sector::{Map};
use crate::ship::{Ship};

pub struct GameState{
    pub player: Ship,
    pub enemies: Vec<Ship>,
    pub round: u32,
    pub map: Map,
    pub current_sector: usize,
    pub escape_deadline: Option<u32>,
    pub boss_destroyed: bool,

}


impl GameState {

    pub fn new(player: Ship, map: Map) -> Self {
        Self{
            player,
            enemies: vec![],
            round: 1,
            map,
            current_sector: 0,
            escape_deadline: None,
            boss_destroyed: false,
        }}

    pub fn boss_destroyed(&mut self) {
        self.boss_destroyed = true;
    }

    pub fn enemy_destruction(&self, enemy_index: usize) -> bool {

        self.enemies[enemy_index].hull_health >0
    }

    pub fn enemy_exists(&self) -> bool {
        self.enemies.is_empty()
    }

    pub fn round_inc(&mut self) {
        self.round += 1;

    }

    pub fn reset_round_count(&mut self) {
        self.round = 1;
    }

    pub fn move_to_sec(&mut self, sector: usize) {
        self.current_sector = sector
    }
}