// fn main() {
//   let x = 5;
//   let x = x+1;
//   {
//     let x = x*2;
//     println!("The value of x in the inner scope is: {x}");
//   }
//   println!("The value of x is: {x}");
// }
fn main(){
  let tup = (20, 40, 4);
  let (b, h, prof) = tup;

  println!("La altura es {h}, la base {b} y la profundidad {prof} ");
}
