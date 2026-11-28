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
    def __init__(self, sys_clk_freq=100e6, **kwargs):
        platform = tul_pynq_z2.Platform()

        # CRG --------------------------------------------------------------------------------------
        self.crg = _CRG(platform, sys_clk_freq)

        # SoCCore ----------------------------------------------------------------------------------
        if kwargs["uart_name"] == "serial":
            if kwargs.get("uart_name", "serial") == "serial":
                kwargs["uart_name"] = "usb_uart"  # Use USB-UART Pmod on JB.
        SoCCore.__init__(
            self, platform, sys_clk_freq, ident="LiteX SoC on Pynq Z2", **kwargs
        )

        # Zynq7000 Integration ---------------------------------------------------------------------
        if kwargs.get("cpu_type", None) == "zynq7000":
            raise NotImplementedError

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
    add_pmod_args(parser)
    args = parser.parse_args()

    soc = BaseSoC(sys_clk_freq=args.sys_clk_freq, **parser.soc_argdict)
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
