use std::io;
struct Kutuphane {
    kitap_adi : String,
    kitap_sayfasi : u32,
    okundu_mu : bool,
}

fn main(){
    let mut kutuphane: Vec<Kutuphane> = Vec::new();
    loop{
        println!(" -------- Kütüphane Sistemi --------");
        println!(" 1 - Kitap Ekle");
        println!(" 2 - Kitap Sil");
        println!(" 3 - Kitapları Listele");
        println!(" 4 - Kitap Ara");
        println!(" 5 - Okundu İşaretle");
        println!(" 6 - Çıkış");
        println!(" Seçim : ");
         
        let mut input : String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Okuma Hatası");

        let secim : u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Lütfen Geçerli Sayı Girin!");
                continue;
            }
        };

        match secim {
            1 => {
                kitap_ekle(&mut kutuphane);
            }
            2 => {
                kitap_sil(&mut kutuphane);
            }
            3 => {
                kitap_listele(&kutuphane);
            }
            4 => {
                kitap_ara(&kutuphane);
            }
            5 => {
                kitap_okundu_isaretle(&mut kutuphane);
            }
            6 => {
                println!("Çıkış Yapılıyor");
                break;
            }
            _ => {println!("Geçersiz Seçim");}
        }

    }
}

fn kitap_ekle(kutuphane : &mut Vec<Kutuphane>){
    let mut kitap_adi : String = String::new();
    let mut sayfa_input : String = String::new();
    let mut okundu_input : String = String::new();

    println!("-------- Kitap Ekle --------");
    println!(" Kitap Adı : ");

    io::stdin()
        .read_line(&mut kitap_adi)
        .expect("Okuma Hatası");

    println!(" Kitap Sayfası : ");

    io::stdin()
        .read_line(&mut sayfa_input)
        .expect("Okuma Hatası");

    let kitap_sayfasi : u32 = match sayfa_input.trim().parse(){
        Ok(num ) => num,
        Err(_) => {
            println!("Lütfen Geçerli Sayı Girin!");
            return;
        }
    };

    println!("Okundu Mu? (E/H) : ");

    io::stdin()
        .read_line(&mut okundu_input)
        .expect("Okuma Hatası");

    let okundu_mu : bool = match okundu_input.trim(){
        "E" | "e" => true,
        "H" | "h" => false,
        _ => {
            println!("Lütfen E Veya H Girin!");
            return;
        }
    };

    let kitap = Kutuphane { 
        kitap_adi : kitap_adi.trim().to_string(),
        kitap_sayfasi: kitap_sayfasi,
        okundu_mu: okundu_mu,
    };

    let okundu_yazısı = if okundu_mu{
        "Okundu"
    }else {
        "Okunmadı"
    };

    kutuphane.push(kitap);
    println!("{} {} Sayfası Ve {} Durumu İle Eklendi", kitap_adi , kitap_sayfasi , okundu_yazısı);
}

fn kitap_sil(kutuphane : &mut Vec<Kutuphane>){
    let mut silinecek_input : String = String::new();

    println!("-------- Kitap Silme --------");
    println!("Silinecek Kitabın İsmini Girin :");

    io::stdin()
        .read_line(&mut silinecek_input)
        .expect("Okuma Hatası!");

    let silinecek_ad = silinecek_input.trim();
    let eski_uzunluk = kutuphane.len();

    kutuphane.retain(|kitap| kitap.kitap_adi != silinecek_ad);

    if kutuphane.len() < eski_uzunluk {
        println!("{} Adlı Kitap Başarıyla Silindi", silinecek_ad);
    }else {
        println!("Aranan Kitap Bulunamadı");
    };
}

fn kitap_listele(kutuphane : &Vec<Kutuphane>){
    println!("-------- Kitap Listele --------");

    if kutuphane.len() == 0 {
        println!("Listelenecek Kitap Yok");
        return;
    };

    for kitap in kutuphane{
        let durum = {
            if kitap.okundu_mu {
                "Okundu"
            } else {
                "Okunmadı"
            }
        };
        println!("Kitap Adı : {} , Kitap Sayfası : {} , Okundu Mu : {}",kitap.kitap_adi , kitap.kitap_sayfasi , durum);
    };
}

fn kitap_ara(kutuphane : &Vec<Kutuphane>){
    let mut kitap_adi_input : String = String::new();

    println!("-------- Kitap Ara --------");
    println!(" Kitap Adı Girin :");
    
    io::stdin()
        .read_line(&mut kitap_adi_input)
        .expect("Okuma Hatası");
        
    let kitap_arama : String = kitap_adi_input.trim().to_lowercase();
    
    let bulunan_kitap = kutuphane
        .iter()
        .find(|kitap| kitap.kitap_adi.to_lowercase() == kitap_arama);

    match bulunan_kitap {
        Some(kitap) => {
            let durum = if kitap.okundu_mu { "Okundu" } else { "Okunmadı" };
            println!(
                "Kitap Adı : {} , Sayfa Sayısı {} , Okundu Mu : {}", 
                kitap.kitap_adi, kitap.kitap_sayfasi, durum
            );
        }
        None => {
            // Kullanıcıya arama kelimesini göstermek için orijinal girdiyi (veya lowercase halini) basabilirsin
            println!("'{}' adlı kitap kütüphanede bulunamadı.", kitap_arama);
        }
    }
}

fn kitap_okundu_isaretle(kutuphane : &mut Vec<Kutuphane>){
    println!("-------- Kitap Okundu İşaretle --------");

    let mut okundu_kitap_input : String = String::new();

    println!("Kitap Adı Girin : ");
    io::stdin()
        .read_line(&mut okundu_kitap_input)
        .expect("Okuma Hatası");

    let okundu_kitap = okundu_kitap_input.trim();
    let mut kitap_bulundu = false;

    for kitap in kutuphane {
        if kitap.kitap_adi.to_lowercase() == okundu_kitap.to_lowercase() {
            kitap_bulundu = true;

            if kitap.okundu_mu == false {
                kitap.okundu_mu = true;
                println!("'{}' Adlı Kitap Başarıyla 'Okundu' Olarak İşaretlendi", kitap.kitap_adi);
            } else {
                println!("'{}' Adlı Kitap Zaten 'Okundu' Olarak İşaretlenmiş!", kitap.kitap_adi);
            }
            break; 
        }
    } 

    if !kitap_bulundu {
        println!("'{}' Adlı Kitap Kütüphanede Bulunamadı!", okundu_kitap);
    }
}