mod difficulty;
pub mod game;
pub mod player;

use crate::difficulty::{DifficultyLevel, difficulty_level_selection};
use std::io;

fn main() {
    let difficulty = start();
    let mut player = player::Player::new(difficulty.opening_balance(),difficulty.last_chance());
    loop{
        println!("Главное меню
1) Играть в монетку
2) Играть в рулетку
3) Играть в слоты
4) Баланс
5) Купить второй шанс");
        match read_number() {
            1=>{
                game::coin(&mut player)
            },
            2=>{},
            3=>{},
            4=>{
                println!("Баланс: {}",player.balance)
            },
            5=>{},
            _=>{
                println!("Такого варианта нет");
                continue
            }
        };
    }
}
fn read_number() -> isize {
    loop {
        let mut res = String::new();
        let e = io::stdin().read_line(&mut res);
        match e {
            Ok(_) => {}
            Err(_) => {
                println!("Ошибка чтения строки");
                continue;
            }
        }
        let num = match res.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Это не число");
                continue;
            }
        };
        break num;
    }
}

fn start() -> DifficultyLevel {
    println!("Добро пожаловать в казино!");
    'boss: loop {
        println!(
            "Выберите уровень сложности:
    1)Легкий
    2)Средний
    3)Сложный"
        );
        let choice = read_number();
        let choice = match difficulty_level_selection(choice) {
            Err(e) => {
                println!("Ошибка: {}", e);
                continue;
            }
            Ok(d) => d,
        };

        choice.display();
        loop {
            println!(
                "1)Продолжить\n\
        2)Выбрать другую сложность"
            );
            match read_number() {
                1 => return choice,
                2 => continue 'boss,
                _ => {
                    println!("Такого варианта нет");
                    continue;
                }
            };
        }
    }
}


