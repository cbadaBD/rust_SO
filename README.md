# 🦀 rust_so — Sistema Operativo en Rust

Un kernel bare-metal de 64 bits escrito en Rust, basado en la serie [*Writing an OS in Rust*](https://os.phil-opp.com/) de Philipp Oppermann.

## ✨ Características implementadas

| Módulo | Descripción |
|---|---|
| **VGA Buffer** | Driver de texto que escribe directamente en `0xb8000`, con soporte de `print!` / `println!` |
| **GDT** | Global Descriptor Table con TSS y pila dedicada para Double Fault (IST) |
| **IDT / Interrupciones** | Interrupt Descriptor Table con manejadores para Breakpoint, Double Fault, Timer y Teclado |
| **PIC 8259** | Controlador programable de interrupciones remapeado para evitar colisiones con excepciones de CPU |
| **Teclado PS/2** | Lectura de scancodes desde el puerto `0x60` y conversión a caracteres con `pc-keyboard` |

## 🏗️ Arquitectura del Proyecto

```
rust_so/
├── src/
│   ├── main.rs          # Entry point (_start), panic handler, hlt_loop
│   ├── lib.rs           # Biblioteca del kernel: init(), declaración de módulos
│   ├── vga_buffer.rs    # Driver de pantalla VGA
│   ├── gdt.rs           # Global Descriptor Table + TSS
│   └── interrupts.rs    # IDT, manejadores de interrupciones y PIC
├── .cargo/
│   └── config.toml      # Target personalizado + bootimage runner
├── x86_64-blog_os.json  # Especificación de arquitectura bare-metal
├── rust-toolchain.toml  # Fija la versión Nightly del compilador
├── Cargo.toml           # Dependencias del proyecto
├── Cargo.lock           # Versiones exactas de dependencias (reproducibilidad)
├── setup.sh             # Script de instalación automática de requisitos
└── DOCUMENTACION_SO.md  # Documentación detallada de cada módulo
```

## 🚀 Inicio Rápido (Setup automático)

```bash
git clone https://github.com/TU_USUARIO/rust_so.git
cd rust_so
chmod +x setup.sh
./setup.sh       # Instala QEMU, Rust Nightly, llvm-tools y bootimage
cargo run        # Compila y arranca el OS en QEMU
```

> El script `setup.sh` detecta automáticamente tu distribución (Ubuntu, Debian, Arch, Fedora, etc.)

## 🔧 Setup Manual (alternativa)

Si prefieres instalar los requisitos uno por uno:

### 1. Instalar QEMU

```bash
# Ubuntu / Debian
sudo apt install qemu-system-x86

# Arch Linux
sudo pacman -S qemu-system-x86

# Fedora
sudo dnf install qemu-system-x86
```

### 2. Instalar Rust con rustup

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 3. Instalar la toolchain del proyecto

El archivo `rust-toolchain.toml` fija la versión `nightly-2024-07-01` y descarga
automáticamente los componentes `rust-src` y `llvm-tools-preview`:

```bash
rustup show   # Lee rust-toolchain.toml e instala lo necesario
```

### 4. Instalar bootimage

```bash
cargo install bootimage
```

## ▶️ Comandos

```bash
cargo run     # Compilar y arrancar en QEMU
cargo build   # Solo compilar
cargo test    # Ejecutar tests
```

## 🧠 Conceptos Aplicados

- **`#![no_std]` / `#![no_main]`** — Entorno bare-metal sin biblioteca estándar
- **Custom Target** — Compilación para `x86_64` sin OS subyacente
- **Bootimage** — Generación de imagen arrancable con el bootloader de Phil Oppermann
- **Unsafe Rust** — Acceso directo a puertos I/O y memoria de video
- **Spin Mutex** — Exclusión mutua sin OS (sin `std::sync`)
- **`abi_x86_interrupt`** — Convención de llamada especial para handlers de interrupción (feature nightly)

## 📖 Recursos

- [Writing an OS in Rust](https://os.phil-opp.com/) — Tutorial base
- [OSDev Wiki](https://wiki.osdev.org/) — Referencia técnica de hardware x86
- [Rust Reference (Nightly)](https://doc.rust-lang.org/nightly/reference/)

## 📄 Licencia

MIT
