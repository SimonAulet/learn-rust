// use std::thread::sleep;
// use std::time::Duration;
// use rand::RngExt;

// fn main() {
//     loop{
//       sleep(Duration::from_millis(400));
//       println!("Hello, world!");
//     }
// }
// fn main(){

//   let mut i = 0;

//   let result = loop{

//     i = i+1;
//     if i==10{
//       break i;
//     }
//   };
//   println!("El resultado es = {result}")
// }

/* fn main() {
  let mut number = 0;
  while number != 3 {
    println!("number = {number}");
    number = rand::rng().random_range(0..=4);
  }
  println!("number = {number}!!");
}
 */

 fn main() {
   let a = [10, 20, 30, 40, 50];
   for element in a {
     println!("{element}");
   }
   println!("Saliendooo")
 }
