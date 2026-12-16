/* O programa começa em 0x10000, com a entrada primeiro e as constantes junto. */
SECTIONS
{
    . = 0x10000;
    .text : {
        *(.text.start)
        *(.text*)
        *(.rodata*)
        . = ALIGN(4);
    }
    /DISCARD/ : { *(.eh_frame*) *(.comment) *(.note*) }
}
