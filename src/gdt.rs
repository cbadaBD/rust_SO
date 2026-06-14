use core::ptr::addr_of;                                 // Importar addr_of de core::ptr
use x86_64::VirtAddr;                                   // Importar direccion virtual
use x86_64::structures::tss::TaskStateSegment;          // Importar estructura del TSS
use x86_64::structures::gdt::{GlobalDescriptorTable, Descriptor, SegmentSelector}; // Importar tipos GDT
use lazy_static::lazy_static;                           // Importar macro lazy_static

pub const DOUBLE_FAULT_IST_INDEX: u16 = 0;              // Indice IST para double fault

lazy_static! {                                          // Inicializacion perezosa
    static ref TSS: TaskStateSegment = {                // Instancia global estatica del TSS
        let mut tss = TaskStateSegment::new();          // Crear nuevo TSS
        tss.interrupt_stack_table[DOUBLE_FAULT_IST_INDEX as usize] = { // Configurar pila IST para double fault
            const STACK_SIZE: usize = 4096 * 5;         // Definir tamano de pila (5 paginas de 4KiB)
            static mut STACK: [u8; STACK_SIZE] = [0; STACK_SIZE]; // Arreglo estatico mutable para la pila

            let stack_start = VirtAddr::from_ptr(unsafe { addr_of!(STACK) }); // Obtener inicio de pila virtual
            let stack_end = stack_start + STACK_SIZE;   // Calcular fin de la pila
            stack_end                                   // Retornar direccion de fin (las pilas crecen hacia abajo)
        };                                              // Fin configuracion IST
        tss                                             // Retornar el TSS configurado
    };                                                  // Fin definicion TSS
}                                                       // Fin lazy_static para TSS

lazy_static! {                                          // Inicializacion perezosa
    static ref GDT: (GlobalDescriptorTable, Selectors) = { // Tupla global GDT y sus selectores
        let mut gdt = GlobalDescriptorTable::new();     // Crear nueva GDT
        let code_selector = gdt.add_entry(Descriptor::kernel_code_segment()); // Anadir segmento de codigo
        let tss_selector = gdt.add_entry(Descriptor::tss_segment(&TSS));      // Anadir segmento TSS
        (gdt, Selectors { code_selector, tss_selector })// Retornar GDT y selectores
    };                                                  // Fin definicion GDT
}                                                       // Fin lazy_static para GDT

struct Selectors {                                      // Estructura para guardar selectores
    code_selector: SegmentSelector,                     // Selector de segmento de codigo
    tss_selector: SegmentSelector,                      // Selector de segmento TSS
}                                                       // Fin struct Selectors

pub fn init() {                                         // Funcion para inicializar la GDT
    use x86_64::instructions::tables::load_tss;         // Importar funcion para cargar TSS
    use x86_64::instructions::segmentation::{CS, Segment}; // Importar instrucciones de segmentacion

    GDT.0.load();                                       // Cargar la GDT
    unsafe {                                            // Bloque inseguro
        CS::set_reg(GDT.1.code_selector);               // Recargar registro de segmento de codigo
        load_tss(GDT.1.tss_selector);                   // Cargar registro de tareas TSS
    }                                                   // Fin bloque inseguro
}                                                       // Fin funcion init
