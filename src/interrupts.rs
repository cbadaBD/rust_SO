use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame}; // Importar estructuras IDT e InterruptStackFrame
use crate::println;                                     // Importar macro println
use crate::gdt;                                         // Importar modulo GDT
use lazy_static::lazy_static;                           // Importar macro lazy_static
use pic8259::ChainedPics;                               // Importar controlador PIC 8259 encadenado
use spin;                                               // Importar locks (mutex) de spin

pub const PIC_1_OFFSET: u8 = 32;                        // Offset de interrupciones para el primer PIC
pub const PIC_2_OFFSET: u8 = PIC_1_OFFSET + 8;          // Offset de interrupciones para el segundo PIC

pub static PICS: spin::Mutex<ChainedPics> =             // Mutex global para los PICs
    spin::Mutex::new(unsafe { ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET) }); // Inicializar los PICs con los offsets

lazy_static! {                                          // Inicializacion perezosa de la IDT
    static ref IDT: InterruptDescriptorTable = {        // Estructura de la tabla de descriptores de interrupcion
        let mut idt = InterruptDescriptorTable::new();  // Crear una nueva IDT
        idt.breakpoint.set_handler_fn(breakpoint_handler); // Configurar manejador para breakpoint
        unsafe {                                        // Bloque inseguro
            idt.double_fault.set_handler_fn(double_fault_handler) // Configurar manejador para double fault
                .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX); // Asignar pila dedicada del IST
        }                                               // Fin bloque inseguro
        idt[InterruptIndex::Timer.as_usize()].set_handler_fn(timer_interrupt_handler); // Manejador del timer
        idt[InterruptIndex::Keyboard.as_usize()].set_handler_fn(keyboard_interrupt_handler); // Manejador de teclado
        idt                                             // Retornar IDT
    };                                                  // Fin definicion IDT
}                                                       // Fin lazy_static

pub fn init_idt() {                                     // Funcion para inicializar la IDT
    IDT.load();                                         // Cargar la IDT global en la CPU
}                                                       // Fin funcion

extern "x86-interrupt" fn breakpoint_handler(           // Manejador de la excepcion de breakpoint
    stack_frame: InterruptStackFrame)                   // Parametro: frame de pila de la interrupcion
{                                                       // Inicio funcion
    println!("EXCEPCION: BREAKPOINT\n{:#?}", stack_frame); // Imprimir mensaje indicando el breakpoint y el frame
}                                                       // Fin funcion

extern "x86-interrupt" fn double_fault_handler(         // Manejador de la excepcion de double fault
    stack_frame: InterruptStackFrame, _error_code: u64) -> ! // Recibe el frame y codigo de error, no retorna
{                                                       // Inicio funcion
    panic!("EXCEPCION: DOUBLE FAULT\n{:#?}", stack_frame); // Generar panico indicando double fault
}                                                       // Fin funcion

extern "x86-interrupt" fn timer_interrupt_handler(      // Manejador de interrupcion del temporizador (timer)
    _stack_frame: InterruptStackFrame)                  // Parametro: frame de pila
{                                                       // Inicio funcion
    // println!("."); // Oculto para que no llene la pantalla // Comentario original
    unsafe {                                            // Bloque inseguro
        PICS.lock().notify_end_of_interrupt(InterruptIndex::Timer.as_u8()); // Notificar a los PICs el fin de la interrupcion
    }                                                   // Fin bloque inseguro
}                                                       // Fin funcion

extern "x86-interrupt" fn keyboard_interrupt_handler(   // Manejador de interrupcion del teclado
    _stack_frame: InterruptStackFrame)                  // Parametro: frame de pila
{                                                       // Inicio funcion
    use pc_keyboard::{layouts, DecodedKey, HandleControl, Keyboard, ScancodeSet1}; // Importaciones para manejo de teclado
    use spin::Mutex;                                    // Importar Mutex
    use x86_64::instructions::port::Port;               // Importar acceso a puertos de E/S

    lazy_static! {                                      // Inicializacion perezosa del teclado
        static ref KEYBOARD: Mutex<Keyboard<layouts::Us104Key, ScancodeSet1>> = // Mutex para el teclado
            Mutex::new(Keyboard::new(layouts::Us104Key, ScancodeSet1, // Crear manejador de teclado (US 104 keys, set 1)
                HandleControl::Ignore)                  // Ignorar secuencias de control
            );                                          // Fin creacion
    }                                                   // Fin lazy_static

    let mut keyboard = KEYBOARD.lock();                 // Bloquear teclado para acceso
    let mut port = Port::new(0x60);                     // Crear acceso al puerto del teclado (0x60)
    let scancode: u8 = unsafe { port.read() };          // Leer codigo de escaneo (scancode) del puerto

    if let Ok(Some(key_event)) = keyboard.add_byte(scancode) { // Agregar byte leido y procesar evento
        if let Some(key) = keyboard.process_keyevent(key_event) { // Traducir evento a tecla
            match key {                                 // Evaluar tecla presionada
                DecodedKey::Unicode(character) => crate::print!("{}", character), // Si es Unicode, imprimir caracter
                DecodedKey::RawKey(key) => crate::print!("{:?}", key), // Si es especial (raw), imprimir su nombre
            }                                           // Fin match
        }                                               // Fin traduccion tecla
    }                                                   // Fin procesamiento scancode

    unsafe {                                            // Bloque inseguro
        PICS.lock().notify_end_of_interrupt(InterruptIndex::Keyboard.as_u8()); // Notificar a PICs fin de interrupcion de teclado
    }                                                   // Fin bloque inseguro
}                                                       // Fin funcion

#[derive(Debug, Clone, Copy)]                           // Derivar implementaciones para Debug, Clone y Copy
#[repr(u8)]                                             // Representar el enum como un entero sin signo de 8 bits
pub enum InterruptIndex {                               // Enum para definir indices de interrupcion
    Timer = PIC_1_OFFSET,                               // Indice del temporizador
    Keyboard,                                           // Indice del teclado
}                                                       // Fin enum

impl InterruptIndex {                                   // Implementaciones para InterruptIndex
    fn as_u8(self) -> u8 {                              // Convertir a u8
        self as u8                                      // Retornar valor como u8
    }                                                   // Fin funcion

    fn as_usize(self) -> usize {                        // Convertir a usize
        usize::from(self.as_u8())                       // Retornar valor como usize
    }                                                   // Fin funcion
}                                                       // Fin implementacion
