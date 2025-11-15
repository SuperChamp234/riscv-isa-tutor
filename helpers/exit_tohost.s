# Helper: exit_tohost
# Exits the Spike simulator by writing to the tohost address
#
# Usage:
#   Set a0 to your result value (for checking)
#   Then jump to exit_tohost
#   Note: Spike expects value 1 written to tohost to exit cleanly
#
# Example:
#   li a0, 42       # Your result to check
#   j exit_tohost

.globl exit_tohost
exit_tohost:
    # Write 1 to tohost to signal spike to exit
    # Use t5/t6 to avoid conflicts with student code
    la t5, tohost
    li t6, 1
    sw t6, 0(t5)
1:  j 1b            # Loop forever (spike terminates on tohost write)

# These symbols must be defined in your linker script
.section .tohost, "aw", @progbits
.globl tohost
.globl fromhost
.align 6
tohost:   .word 0
fromhost: .word 0
