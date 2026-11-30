mod difficulty;
pub mod game;
pub mod player;
pub mod service;

use crate::difficulty::{DifficultyLevel, difficulty_level_selection};
use crate::player::Player;
use crate::service::{possibility_writing_amount, read_number};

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
                match game::coin(&mut player,&difficulty) {
                    None=>{},
                    Some(_)=>break
                }
            },
            2=>{
                match game::roulette(&mut player,&difficulty){
                    None=>{},
                    Some(_)=>break
                }
            },
            3=>{
                match game::slots(&mut player,&difficulty){
                    None=>{},
                    Some(_)=>break
                }
            },
            4=>{
                println!("Баланс: {}",player.balance)
            },
            5=>{
                if player.last_chance==true{
                    println!("Нельзя иметь больше одного второго шанса")
                }else { buy_second_chance(&mut player) }
            },
            _=>{
                println!("Такого варианта нет");
                continue
            }
        };
    }
    println!("Игра оконченна! Спасибо за то что поиграли в неё.")
}


fn buy_second_chance(p:&mut Player){
    let price=10000+p.balance/3;
    println!("Второй шанс будет стоить {}", price);
    loop{
        println!("Подтверждаете покупку?\n1)Да\n2)Нет");
        let choice = read_number();
        match choice {
            1 => {
                match possibility_writing_amount(p, price) {
                    true => {
                        p.balance -= price;
                        p.last_chance=true;
                        println!("Второй шанс успешно куплен");
                        break
                    }
                    false => {
                        print!("Купить не получилось");
                        break;
                    }
                }
            }
            2 => {break}
            _ => {
                println!("Нет такого выбора");
            }
        }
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


