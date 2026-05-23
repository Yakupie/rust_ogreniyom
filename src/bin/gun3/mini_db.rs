use std::{collections::HashMap, io};

struct User {
    id : u32,
    kullanici_adi : String,
    password : String,
}

fn main(){
    let mut databases : HashMap<String , Vec<User>> = HashMap::new();
    loop{
    println!("------- Veri Tabanına Hoş Geldiniz -------");
    println!(" Komutlar : CREATE NEW database_ismi , LIST , EXIT , SELECT");
    println!(" Komutunuzu Girin :");

    let mut input_data = String::new();

    io::stdin()
        .read_line(&mut input_data)
        .expect("Okuma Hatası");
    let mut input = input_data.trim();

    let values : Vec<&str> = input.split(" ").collect();


    if values[0] == "CREATE" && values[1] == "NEW" {
        let db_name : &str = values[2];

        databases.insert(db_name.to_string(), Vec::new());
        println!("{} Oluşturuldu!", db_name);
    }else if values[0] == "LIST" {
        for key in databases.keys() {
            println!("{}",key)
        }
    }else if values[0] == "EXIT" {
        break;
    }else if values[0] == "SELECT" {
        let db_name = values[1];

        if let Some(table) = databases.get(db_name) {
            for user in table{
                println!("{} {} {} ", user.id , user.kullanici_adi , user.password);
            }
        }else {
            println!("Database Bulunamadı");
        }
    }else if values[0] == "INSERT" {
        let db_name : &str = values[1];

        let user = User {
            id: values[2].parse().unwrap(),
            kullanici_adi : values[3].to_string(),
            password : values[4].to_string(),
        };    
        if let Some(table) = databases.get_mut(db_name) {
            table.push(user);
            println!("Kullanıcı eklendi!");
        }else {
        println!("Database Bulunamadı");
        }
    }
    else {
        println!("Geçersiz Komut");
    }
    }
}