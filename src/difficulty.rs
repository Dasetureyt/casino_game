pub struct DifficultyLevel {
    name: &'static str,
    opening_balance: isize,
    last_chance: bool,
    // параметры режимов игры
}

impl DifficultyLevel {
    pub fn opening_balance(&self) -> isize{
        self.opening_balance
    }
    pub fn last_chance(&self) -> bool{
        self.last_chance
    }

    pub fn display(&self) {
        println!("Уровень сложности: {}", self.name);
        println!("Начальная сумма: {}", self.opening_balance);
        println!(
            "Есть ли \"последний шанс\": {}. Если он есть, то при наличии отрицательного баланса можно будет сыграть один раз.
Если выиграешь, то баланс станет начальным, если проиграешь - конец игры! Только 1 раз за игру.",
            match self.last_chance {
                true => "да",
                false => "нет",
            }
        )
    }
}

mod types_difficulty_levels {
    use crate::difficulty::DifficultyLevel;

    pub const EASY: DifficultyLevel = DifficultyLevel {
        name: "Легкий",
        opening_balance: 1_000_000,
        last_chance: true,
    };
    pub const MID: DifficultyLevel = DifficultyLevel {
        name: "Средний",
        opening_balance: 100_000,
        last_chance: true,
    };
    pub const HARD: DifficultyLevel = DifficultyLevel {
        name: "Сложный",
        opening_balance: 1_000,
        last_chance: false,
    };
}

pub fn difficulty_level_selection(num: u32) -> Result<DifficultyLevel, String> {
    match num {
        1 => Ok(types_difficulty_levels::EASY),
        2 => Ok(types_difficulty_levels::MID),
        3 => Ok(types_difficulty_levels::HARD),
        _ => Err(String::from("Такого варианта сложности нету")),
    }
}
