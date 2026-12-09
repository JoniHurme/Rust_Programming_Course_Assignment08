use crate::input::{choose_action, Action};
use crate::state::GameState;

pub fn gaming(mut state: &mut GameState) {



    loop {


        println!("Your next move:\n\
        1. Attack\n\
        2. Move \n\
        3. Change sector\n\
        4. Save game\n\
        5. Exit");

        let action = choose_action();

        match action {
            Action::Attack => println!("attaack!"),
            Action::Move => { println!("ToDo"); todo!()}
            Action::MoveToSec => {println!("ToDo"); todo!()}
            Action::Save => {println!("ToDo"); todo!()}
            Action::Exit => {
                println!("Exiting..");
                break
            }
            Action::Invalid => println!("Invalid input. Try again.")
        }
    }


}
