#![no_std]                                              // desenlazar con las bibliotecas estandar de rust, asi
                                                        // logramos interactuar directamente con el hardware

#![no_main]                                             // le dice al compilador que no use la funcion main de la std library,
                                                        // si no que use la funcion _start, la cual sera llamada por el bootloader

extern crate alloc;                                     // Declarar el uso del crate alloc para memoria dinamica

use alloc::{boxed::Box, vec, vec::Vec, rc::Rc};         // Importar tipos para asignar en heap (Box, Vec, Rc)
use bootloader::{BootInfo, entry_point};                // Importar informacion de arranque y punto de entrada
use core::panic::PanicInfo;                             // Importar estructura de informacion de panico
use rust_so::println;                                   // Importar macro println de la libreria base
use x86_64::VirtAddr;                                   // Importar tipo de direccion virtual

entry_point!(kernel_main);                              // Definir el punto de entrada del kernel

fn kernel_main(boot_info: &'static BootInfo) -> ! {     // Funcion principal del kernel, nunca retorna (!)
    println!("Hola Mundo desde mi propio Sistema Operativo en Rust!"); // Imprime mensaje de inicio

    rust_so::init();                                    // Inicializa GDT, IDT e interrupciones

    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset); // Obtener offset de memoria fisica
    let mut mapper = unsafe { rust_so::memory::init(phys_mem_offset) };    // Inicializar el mapeador de paginas
    let mut frame_allocator = unsafe {                  // Inicializar el asignador de marcos
        rust_so::memory::BootInfoFrameAllocator::init(&boot_info.memory_map) // Usando el mapa de memoria del bootinfo
    };                                                  // Fin bloque unsafe para frame_allocator

    rust_so::allocator::init_heap(&mut mapper, &mut frame_allocator) // Inicializar el heap del sistema
        .expect("heap initialization failed");          // Mostrar mensaje de error si falla

    // allocate a number on the heap
    let heap_value = Box::new(41);                      // Asignar un valor (41) en el heap
    println!("heap_value at {:p}", heap_value);         // Mostrar direccion de memoria del valor

    // create a dynamically sized vector
    let mut vec = Vec::new();                           // Crear un vector vacio
    for i in 0..500 {                                   // Bucle de 0 a 499
        vec.push(i);                                    // Agregar elementos al vector
    }                                                   // Fin bucle
    println!("vec at {:p}", vec.as_slice());            // Mostrar direccion del vector en el heap

    // create a reference counted vector -> will be freed when count reaches 0
    let reference_counted = Rc::new(vec![1, 2, 3]);     // Crear un vector con contador de referencias (Rc)
    let cloned_reference = reference_counted.clone();   // Clonar la referencia incrementando el contador
    println!("current reference count is {}", Rc::strong_count(&cloned_reference)); // Imprimir contador (2)
    core::mem::drop(reference_counted);                 // Liberar la primera referencia
    println!("reference count is {} now", Rc::strong_count(&cloned_reference));     // Imprimir contador restante (1)

    println!("Kernel inicializado exitosamente. Hardware interrupts activos y Heap Manager corriendo!"); // Mensaje de exito

    rust_so::hlt_loop();                                // Entrar en bucle de reposo
}                                                       // Fin de la funcion kernel_main

#[panic_handler]                                        // Manejador de panicos
// al estar desenlazado de la std library y no tener un programa principal, le indicamos a
// rust que funcion manejar el error en caso de panico
// en caso de panico, nos quedamos en un bucle infinito con la cpu en reposo
fn panic(info: &PanicInfo) -> ! {                       // Funcion llamada al ocurrir un panico
    println!("{}", info);                               // Imprime la informacion del panico en pantalla
    rust_so::hlt_loop();                                // Detiene la CPU en bucle infinito
}                                                       // Fin de funcion panic
