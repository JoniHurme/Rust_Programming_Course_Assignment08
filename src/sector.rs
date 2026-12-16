use std::fmt::{Display, Formatter};
use crate::input::choose_index;
use crate::ship::{create_enemy_ship, Ship, EnemyKind};
use crate::state::GameState;

pub struct Sector {
    // Name of the sector
    pub name: String,
    // Connections this sector has.
    pub connections: Vec<usize>
}

// to display the name of the current sector
impl Display for Sector {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

// To hold in all the sectors
pub struct Map {
    pub sectors: Vec<Sector>
}


impl Map {

    // Starter map
    pub fn starter() -> Map {
        Map {
            sectors: vec![
                Sector::sector1(),
                Sector::sector2(),
                Sector::sector3(),
                Sector::sector4()
            ]
        }

    }
}

impl Sector {

    pub fn new(name: &str, con: Vec<usize>) -> Sector {
        Self {
            name: name.to_string(),
            connections: con
        }
    }

    // Distinct sectors. They are ina vec that is 0 indexed. The vec that shows the connections is therefore annyoing to read.
    // Sector 1 has access to sector 1 because sector 1 is actually sector 2.
    // ToDo Maybe rename the sectors so that it is less annoying to set the connections.
    pub fn sector1() -> Self {
        Self::new(
            "Sector 1",
            vec![1]

        )
    }

    pub fn sector2() -> Self {
        Self::new(
            "Sector 2",
            vec![0,2]
        )
    }
    pub fn sector3() -> Self {
        Self::new(
            "Sector 3",
            vec![0, 1, 3]
        )
    }

    pub fn sector4() -> Self {
        Self::new(
            "Sector 4",
            vec![0,2]
        )
    }


}


pub fn hostile_forces(sector: usize) -> Vec<Ship> {
    match sector {
        // 0 => vec![create_enemy_ship(EnemyKind::Patrol)],
        1 => vec![create_enemy_ship(EnemyKind::Patrol), create_enemy_ship(EnemyKind::Patrol)],
        2 => vec![create_enemy_ship(EnemyKind::HeavyPatrol), create_enemy_ship(EnemyKind::Patrol)],
        3 => vec![create_enemy_ship(EnemyKind::Boss)],
        _ => vec![]
    }
}


pub fn change_sector(state: &mut GameState) {

    /*
    If enemy is still alive fleeing from combat takes a few turns to do.
    If enemies have been destroyed then jump is immediate.
    */

    // If no enemies are alive, the player can just jump to another sector.
    if state.enemy_exists() {
        destination_dialog(state);
        return;
    }

    /*
    When the function is called the state is checked from GameState.rs.
    Match the state.escape_deadline. If it is Some escape has been initiated.
    If it is None escape has not been initiated, and it will be changed to Some.
    */
    match state.escape_deadline {
        Some(escape_possible) => {
            if state.round >= escape_possible {
                println!("Escape!");
                destination_dialog(state);
                state.escape_deadline = None;
            } else {
                println!("Escape being prepared. Survive for {} rounds.", escape_possible - state.round)
            }
        }
        // None when escape is not in progress so it is to be initiated.
        None => {

            let escape_possible = state.round + 4;
            state.player.action_points += 1;
            state.escape_deadline = Some(escape_possible);
            println!("Escape initiated. Survive for {} rounds.", escape_possible - state.round);
            state.round_inc();
        }
    }
}


pub fn destination_dialog(state: &mut GameState) {

    let current_location = &state.map.sectors[state.current_sector];
    println!("Your current location: {}", current_location.name);

    println!("Available destinations:");
    for &destination in &current_location.connections {
        // Get the state, find the map, find its sectors and finally search the index of destination value.
        let go_to = &state.map.sectors[destination];
        println!("[{destination}] {}", go_to.name );
    }
    sector_selection(state)
}

pub fn sector_selection(state: &mut GameState) {

    // Move to selected index, remove the enemy if it was left behind, and finally reset the round timer.
    println!("Select destination by index:");

    loop {

        let dest_index = choose_index();
        let current_location = &state.map.sectors[state.current_sector];

        if current_location.connections.contains(&dest_index) {

            state.move_to_sec(dest_index);
            state.enemies = hostile_forces(dest_index);
            state.reset_round_count();
            return;

        } else {
            println!("Invalid value.")
        }
    }
}
