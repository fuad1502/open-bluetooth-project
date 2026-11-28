# PS7 UART0 <-> UART1 bridge for the PYNQ-Z2.
#
# The SLCR/UART register sequences are based on Xilinx's generated PS7
# init script, for example:
#   $XILINX_VIVADO/data/embeddedsw/sample_sdt/zed/sdt/ps7_init.tcl
#   $XILINX_VIVADO/data/embeddedsw/lib/spm_templates/SPM_ZED_HwPlatform/ps7_init.tcl
# or the board-specific ps7_init.tcl generated in a Vivado project.
#
# The PYNQ-Z2-specific MIO14/15 setup and the ARM UART0 <-> UART1 bridge
# loop are custom.

init
targets zynq.cpu0
halt
cortex_a dbginit

# 1. Unlock SLCR (0xF8000008) and hold FCLKRESETN[3:0] asserted during clock setup
mww phys 0xF8000008 0x0000DF0D
mww phys 0xF8000240 0x0000000F

# 2. Map all 4 OCM banks high (0xFFFC0000 - 0xFFFFFFFF) above the SCU DDR filter
mww phys 0xF8000910 0x0000001F

# 3. Enable PS-PL level shifters (required for EMIO signals)
mww phys 0xF8000900 0x0000000F

# 4. Enable UART0 & UART1 AMBA peripheral clocks (APER_CLK_CTRL)
set aper [read_memory 0xF800012C 32 1 phys]
mww phys 0xF800012C [expr {$aper | 0x00300000}]

# 5. Derive 50 MHz for both uart_ref_clk (0xF8000154) and FCLK_CLK0 (0xF8000170)
set pll_ctrl [read_memory 0xF8000108 32 1 phys]
set pll_stat [read_memory 0xF800010C 32 1 phys]
if {(($pll_ctrl & 0x10) != 0) || (($pll_stat & 0x04) == 0)} {
    set div 1
} else {
    set div [expr {($pll_ctrl >> 12) & 0x7F}]
}
mww phys 0xF8000154 [expr {($div << 8) | 0x03}]
mww phys 0xF8000170 [expr {(1 << 20) | ($div << 8) | 0x00}]

# 6. Pulse UART0 & UART1 software reset cleanly before configuring
mww phys 0xF8000228 0x0000000F
mww phys 0xF8000228 0x00000000

# 7. Route MIO14 (RX: pullup, LVCMOS33, UART0, tristate) & MIO15 (TX) to UART0
mww phys 0xF8000738 0x000016E1
mww phys 0xF800073C 0x000016E0

# 8. Configure UART0 (0xE0000000) and UART1 (0xE0001000) for 115200 8N1
foreach base {0xE0000000 0xE0001000} {
    mww phys [expr {$base + 0x00}] 0x00000003
    mww phys [expr {$base + 0x04}] 0x00000020
    mww phys [expr {$base + 0x18}] 0x0000003E
    mww phys [expr {$base + 0x34}] 0x00000006
    mww phys [expr {$base + 0x00}] 0x00000114
}

# 9. Write ARMv7-A UART0 <-> UART1 FIFO bridge loop in High OCM at 0xFFFF0000
mww phys 0xFFFF0000 0xe590202c
mww phys 0xFFFF0004 0xe3120002
mww phys 0xFFFF0008 0x1a000004
mww phys 0xFFFF000c 0xe591202c
mww phys 0xFFFF0010 0xe3120010
mww phys 0xFFFF0014 0x1a000001
mww phys 0xFFFF0018 0xe5d03030
mww phys 0xFFFF001c 0xe5c13030
mww phys 0xFFFF0020 0xe591202c
mww phys 0xFFFF0024 0xe3120002
mww phys 0xFFFF0028 0x1afffff4
mww phys 0xFFFF002c 0xe590202c
mww phys 0xFFFF0030 0xe3120010
mww phys 0xFFFF0034 0x1afffff1
mww phys 0xFFFF0038 0xe5d13030
mww phys 0xFFFF003c 0xe5c03030
mww phys 0xFFFF0040 0xeaffffee

# 10. Release FCLKRESETN[3:0] and start ARM bridge loop at 0xFFFF0000
mww phys 0xF8000240 0x00000000
reg cpsr 0x000001d3
reg r0 0xE0000000
reg r1 0xE0001000
reg pc 0xFFFF0000
resume
sleep 100
puts "CPU_STATE=[zynq.cpu0 curstate]"
shutdown
