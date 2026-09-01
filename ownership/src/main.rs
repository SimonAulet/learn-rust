/* fn main() {
  let m1 = String::from("Alohaaa");
  let m2 = String::from("o mondo");

  greet(&m1, &m2);
  println!("Y ahora veamos que pasa al volver a usar las variables: {m1} {m2}");
}
fn greet(g1: &String, g2: &String){
  println!("A continuacion, su saludo en Hawaienes!!: {g1} {g2}");
}
 */

/* fn return_a_string() -> &'static str{
    let s = String::from("Hello world");
    *s
}
fn main(){
  let mut s = string::new();
  s = return_a_string();
} */

fn first_word(s: &str) -> usize{
  let bytes = s.as_bytes();

  for(i, &item) in bytes.iter().enumerate(){
    if item == b' ' {
      return i;
    }
  }
  s.len()
}
fn main(){

}
