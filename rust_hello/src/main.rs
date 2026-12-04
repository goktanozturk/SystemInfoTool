fn main() {
    println!("===== SISTEM BILGILERI =====");

    show_computer_name("goktan");
    show_processor("Intel Core i5-14500HX");
    show_ram(16);
    show_storage(475);

    let total = calculate_sum(16, 475);

    println!("RAM + Depolama: {}", total);
}

fn show_computer_name(name: &str) {
    println!("Bilgisayar Adi: {}", name);
}

fn show_processor(processor: &str) {
    println!("Islemci: {}", processor);
}

fn show_ram(ram: u32) {
    println!("RAM: {} GB", ram);
}

fn show_storage(storage: u32) {
    println!("Depolama: {} GB", storage);
}

fn calculate_sum(number1: u32, number2: u32) -> u32 {
    number1 + number2
}