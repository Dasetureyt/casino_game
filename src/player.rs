pub struct Player {
    pub balance: isize,
    pub last_chance: bool,
}

impl Player {
    pub fn new(balance: isize, last_chance: bool) -> Player {
        Player {
            balance,
            last_chance,
        }
    }
}
