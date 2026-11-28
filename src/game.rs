use rand;
use crate::player::Player;
use crate::service::read_number;

pub fn coin (p:& mut Player){
    println!("Правила: вы выбираете орел или решка. Если угадываете, то забираете в 2 раза больше, если нет то теряете.");
    let amount=enter_amount(p);
    println!("Выберите сторону:\n1)Орел\n2)Решка");
    let choice = read_number();
    match  rand::random_range(1..=2){
        1=>{
            if choice==1{ result(p, amount, true) }else { result(p,amount,false) }
        },
        2=>{
            if choice==2{ result(p, amount, true) }else { result(p,amount,false) }
        },
        _=>{
            println!("Что-то пошло не так!")
        }
    }

}

fn enter_amount(p:& mut Player)->isize{
    loop {
        println!("Ваша ставка: ");
        let amount = read_number();
        if amount==0{
            println!("Ставка не может быть равна 0");
            continue
        } else if amount<0 {
            println!("Ставка не может быть меньше 0");
            continue
        } else if amount>p.balance {
            println!("Не хватает средств");
            continue
        }
        p.balance-=amount;
        println!("Ставка сделана. Оставшийся баланс {}",p.balance);
        break amount
    }


}

fn result(p:&mut Player, amount:isize, r:bool){
    if r{
        p.balance+=amount*2;
        println!("Вам повезло, ваш баланс {}",p.balance)
    } else {
        println!("Неповезло, ваш баланс {}",p.balance)
    }
}