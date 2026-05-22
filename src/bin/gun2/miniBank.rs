use std::io;

struct Bank {
    kullanici_adi : String,
    kullanici_sifresi : String,
    hesap_bakiyesi : u32,
}

fn main(){
    let mut bank : Vec<Bank> = Vec::new();
    let mut giris_yapildi_mi : bool = false;
    let mut aktif_kullanici: String = String::new();

    loop{
        if giris_yapildi_mi {
            println!("-------  Hesap Menüsü ------- ");
            println!(" Giriş Yapılan Hesap : {}", aktif_kullanici);
            break;
        }
        println!("------- Banka Sistemi -------");
        println!("1 - Giriş Yap");
        println!("2 - Kayıt Ol");
        println!("3 - Çıkış");
        println!("Seçim : ");

        let mut input : String = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Okuma Hatası");

        let secim : u32 = match input.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Geçersiz Sayı");
                continue;
            }
        };

        match secim {
            1 => {
                if let Some(isim) = giris_yap(&bank) {
                    giris_yapildi_mi = true;
                    aktif_kullanici = isim;
                }
            }
            2 => {
                kayit_ol(&mut bank);
            }
            3 => {
                println!("Çıkış Yapılıyor");
                break;
            }
            _ =>{
                println!("Geçersiz Sayı Girdiniz");
                break;
            }
        }

    }
}

fn kayit_ol(bank : &mut Vec<Bank>){
    println!("------- Kayıt Ol -------");
    println!(" Kullanıcı Adınızı Girin : ");
    let mut kullanici_adi_input : String = String::new();

    io::stdin()
        .read_line(&mut kullanici_adi_input)
        .expect("Okuma Hataası");

    let kullanici_adi : String = kullanici_adi_input.trim().to_string();

    println!("Şifrenizi Girin : ");
    let mut kullanici_sifre_input : String = String::new();

    io::stdin()
        .read_line(&mut kullanici_sifre_input)
        .expect("Okuma Hatası");
    let kullanici_sifre : String = kullanici_sifre_input.trim().to_string();
    let hesap_bakiyesi : u32 = 100;

    let kullanici = Bank {
        kullanici_adi,
        kullanici_sifresi : kullanici_sifre,
        hesap_bakiyesi,
    };
    println!(
        "{} İsimli Kullanıcı {} Şifresi İle Başarıyla Kaydedildi! Hesap Bakiyesi: {}",
        kullanici.kullanici_adi, kullanici.kullanici_sifresi, kullanici.hesap_bakiyesi
    );
    bank.push(kullanici);
    
}

fn giris_yap(bank : &Vec<Bank>) -> Option<String>{
    println!("------- Giriş Yap -------");
    println!("Kullanıcı Adı : ");

    let mut kullanici_adi_input : String = String::new();
    io::stdin()
        .read_line(&mut kullanici_adi_input)
        .expect("Okuma Hatası");

    let kullanici_adi : &str = kullanici_adi_input.trim();

    println!("Şifrenizi Girin : ");

    let mut kullanici_sifre_input : String = String::new();
    io::stdin()
        .read_line(&mut kullanici_sifre_input)
        .expect("Okuma Hatası");

    let kullanici_sifre : &str = kullanici_sifre_input.trim();

    let sonuc = bank.iter().find(|hesap| hesap.kullanici_adi == kullanici_adi);

    match sonuc {
        Some(hesap) => {
            if hesap.kullanici_sifresi == kullanici_sifre{
                println!("Giriş Başarılı! Hoş Geldiniz {}", kullanici_adi);
                println!("Hesap Bakiyesi : {}", hesap.hesap_bakiyesi);
                Some(hesap.kullanici_adi.clone())
            }else {
                println!("Hata : Şifre Yanlış !!");
                None
            }
        } None => {
            println!("Hata : Kullanıcı Bulunamadı !!");
            None
        }
    }
}