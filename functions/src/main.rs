fn main() {

    print_labeled_measurement(5, 'h');
    println!("Espaciooo \n\n\nVa la block expression\n");
    block_expression();
    println!("va la función five\n");
    let x = five();
    println!("{x}");

}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The value of x is: {value}{unit_label}");
}
fn block_expression(){
  let x = {
    let y = 3;
    y+1
  };
  println!("Value of expression block: {x}\n");
}
fn five() -> i32{
  println!("Estoy dentro de la funcion five antes del expression");
  5
}
