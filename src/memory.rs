use x86_64::{                                           // Importar utilidades de x86_64
    structures::paging::{                               // Importar estructuras de paginacion
        FrameAllocator, Mapper, OffsetPageTable, Page, PageTable, PhysFrame, Size4KiB, // Tipos de paginacion
    },                                                  // Fin de importacion de paginacion
    PhysAddr, VirtAddr,                                 // Direcciones fisicas y virtuales
};                                                      // Fin del bloque de importaciones

/// Initialize a new OffsetPageTable.
///
/// This function is unsafe because the caller must guarantee that the
/// complete physical memory is mapped to virtual memory at the passed
/// `physical_memory_offset`. Also, this function must be only called once
/// to avoid aliasing `&mut` references (which is undefined behavior).
pub unsafe fn init(physical_memory_offset: VirtAddr) -> OffsetPageTable<'static> { // Inicializar la tabla de paginas
    let level_4_table = active_level_4_table(physical_memory_offset); // Obtener tabla de nivel 4 activa
    OffsetPageTable::new(level_4_table, physical_memory_offset) // Crear nueva OffsetPageTable
}                                                       // Fin de funcion init

/// Returns a mutable reference to the active level 4 table.
///
/// This function is unsafe because the caller must guarantee that the
/// complete physical memory is mapped to virtual memory at the passed
/// `physical_memory_offset`. Also, this function must be only called once
/// to avoid aliasing `&mut` references (which is undefined behavior).
unsafe fn active_level_4_table(physical_memory_offset: VirtAddr) -> &'static mut PageTable { // Obtener L4 table
    use x86_64::registers::control::Cr3;                // Importar registro CR3 (contiene el directorio de paginas)

    let (level_4_table_frame, _) = Cr3::read();         // Leer el marco de la tabla L4 desde CR3

    let phys = level_4_table_frame.start_address();     // Obtener direccion fisica del marco L4
    let virt = physical_memory_offset + phys.as_u64();  // Calcular la direccion virtual
    let page_table_ptr: *mut PageTable = virt.as_mut_ptr(); // Convertir a un puntero mutable

    &mut *page_table_ptr // unsafe                      // Retornar una referencia mutable
}                                                       // Fin de funcion active_level_4_table

use bootloader::bootinfo::MemoryMap;                    // Importar MemoryMap del bootloader
use bootloader::bootinfo::MemoryRegionType;             // Importar MemoryRegionType

/// A FrameAllocator that returns usable frames from the bootloader's memory map.
pub struct BootInfoFrameAllocator {                     // Estructura del asignador de marcos
    memory_map: &'static MemoryMap,                     // Referencia estatica al mapa de memoria
    next: usize,                                        // Indice del siguiente marco
}                                                       // Fin de la estructura

impl BootInfoFrameAllocator {                           // Implementacion para BootInfoFrameAllocator
    /// Create a FrameAllocator from the passed memory map.
    ///
    /// This function is unsafe because the caller must guarantee that the passed
    /// memory map is valid. The main requirement is that all frames that are marked
    /// as `USABLE` in it are really unused.
    pub unsafe fn init(memory_map: &'static MemoryMap) -> Self { // Inicializar el asignador de marcos
        BootInfoFrameAllocator {                        // Crear la instancia
            memory_map,                                 // Guardar el mapa de memoria
            next: 0,                                    // Iniciar el indice en 0
        }                                               // Fin de la creacion
    }                                                   // Fin de la funcion init

    /// Returns an iterator over the usable frames specified in the memory map.
    fn usable_frames(&self) -> impl Iterator<Item = PhysFrame> { // Funcion para iterar marcos utilizables
        // get usable regions from memory map
        let regions = self.memory_map.iter();           // Obtener iterador de las regiones de memoria
        let usable_regions = regions.filter(|r| r.region_type == MemoryRegionType::Usable); // Filtrar regiones usables
        // map each region to its address range
        let addr_ranges = usable_regions.map(|r| r.range.start_addr()..r.range.end_addr()); // Mapear rangos de direccion
        // transform to an iterator of frame start addresses
        let frame_addresses = addr_ranges.flat_map(|r| r.step_by(4096)); // Obtener direcciones saltando de 4KiB en 4KiB
        // create `PhysFrame` types from the start addresses
        frame_addresses.map(|addr| PhysFrame::containing_address(PhysAddr::new(addr))) // Crear estructuras PhysFrame
    }                                                   // Fin de funcion usable_frames
}                                                       // Fin de la implementacion

unsafe impl FrameAllocator<Size4KiB> for BootInfoFrameAllocator { // Implementar trait FrameAllocator
    fn allocate_frame(&mut self) -> Option<PhysFrame> { // Funcion para asignar un marco fisico
        let frame = self.usable_frames().nth(self.next); // Obtener el n-esimo marco utilizable
        self.next += 1;                                 // Incrementar el indice
        frame                                           // Retornar el marco (o None)
    }                                                   // Fin de la funcion
}                                                       // Fin de la implementacion del trait
