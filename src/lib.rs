#![no_std]                                              // No usar la biblioteca estandar
#![feature(abi_x86_interrupt)]                          // Habilitar la ABI de interrupciones x86

extern crate alloc;                                     // Declarar el crate alloc para memoria dinamica

pub mod vga_buffer;                                     // Modulo para el buffer VGA
pub mod interrupts;                                     // Modulo para manejo de interrupciones
pub mod gdt;                                            // Modulo para la Global Descriptor Table (GDT)
pub mod memory;                                         // Modulo para gestion de memoria
pub mod allocator;                                      // Modulo para el asignador de heap

pub fn init() {                                         // Funcion de inicializacion global
    gdt::init();                                        // Inicializa la GDT
    interrupts::init_idt();                             // Inicializa la IDT de interrupciones
    unsafe { interrupts::PICS.lock().initialize() };    // Inicializa el controlador de interrupciones PIC
    x86_64::instructions::interrupts::enable();         // Habilita las interrupciones en la CPU
}                                                       // Fin de la funcion init

pub fn hlt_loop() -> ! {                                // Bucle infinito de reposo
    loop {                                              // Inicia el bucle infinito
        x86_64::instructions::hlt();                    // Pone a la CPU en estado halt (ahorra energia)
    }                                                   // Fin del bucle
}                                                       // Fin de la funcion hlt_loop
