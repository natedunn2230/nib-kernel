/* Nib kernel layout for x86_64 under Limine.
   Limine loads the kernel in the top 2 GiB of the address space (the
   "higher half"), already in 64-bit mode with paging on, and jumps to kmain. */
OUTPUT_FORMAT(elf64-x86-64)
ENTRY(kmain)

/* One loadable segment per permission set: Limine maps each with matching
   page permissions (read-only, executable, writable). */
PHDRS
{
    limine_requests PT_LOAD;
    text            PT_LOAD;
    rodata          PT_LOAD;
    data            PT_LOAD;
}

SECTIONS
{
    . = 0xffffffff80000000;

    /* Limine scans this section for requests (memory map, framebuffer, ...)
       and writes pointers to its responses into them. */
    .limine_requests : {
        KEEP(*(.limine_requests_start))
        KEEP(*(.limine_requests))
        KEEP(*(.limine_requests_end))
    } :limine_requests

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .text : { *(.text .text.*) } :text

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .rodata : { *(.rodata .rodata.*) } :rodata

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .data : { *(.data .data.*) } :data
    .bss  : { *(.bss .bss.*) *(COMMON) } :data

    /DISCARD/ : { *(.eh_frame*) *(.note .note.*) }
}
