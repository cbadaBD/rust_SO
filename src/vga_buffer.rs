use volatile::Volatile;                                 // Importar Volatile para operaciones de memoria seguras con hardware
use core::fmt;                                          // Importar modulo de formateo
use lazy_static::lazy_static;                           // Importar macro lazy_static para variables globales estaticas
use spin::Mutex;                                        // Importar Mutex basado en spinlocks

lazy_static! {                                          // Inicializacion perezosa de la variable WRITER
    pub static ref WRITER: Mutex<Writer> = Mutex::new(Writer { // Instancia global estatica del Writer, protegida por Mutex
        column_position: 0,                             // Posicion inicial de la columna en 0
        color_code: ColorCode::new(Color::Yellow, Color::Black), // Color por defecto (Amarillo sobre Negro)
        buffer: unsafe { &mut *(0xb8000 as *mut Buffer) }, // Referencia mutable al buffer VGA de memoria fisica (unsafe)
    });                                                 // Fin inicializacion del WRITER
}                                                       // Fin lazy_static

#[allow(dead_code)]                                     // Ignorar advertencias de codigo no utilizado
#[derive(Debug, Clone, Copy, PartialEq, Eq)]            // Implementar traits estandar automaticamente
#[repr(u8)]                                             // Representar el enum con un entero sin signo de 8 bits
pub enum Color {                                        // Enumeracion de los 16 colores VGA estandar
    Black = 0, Blue = 1, Green = 2, Cyan = 3, Red = 4, Magenta = 5, Brown = 6, LightGray = 7, // Colores oscuros
    DarkGray = 8, LightBlue = 9, LightGreen = 10, LightCyan = 11, LightRed = 12, Pink = 13, // Colores claros
    Yellow = 14, White = 15,                            // Amarillo y Blanco
}                                                       // Fin de enum Color

#[derive(Debug, Clone, Copy, PartialEq, Eq)]            // Implementar traits estandar
#[repr(transparent)]                                    // Asegurar el mismo layout en memoria que u8
struct ColorCode(u8);                                   // Estructura envoltorio para el byte de color completo

impl ColorCode {                                        // Implementacion para ColorCode
    fn new(foreground: Color, background: Color) -> ColorCode { // Funcion constructora
        ColorCode((background as u8) << 4 | (foreground as u8)) // Combinar background y foreground en un solo byte
    }                                                   // Fin funcion new
}                                                       // Fin implementacion ColorCode

#[derive(Debug, Clone, Copy, PartialEq, Eq)]            // Implementar traits estandar
#[repr(C)]                                              // Garantizar layout estilo C en memoria
struct ScreenChar {                                     // Estructura que representa un caracter en pantalla
    ascii_character: u8,                                // Codigo ASCII (1 byte)
    color_code: ColorCode,                              // Codigo de color (1 byte)
}                                                       // Fin de struct ScreenChar

const BUFFER_HEIGHT: usize = 25;                        // Altura del buffer VGA (25 lineas)
const BUFFER_WIDTH: usize = 80;                         // Ancho del buffer VGA (80 columnas)

#[repr(transparent)]                                    // Mantener representacion en memoria como el arreglo interno
struct Buffer {                                         // Estructura que representa todo el buffer VGA
    chars: [[Volatile<ScreenChar>; BUFFER_WIDTH]; BUFFER_HEIGHT], // Arreglo 2D de caracteres volatiles
}                                                       // Fin struct Buffer

pub struct Writer {                                     // Estructura para manejar la escritura a la pantalla
    column_position: usize,                             // Columna actual donde se escribira el siguiente caracter
    color_code: ColorCode,                              // Color actual seleccionado
    buffer: &'static mut Buffer,                        // Referencia mutable estatica al buffer en memoria
}                                                       // Fin struct Writer

impl Writer {                                           // Implementacion de metodos para Writer
    pub fn write_byte(&mut self, byte: u8) {            // Escribe un unico byte
        match byte {                                    // Evaluar el byte
            b'\n' => self.new_line(),                   // Si es salto de linea, ir a nueva linea
            byte => {                                   // Para cualquier otro byte
                if self.column_position >= BUFFER_WIDTH { // Si se llega al limite de la linea
                    self.new_line();                    // Saltar a nueva linea
                }                                       // Fin if

                let row = BUFFER_HEIGHT - 1;            // Siempre escribir en la ultima fila
                let col = self.column_position;         // Columna actual

                let color_code = self.color_code;       // Obtener el color actual
                self.buffer.chars[row][col].write(ScreenChar { // Escribir en la posicion usando Volatile
                    ascii_character: byte,              // Caracter a imprimir
                    color_code,                         // Color
                });                                     // Fin write
                self.column_position += 1;              // Avanzar la posicion de la columna
            }                                           // Fin de caso generico
        }                                               // Fin de match
    }                                                   // Fin de write_byte

    fn new_line(&mut self) {                            // Funcion para avanzar una linea (scroll down)
        for row in 1..BUFFER_HEIGHT {                   // Iterar todas las filas excepto la primera
            for col in 0..BUFFER_WIDTH {                // Iterar todas las columnas
                let character = self.buffer.chars[row][col].read(); // Leer caracter de la fila actual
                self.buffer.chars[row - 1][col].write(character); // Escribirlo en la fila anterior
            }                                           // Fin iteracion columnas
        }                                               // Fin iteracion filas
        self.clear_row(BUFFER_HEIGHT - 1);              // Limpiar la ultima fila (que quedo duplicada)
        self.column_position = 0;                       // Reiniciar el contador de columnas a 0
    }                                                   // Fin new_line

    fn clear_row(&mut self, row: usize) {               // Funcion para limpiar una fila completa
        let blank = ScreenChar {                        // Definir un caracter en blanco
            ascii_character: b' ',                      // Espacio en ASCII
            color_code: self.color_code,                // Usando el color de fondo actual
        };                                              // Fin de creacion de caracter blanco
        for col in 0..BUFFER_WIDTH {                    // Iterar por todas las columnas
            self.buffer.chars[row][col].write(blank);   // Sobrescribir con espacio
        }                                               // Fin del bucle
    }                                                   // Fin de clear_row

    pub fn write_string(&mut self, s: &str) {           // Funcion para escribir una cadena (string)
        for byte in s.bytes() {                         // Iterar los bytes de la cadena
            match byte {                                // Evaluar el byte
                0x20..=0x7e | b'\n' => self.write_byte(byte), // Si es un byte imprimible ASCII o nueva linea, imprimir
                _ => self.write_byte(0xfe),             // Para caracteres desconocidos o fuera de rango, usar bloque
            }                                           // Fin match
        }                                               // Fin bucle
    }                                                   // Fin de write_string
}                                                       // Fin implementacion Writer

impl fmt::Write for Writer {                            // Implementar trait Write de core::fmt
    fn write_str(&mut self, s: &str) -> fmt::Result {   // Funcion requerida
        self.write_string(s);                           // Escribir la cadena usando el metodo write_string
        Ok(())                                          // Retornar Ok indicando exito
    }                                                   // Fin de write_str
}                                                       // Fin implementacion trait

#[macro_export]                                         // Exportar la macro print
macro_rules! print {                                    // Definicion de la macro print!
    ($($arg:tt)*) => ($crate::vga_buffer::_print(format_args!($($arg)*))); // Expandir usando argumentos formateados
}                                                       // Fin de macro print

#[macro_export]                                         // Exportar macro println
macro_rules! println {                                  // Definicion de macro println!
    () => ($crate::print!("\n"));                       // Si no hay argumentos, imprimir nueva linea
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*))); // Si hay argumentos, imprimir y agregar nueva linea
}                                                       // Fin de macro println

#[doc(hidden)]                                          // Ocultar de la documentacion publica
pub fn _print(args: fmt::Arguments) {                   // Funcion interna llamada por print! y println!
    use core::fmt::Write;                               // Importar trait Write
    use x86_64::instructions::interrupts;               // Importar modulo de interrupciones

    interrupts::without_interrupts(|| {                 // Ejecutar cierre bloqueando interrupciones hardware
        WRITER.lock().write_fmt(args).unwrap();         // Bloquear WRITER, formatear y escribir (ignorar error de forma segura)
    });                                                 // Fin de ejecucion de cierre
}                                                       // Fin de funcion _print
