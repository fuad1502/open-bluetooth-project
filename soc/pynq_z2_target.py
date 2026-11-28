#!/usr/bin/env python3

# NOTE: File skeleton taken from `litex_boards/targets/tul_pynq_z2.py`

from migen import *  # pyright: ignore[reportWildcardImportFromLibrary]

from litex.gen import *

from litex_boards.platforms import tul_pynq_z2


from litex.soc.cores.clock import *
from litex.soc.integration.soc import *
from litex.soc.integration.builder import *
from litex.soc.cores.led import LedChaser

from ble_phy import BlePhy

# CRG ----------------------------------------------------------------------------------------------


class _CRG(LiteXModule):
    def __init__(self, platform, sys_clk_freq, use_ps7_clk=False):
        self.rst = Signal()
        self.cd_sys = ClockDomain()

        # # #

        if use_ps7_clk:
            assert sys_clk_freq == 100e6
            self.comb += ClockSignal("sys").eq(
                ClockSignal("ps7")
            )  # pyright: ignore[reportOperatorIssue]
            self.comb += ResetSignal("sys").eq(
                ResetSignal("ps7") | self.rst
            )  # pyright: ignore[reportOperatorIssue]
        else:
            self.pll = pll = S7PLL(speedgrade=-1)
            self.comb += pll.reset.eq(  # pyright: ignore[reportOperatorIssue]
                self.rst
            )  # ensure that ethernet is connected otherwise the CPU will reset every 2-3 seconds
            pll.register_clkin(platform.request("clk125"), 125e6)
            pll.create_clkout(self.cd_sys, sys_clk_freq)
            platform.add_false_path_constraints(
                self.cd_sys.clk, pll.clkin
            )  # Ignore sys_clk to pll.clkin path created by SoC's rst.


# BaseSoC ------------------------------------------------------------------------------------------


class BaseSoC(SoCCore):
    def __init__(self, sys_clk_freq=100e6, use_ps7_uart=True, **kwargs):
        platform = tul_pynq_z2.Platform()

        # CRG --------------------------------------------------------------------------------------
        self.crg = _CRG(platform, sys_clk_freq)

        # SoCCore ----------------------------------------------------------------------------------
        if use_ps7_uart:
            # Route the LiteX UART to the PS7 EMIO UART1. The PS7 is initialized after
            # bitstream loading by bridge_uart.tcl, which also bridges PS UART0 (the onboard
            # USB-UART) to UART1. See soc/openocd/bridge_uart.tcl.
            uart_pads = Record([("tx", 1), ("rx", 1)])
            kwargs["uart_name"] = "serial"
        else:
            # Use the Pmod USB-UART adapter on JB.
            uart_pads = None
            if kwargs.get("uart_name", "serial") == "serial":
                kwargs["uart_name"] = "usb_uart"
        SoCCore.__init__(
            self,
            platform,
            sys_clk_freq,
            ident="LiteX SoC on Pynq Z2",
            uart_pads=uart_pads,
            **kwargs,
        )

        # Zynq7000 Integration ---------------------------------------------------------------------
        if kwargs.get("cpu_type", None) == "zynq7000":
            raise NotImplementedError

        # PS7 EMIO UART ----------------------------------------------------------------------------
        if use_ps7_uart:
            self.specials += (  # pyright: ignore[reportOperatorIssue]
                Instance(
                    "PS7",
                    o_EMIOUART1TX=uart_pads.rx,  # pyright: ignore[reportAttributeAccessIssue, reportOptionalMemberAccess]
                    i_EMIOUART1RX=uart_pads.tx,  # pyright: ignore[reportAttributeAccessIssue, reportOptionalMemberAccess]
                    i_EMIOUART1CTSN=0,
                    i_EMIOUART1DCDN=0,
                    i_EMIOUART1DSRN=0,
                    i_EMIOUART1RIN=0,
                )
            )

        # BLE PHY ----------------------------------------------------------------------------------
        led3 = platform.request("user_led", 3)
        btn3 = platform.request("user_btn", 3)

        self.submodules.ble_phy = (  # pyright: ignore[reportAttributeAccessIssue]
            BlePhy(
                platform=platform,
                led3_pad=led3,
                btn3_pad=btn3,
            )
        )


# Build --------------------------------------------------------------------------------------------


def main():
    from litex.build.parser import LiteXArgumentParser
    from litex_boards.extensions.pmod import add_pmod_args, add_pmods

    parser = LiteXArgumentParser(
        platform=tul_pynq_z2.Platform, description="LiteX SoC on Pynq Z2."
    )
    parser.add_target_argument(
        "--sys-clk-freq",
        default=100e6,
        type=float,
        help="System clock frequency.",
    )
    parser.add_target_argument(
        "--use-usb-uart",
        action="store_true",
        help="Use the Pmod USB-UART on JB instead of the PS7 EMIO UART.",
    )
    add_pmod_args(parser)
    args = parser.parse_args()

    soc = BaseSoC(
        sys_clk_freq=args.sys_clk_freq,
        use_ps7_uart=not args.use_usb_uart,
        **parser.soc_argdict,
    )
    add_pmods(soc, args.pmod)
    builder = Builder(soc, **parser.builder_argdict)
    if args.build:
        builder.build(**parser.toolchain_argdict)

    if args.load:
        prog = soc.platform.create_programmer()
        prog.load_bitstream(
            builder.get_bitstream_filename(mode="sram"), device=1
        )


if __name__ == "__main__":
    main()
