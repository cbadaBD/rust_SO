# Documentación del Proyecto: Sistema Operativo en Rust

Este documento explica cómo funciona cada uno de los archivos implementados en la carpeta `rust_so`, basándonos en las fases de **Barebones** e **Interrupts** descritas en el curso de *Writing an OS in Rust*.

## Archivos de Configuración

### 1. `Cargo.toml`
Es el archivo de configuración principal del gestor de paquetes de Rust (Cargo).
- **¿Qué hace?** Define el nombre del proyecto, la versión y, lo más importante, las **dependencias** (`bootloader`, `x86_64`, `pic8259`, `pc-keyboard`, etc.).
- También configura la herramienta `bootimage`, la cual toma el código compilado y crea un archivo binario arrancable compatible con QEMU.

### 2. `rust-toolchain.toml`
- **¿Qué hace?** Obliga al proyecto a utilizar la versión **Nightly** del compilador de Rust. Necesitamos características experimentales (como `abi_x86_interrupt`) que no están disponibles en la versión estable para poder escribir nuestro propio sistema operativo bare metal.

### 3. `x86_64-blog_os.json` (Target Specification)
- **¿Qué hace?** Describe la arquitectura destino para el compilador.
- Normalmente, Rust compila para el sistema base (ej. Windows, Linux). Como estamos creando un sistema desde cero, este archivo instruye al compilador a apuntar a `x86_64` genérico, sin asumir la existencia de un sistema operativo subyacente (`"os": "none"`), desactivando la *redzone* y forzando estrategias como hacer *abort* en los pánicos.

### 4. `.cargo/config.toml`
- **¿Qué hace?** Le dice a Cargo que utilice automáticamente el target `x86_64-blog_os.json` cada vez que ejecutamos `cargo build` o `cargo run`. También configura que al ejecutar `cargo run`, utilice la herramienta `bootimage runner` (que a su vez invoca a QEMU).

---

## Archivos de Código Fuente (`src/`)

### 5. `src/main.rs` (Barebones / Arrancador)
Este es el archivo principal de ejecución y el núcleo del concepto **Barebones**.
- **`#![no_std]` y `#![no_main]`**: Desactiva la biblioteca estándar y el inicio predeterminado de Rust.
- **`_start`**: Es el punto de entrada real (entry point). El *bootloader* transfiere el control a esta función después de haber inicializado el entorno de 64 bits. Llama a la inicialización general (`init()`) y entra en un bucle infinito de bajo consumo de energía (`hlt_loop`).
- **`panic`**: Define qué sucede cuando el código colapsa (imprime el error en la pantalla y detiene la CPU).

### 6. `src/lib.rs`
Sirve como el archivo principal de la biblioteca del kernel.
- **¿Qué hace?** Expone los diferentes módulos (`vga_buffer`, `interrupts`, `gdt`) y centraliza la función `init()`.
- La función `init()` inicializa la GDT, carga la tabla de interrupciones (IDT), enciende el controlador PIC y por último habilita las interrupciones en el procesador (`x86_64::instructions::interrupts::enable()`).

### 7. `src/vga_buffer.rs` (Drivers & Output)
Controla la salida de texto en la pantalla a través del búfer VGA heredado.
- **¿Qué hace?** Utiliza punteros *unsafe* para apuntar directamente a la dirección de memoria de video `0xb8000`.
- Implementa una estructura `Writer` y macros como `println!` y `print!`. De esta manera, aunque estemos en un entorno sin sistema operativo, tenemos una forma amigable de imprimir datos en la pantalla para depurar, asegurándonos de que esté bloqueado (usando un Mutex) para evitar condiciones de carrera (Race Conditions).

### 8. `src/gdt.rs` (Carga de GDT)
Maneja la **Global Descriptor Table** (GDT) y el Task State Segment (TSS).
- **¿Qué hace?** Carga una GDT personalizada que define los segmentos de código y datos del Kernel.
- **Doble Fallo**: Su propósito más vital aquí es configurar una pila especial e independiente de memoria (IST) en caso de un "Doble Fallo". Si el kernel colapsa porque se quedó sin memoria en su pila principal y no tuviera esta GDT configurada, lanzaría una excepción y causaría un *Triple Fault* (reinicio automático de la PC).

### 9. `src/interrupts.rs` (Gestión de Interrupciones)
Este archivo es el corazón de la gestión de eventos de la CPU y hardware externo.
- **IDT (Interrupt Descriptor Table)**: Contiene el mapa de funciones a llamar cuando ocurre una interrupción.
- **Excepciones**: Registra manejadores para `breakpoint_handler` y `double_fault_handler`.
- **PIC (Programmable Interrupt Controller)**: Remapea las interrupciones del hardware (Timer y Keyboard) para evitar colisiones con las excepciones nativas de la CPU (que usan los índices del 0 al 31). Ubica al Timer en 32 y al Teclado en 33.
- **Timer Handler**: Atiende cada pulso del temporizador del reloj del hardware.
- **Keyboard Handler**: Lee del puerto de entrada `0x60`, captura las teclas presionadas en hardware (scancodes), las procesa usando el crate `pc-keyboard` y las dibuja en pantalla usando nuestra macro `print!`.
