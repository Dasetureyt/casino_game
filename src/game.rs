use rand;
use crate::player::Player;
use crate::service::read_number;

pub fn coin (p:& mut Player){
    println!("Правила: вы выбираете орел или решка. Если угадываете, то забираете в 2 раза больше, если нет то теряете.");
    loop {
        println!("Выберите сторону:\n1) Орел\n2) Решка\n3) Выйти из игры");
        let choice = read_number();
        if choice==3{
            break
        }
        let amount = enter_amount(p);
        match rand::random_range(1..=2) {
            1 => {
                if choice == 1 { result(p, amount, 2, true) } else { result(p, amount, 2, false) }
            }
            2 => {
                if choice == 2 { result(p, amount, 2, true) } else { result(p, amount, 2, false) }
            }
            _ => {
            println ! ("Что-то пошло не так!")
            }
        }
    }

}

pub fn roulette(p:&mut Player){
    println!("Правила: вы выбираете опцию, после чего либо теряете ставку или забираете ее с увелечением в зависимости от выбранной опции.");
    loop{
        println!("Поставить на:\n1)Черное (x2)\n2)Красное (x2)\n3)Зеленое (x35)\n4)Определенную цифру (x35)\n5)Выйти из игры");
        let c=read_number();
        if c==5{
            break
        }
        let amount=enter_amount(p);
        match c {
            1 =>{
                if rand::random_range(1..=2) == 1{
                    result(p,amount,2,true)
                }else {
                    result(p,amount,2,false)
                }
            }
            2 =>{
                if rand::random_range(1..=2) == 1{
                    result(p,amount,2,true)
                }else {
                    result(p,amount,2,false)
                }
            }
            3=>{
                if rand::random_range(0..=36) == 36{
                    result(p,amount,35,true)
                }else {
                    result(p,amount,35,false)
                }
            }
            4=>{
                let mut  c :isize;
               loop {
                   println!("Введите цифру от 0 до 36 включительно: ");
                   c = read_number();
                    if c > 36 || c < 0 {
                        println!("Такой цифры нет");
                        continue
                    }
                   break
                }
                if rand::random_range(0..=36) as isize ==c {
                    result(p,amount,35,true)
                }else {
                    result(p,amount,35,false)
                }
            }

            _ => {
                println!("Такого выбора нет");
                continue;
            }
        }
    }
}

pub fn slots(p:&mut Player){
    println!("Правила: вы крутите слоты. Если выпало 3 одинаковые - x125, 2 одинаковые - x25");
    loop{
        println!("1) Играть\n2) Выйти из игры");
        let choice = read_number();
        if choice == 2 {break}
        let amount = enter_amount(p);
        if rand::random_range(1..=25)==1{
            result(p,amount,25,true)
        } else if rand::random_range(1..=125)==1 {
            result(p,amount,125,true)
        }else {
            result(p,amount,125,false)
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

/// К балансу игрока p в зависимости от значения r либо прибавляет amount с множителем multiplier либо не прибавляет ничего
fn result(p:&mut Player, amount:isize,multiplier:isize, r:bool){
    if r{
        p.balance+=amount*multiplier;
        println!("Вам повезло, ваш баланс {}",p.balance)
    } else {
        println!("Неповезло, ваш баланс {}",p.balance)
    }
}