use std::io;
use crate::input;

// Helper function for reading user input
pub fn input_reader() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input
}

pub fn name_ship() -> String {

    println!("Name your ship");

    let ship_name= input_reader();

    ship_name.trim().to_string()
}

pub enum Action {
    Attack,
    // Move is an action that moves the player closer to the enemy.
    // Move,
    // MoveToSec moves the player to another sector
    MoveToSec,
    // Save,
    Exit,
    Invalid,
}

pub fn choose_action() -> Action {
    let input = input_reader();

    let input_num = input.trim().parse::<u32>().unwrap_or(0);
        // .expect("TODO: panic message");

    match input_num {
        1 => Action::Attack,
        // 2 => Action::Move,
        2=> Action::MoveToSec,
        // 4 => Action::Save,
        3 => Action::Exit,
        _ => {
            Action::Invalid
        }
    }

}

pub fn choose_index() -> usize{

    // Loop until the input is valid
    loop {

        let input = input_reader();
        // Give option<usize> that gets matched. Some is valid and None is not.
        let input_num = input.trim().parse::<usize>().ok();

        match input_num {
            Some(valid) => {
                break valid
            }
            None => {
                println!("Invalid input.");
            }
        }
    }
}

