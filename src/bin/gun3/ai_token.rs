use std::io;

fn main(){
    println!(" 1. Cümleyi Girin :");

    let mut first_input_data: String  = String::new();
    io::stdin()
        .read_line(&mut first_input_data)
        .expect("Okuma Hatası");

    
    let first_input_data = first_input_data.to_lowercase();
    let first_input : Vec<&str> = first_input_data.split_whitespace().collect();

    
    println!(" 2. Cümleyi Girin : ");

    let mut second_input_data : String = String::new();
    io::stdin()
        .read_line(&mut second_input_data)
        .expect("Okuma Hatası");
    let second_input_data : String = second_input_data.to_lowercase();
    let second_input : Vec<&str> = second_input_data.split_whitespace().collect();

    let mut combined : Vec<&str> = first_input.clone();
    combined.extend(second_input);

    println!("{:?}", combined);
}