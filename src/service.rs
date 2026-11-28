use std::io;
use crate::player::Player;

pub fn read_number() -> isize {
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

pub fn possibility_writing_amount(p:&Player,a:isize)->bool{
    if a>p.balance || a<=0{
        false
    } else {
        true
    }
}