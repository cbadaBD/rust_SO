#![no_std]
#![no_main]

use core::panic::PanicInfo;
use rust_so::println;

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("Hola Mundo desde mi propio Sistema Operativo en Rust!");

    rust_so::init();

    println!("Kernel inicializado exitosamente. Hardware interrupts activos!");

    rust_so::hlt_loop();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    rust_so::hlt_loop();
}
