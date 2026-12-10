use std::fmt::{Display, Formatter};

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