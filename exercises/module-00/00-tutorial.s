# NAME: module-00/00-tutorial
# MODE: run
# HINT: This exercise just tests that your toolchain is set up correctly. No changes needed!

# Welcome to RISC-V ISA Tutor!
#
# This is the tutorial exercise for Module 0: Getting Started
# It demonstrates that your RISC-V toolchain is set up correctly.
#
# This program runs bare-metal on Spike (no operating system).
# It writes to the 'tohost' address to signal success and exit.
#
# Read through the code below to understand how it works.
# Once you understand it, remove the "I AM NOT DONE" comment to proceed!


.global _start

.section .text.init
_start:
    # Set a0 to 1 to indicate success
    li a0, 1
    
    # Exit using helper
    j exit_tohost

# Include the exit helper
.include "helpers/exit_tohost.s"
