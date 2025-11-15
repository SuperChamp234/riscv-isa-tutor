# NAME: module-00/02-memory
# MODE: run
# HINT: Use sb (store byte) to write to memory and lb (load byte) to read from memory

# Exercise: Memory Store and Load
#
# Your task: 
# 1. Store the value 42 (0x2A) as a byte into the 'my_data' variable
# 2. Load that byte back into a register
# 3. Return the loaded value (it should be 42)
#
# RISC-V memory instructions:
#   sb rs2, offset(rs1)   # Store byte: mem[rs1+offset] = rs2[7:0]
#   lb rd, offset(rs1)    # Load byte:  rd = sign_extend(mem[rs1+offset][7:0])
#   la rd, symbol         # Load address of symbol into rd
#
# Note: We're using byte operations for simplicity

# TODO: Remove below line if you are done with the exercise
# I AM NOT DONE

.global _start

.section .data
my_data:
    .byte 0    # Reserve 1 byte, initialized to 0

.section .text.init
_start:
    # TODO: Load the value 42 into a register
    li t0, 42
    
    # TODO: Load the address of my_data
    la t1, my_data
    
    # TODO: Store the byte to memory
    sb t0, 0(t1)
    
    # TODO: Load the byte back from memory into a0
    lb a0, 0(t1)
    
    # Exit using helper
    j exit_tohost

# Include the exit helper
.include "helpers/exit_tohost.s"
