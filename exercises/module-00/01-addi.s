# NAME: module-00/01-addi
# MODE: run
# HINT: Use the addi instruction to add immediate values. Remember: addi rd, rs1, imm

# Exercise: Add Immediate Instruction (addi)
#
# Your task: Compute x5 = 7 + 13 using RISC-V instructions
# Expected result: x5 should contain 20
#
# The addi instruction adds an immediate value to a register:
#   addi rd, rs1, imm    # rd = rs1 + imm
#
# Steps:
# 1. Load 7 into a register (you can use addi with x0/zero register)
# 2. Add 13 to get 20
# 3. Store the result in x5
# 4. Move the result to a0 (the register checked for success)
# 5. Exit with that value

# TODO: Remove below line if you are done with the exercise
# I AM NOT DONE

.global _start

.section .text.init
_start:
    # TODO: Your code here!
    # HINT: addi x5, x0, 7    # x5 = 0 + 7
    # HINT: addi x5, x5, 13   # x5 = x5 + 13
    
    # TODO: Move result to a0 for checking
    # HINT: mv a0, x5
    
    # Exit using helper
    j exit_tohost

# Include the exit helper
.include "helpers/exit_tohost.s"

