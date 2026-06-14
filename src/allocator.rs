use x86_64::{                                           // Importar modulos del crate x86_64
    structures::paging::{                               // Importar estructuras de paginacion
        mapper::MapToError, FrameAllocator, Mapper, Page, PageTableFlags, Size4KiB, // Importar tipos para paginacion
    },                                                  // Fin de la importacion de paging
    VirtAddr,                                           // Importar direccion virtual
};                                                      // Fin del bloque de importaciones

use linked_list_allocator::LockedHeap;                  // Importar LockedHeap del crate linked_list_allocator

#[global_allocator]                                     // Atributo para definir el asignador global de memoria
static ALLOCATOR: LockedHeap = LockedHeap::empty();     // Instancia global estatica del asignador de heap vacio

pub const HEAP_START: usize = 0x4444_4444_0000;         // Direccion virtual de inicio del heap
pub const HEAP_SIZE: usize = 100 * 1024;                // Tamano del heap (100 KiB)

pub fn init_heap(                                       // Funcion para inicializar el heap
    mapper: &mut impl Mapper<Size4KiB>,                 // Referencia mutable al mapper de paginas
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,// Referencia mutable al asignador de marcos
) -> Result<(), MapToError<Size4KiB>> {                 // Retorna Ok o un error de mapeo
    let page_range = {                                  // Bloque para calcular el rango de paginas del heap
        let heap_start = VirtAddr::new(HEAP_START as u64); // Direccion virtual de inicio
        let heap_end = heap_start + HEAP_SIZE - 1u64;   // Direccion virtual de fin (inclusiva)
        let heap_start_page = Page::containing_address(heap_start); // Obtener pagina inicial
        let heap_end_page = Page::containing_address(heap_end);     // Obtener pagina final
        Page::range_inclusive(heap_start_page, heap_end_page)       // Crear rango inclusivo de paginas
    };                                                  // Fin del bloque page_range

    for page in page_range {                            // Iterar sobre cada pagina del rango del heap
        let frame = frame_allocator                     // Solicitar un marco fisico libre
            .allocate_frame()                           // Asignar el marco
            .ok_or(MapToError::FrameAllocationFailed)?; // Retornar error si falla la asignacion
        let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE; // Banderas: presente y escribible
        unsafe {                                        // Bloque inseguro para mapear la memoria
            mapper.map_to(page, frame, flags, frame_allocator)?.flush(); // Mapear pagina a marco y limpiar TLB
        }                                               // Fin del bloque inseguro
    }                                                   // Fin del bucle for

    unsafe {                                            // Bloque inseguro para inicializar el asignador
        ALLOCATOR.lock().init(HEAP_START, HEAP_SIZE);   // Bloquear e inicializar el heap con inicio y tamano
    }                                                   // Fin del bloque inseguro

    Ok(())                                              // Retornar Ok indicando exito
}                                                       // Fin de la funcion init_heap
