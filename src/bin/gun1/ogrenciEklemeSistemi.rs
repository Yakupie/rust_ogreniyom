use std::io;

fn main() {
    let mut ogrenciler: Vec<(String, u32)> = Vec::new();

    loop {
        let mut input = String::new();
        println!("\n--------- Öğrenci Sistemi ---------");
        println!("1 - Öğrenci Ekle");
        println!("2 - Öğrencileri Listele");
        println!("3 - Öğrenci Ara");
        println!("4 - İstatistik Hesapla");
        println!("5 - Çıkış");
        println!("Seçiminizi Yapın : ");

        io::stdin()
            .read_line(&mut input)
            .expect("Okuma Hatası");

        let secim: u32 = input.trim().parse().unwrap();
        if secim == 1 {
            ogrenciEkle(&mut ogrenciler);
        } else if secim == 2 {
            ogrenciListele(&ogrenciler);
        } else if secim == 3 {
            ogrenciAra(&ogrenciler);
        } else if secim == 4 {
            istatistikHesapla(&mut ogrenciler);
        } else if secim == 5 {
            println!("Program Kapatılıyor...");
            break;
        } else {
            println!("Hatalı Seçim Yaptınız!");
        }
    }
}

fn ogrenciEkle(ogrenciler: &mut Vec<(String, u32)>) {

    println!("\n--------- Öğrenci Ekleme ---------");

    let mut input_ogrenci = String::new();
    let mut input_not = String::new();

    println!("Öğrenci İsmi : ");

    io::stdin()
        .read_line(&mut input_ogrenci)
        .expect("Okuma Hatası");

    println!("Notu Girin : ");

    io::stdin()
        .read_line(&mut input_not)
        .expect("Okuma Hatası");

    let ogrenci_not: u32 = input_not.trim().parse().unwrap();

    let ogrenci = (
        input_ogrenci.trim().to_string(),
        ogrenci_not
    );

    ogrenciler.push(ogrenci);

    println!("Öğrenci Kaydedildi!");
}

fn ogrenciListele(ogrenciler: &Vec<(String, u32)>) {

    println!("\n--------- Öğrenci Listesi ---------");

    if ogrenciler.len() == 0 {
        println!("Kayıtlı öğrenci yok!");
        return;
    }

    for (isim, not) in ogrenciler {
        println!("İsim: {} | Not: {}", isim, not);
    }
}

fn ogrenciAra(ogrenciler: &Vec<(String, u32)>) {

    println!("\n--------- Öğrenci Arama ---------");
    let mut input = String::new();

    println!("Öğrenci İsmi : ");
    io::stdin()
        .read_line(&mut input)
        .expect("Okuma Hatası");

    let aranan = input.trim();

    let mut bulundu = false;

    for (isim, not) in ogrenciler {
        if isim == aranan {
            println!("Öğrenci: {} | Not: {}", isim, not);
            bulundu = true;
        }
    }

    if !bulundu {
        println!("Öğrenci Bulunamadı!");
    }
}

fn istatistikHesapla(ogrenciler: &mut Vec<(String, u32)>) {

    let mut input = String::new();

    println!("\n--------- İstatistik ---------");
    println!("1 - Ortalama Hesapla");
    println!("2 - En Yüksekten En Düşüğe Sırala");
    println!("3 - En Düşükten En Yükseğe Sırala");
    println!("4 - En Yüksek ve En Düşük Not");
    println!("Seçim : ");

    io::stdin()
        .read_line(&mut input)
        .expect("Okuma Hatası");

    let secim: u32 = input.trim().parse().unwrap();

    if secim == 1 {

        ortalamaHesapla(ogrenciler);

    } else if secim == 2 {

        yuksektenDusugeSirala(ogrenciler);

    } else if secim == 3 {

        dusuktenYuksegeSirala(ogrenciler);

    } else if secim == 4 {

        enYuksekVeEnDusuk(ogrenciler);

    } else {

        println!("Hatalı Seçim!");
    }
}

fn ortalamaHesapla(ogrenciler: &Vec<(String, u32)>) {

    if ogrenciler.len() == 0 {
        println!("Hiç öğrenci yok!");
        return;
    }

    let mut toplam_not: u32 = 0;

    for (_, not) in ogrenciler {
        toplam_not += not;
    }

    let ortalama = toplam_not as f32 / ogrenciler.len() as f32;

    println!("Ortalama: {:.2}", ortalama);
}

fn yuksektenDusugeSirala(ogrenciler: &mut Vec<(String, u32)>) {

    ogrenciler.sort_by(|a, b| b.1.cmp(&a.1));

    println!("\n--- Yüksekten Düşüğe ---");

    for (isim, not) in ogrenciler {
        println!("{} : {}", isim, not);
    }
}

fn dusuktenYuksegeSirala(ogrenciler: &mut Vec<(String, u32)>) {

    ogrenciler.sort_by(|a, b| a.1.cmp(&b.1));

    println!("\n--- Düşükten Yükseğe ---");

    for (isim, not) in ogrenciler {
        println!("{} : {}", isim, not);
    }
}

fn enYuksekVeEnDusuk(ogrenciler: &Vec<(String, u32)>) {

    if ogrenciler.len() == 0 {
        println!("Hiç öğrenci yok!");
        return;
    }

    let mut en_yuksek = &ogrenciler[0];
    let mut en_dusuk = &ogrenciler[0];

    for ogrenci in ogrenciler {

        if ogrenci.1 > en_yuksek.1 {
            en_yuksek = ogrenci;
        }

        if ogrenci.1 < en_dusuk.1 {
            en_dusuk = ogrenci;
        }
    }

    println!(
        "\nEn Yüksek Not: {} -> {}",
        en_yuksek.0,
        en_yuksek.1
    );

    println!(
        "En Düşük Not: {} -> {}",
        en_dusuk.0,
        en_dusuk.1
    );
}