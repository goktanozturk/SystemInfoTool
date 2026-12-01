fn main() {
    let computer_name :&str ="goktan";
    let processor: &str ="Intel(R) Core(TM) i5-14500HX (2.60 GHz)";
    let storage :u32 = 475;
    let temperature :f64 = 50.34;
    let ram :u32 =16;
    let mut is_running :bool = true;

    println!("Program çalışıyor {}", is_running);
    println!("Sistem Bilgileri");
    println!("Bilgisayar Adı: {}", computer_name );
    println!("İşlemci: {}", processor);
    println!("Depolama: {}", storage);
    println!("Sıcaklık: {}", temperature);
    println!("Ram: {}", ram);

    is_running = false;

    println!("Program kapatıldı {}", is_running);
}