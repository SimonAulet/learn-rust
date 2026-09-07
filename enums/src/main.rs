enum ipAddr{
  V4(u8, u8, u8, u8),
  V6(String),
}
enum Coins{
  Penny,
  Nickel,
  Dime,
  Quarter,
}

fn value_in_cents(coin: Coins) -> u8{
  match(coin){
    Coins::Penny   => 1,
    Coins::Nickel  => 5,
    Coins::Dime    => 10,
    Coins::Quarter => 25,
  }
}
fn plus_one(x: Option<i32>) -> Option<i32>{
  match x{
    None    => None,
    Some(i) => Some(i+1),
  }
}

fn main() {
  //let home = ipAddr::v4(127, 0, 0, 1);
  let five: Option<i32> = Some(5);
  let six:  Option<i32> = plus_one(five);

  println!("Hello, world! five = {:?}, six = {:?}", five, six);
}
