
// main fonksiyonu yazma

/* 
fn main(){
    println!("Hello World")
}
*/

// VERI TURLERI 

// i8 , i16 , i32 , i64 , i128 : Bunlar hem - hem + sayıları tutan veri yapıları rem bellekte yer ayarlıyoruz
// u8 , u16 , u32 , u64 , u128 : Bunlar sadece sayı tutan veri yapıları rem bellekte yer ayarlıyoruz


// f32 , f64 bunlar da floatın şeyleri

// true,false bunlar da boolean

// char var bi de tek harflik şey yapıyo

// ARRAY 


/*
fn main(){
    let numbers = [1,2,3,4,5];
    println!("{:?}",numbers);
}
*/

/*
fn main(){
    let numbers: [i32; 5] = [1,2,3,4,5];
    println!("Number Array : {:?}", numbers);
}
*/

/*
fn main(){
    let fruits: [&str; 3] = ["Apple", "Banana", "Orange"];
    println!("Fruits Array : {:?}", fruits);
}
*/


// TUPLES


/*
fn main(){
    let human : (String, i32 , bool , [i32; 4]) = ("Alice".to_string(),30,false, [1,2,3,4]);
    println!("Human : {:?}", human);
}
*/

// SLICES 


/*
fn main(){
    let animal_slices: &[&str] = &["Lion","Elephant","Crocodile"];
    println!("Animal Slices : {:?}", animal_slices);
}
*/

// Strings vs Strings Slices


/*
fn main(){
    let mut stone_cold: String = String::from("Hello");
    stone_cold.push_str("Yeah!");
    println!("Stone Cold Says : {}", stone_cold);
}
*/


// FONKSIYONLAR

/*
fn main(){
    hello_world();
    human_id(String::from("Yakup"), 18, 168.0);
}
fn hello_world(){
    println!("Hello World")
}
fn tell_height(height : u32){
    println!("Boyum : {} cm", height)
}
fn human_id(name : String , age : u32 , height : f32){
    println!("Merhaba Ben {} , {} Yaşındayım Ve {} Boyundayım. ", name , age , height)
}
*/
