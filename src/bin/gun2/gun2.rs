
/*
fn main(){
    let _x : i32  = {
        let ücret : i32 = 5;
        let adet : i32 = 10;
        ücret * adet
    };
    println!("Toplam : {_x}");
}
*/

// FONKSIYONLARDA DEĞER DÖNDERME

/*
fn main(){
    let y : i32 = add(4,6);
    println!("Y : {}",y);
}
fn add(a : i32 , b : i32) -> i32 {
    a + b
}
*/

// OWNERSHIP

/*
fn main(){
    let s1 = String::from("RUST");
    let len = calculate_len(&s1);
    println!("Length of {} is {}.",s1 ,len);
}
fn calculate_len(s : &String) -> usize{
    s.len()
}
*/

/*
fn main(){
    let s1 = String::from("RUST");
    let s2 = s1;

    println!("{}",s2);
}
*/


// BORROWING AND REFERENCES

/*
fn main(){
    let _x : i32 = 5;
    let _r : &i32 = &_x;
    println!("Value Of _x : {}", _x);
}
*/