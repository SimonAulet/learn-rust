use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main(){
  println!("Guess the number babyyy!! I love em blonde\n");
  println!("Please input your guess. Gingers are awesome too\n");

  let secret_number = rand::thread_rng().gen_range(18..=100);
  //println!("El secret number isssss: {secret_number}!!");

  loop{
    let mut guess = String::new();
    io::stdin()
      .read_line(&mut guess)
      .expect("Falla atchung!!");

    let guess: u32 = match guess.trim().parse(){
      Ok(num) => num,
      Err(_) => continue,
    };

    println!("Adivinastesss: {guess}");

    match guess.cmp(&secret_number){
      Ordering::Less=>println!("Muy peque"),
      Ordering::Greater=>println!("Muy grande"),
      Ordering::Equal=>{
        println!("Usted a adivinado!");
        break;
      }
    }
  }
}
