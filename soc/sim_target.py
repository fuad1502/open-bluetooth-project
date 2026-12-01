#!/usr/bin/env python3

from migen import *  # pyright: ignore[reportWildcardImportFromLibrary]

from litex.tools import litex_sim

from ble_phy import BlePhy


class BlePhySimSoC(litex_sim.SimSoC):
    def __init__(self, **kwargs):
        super().__init__(**kwargs)

        self.submodules.ble_phy = (  # pyright: ignore[reportAttributeAccessIssue]
            BlePhy(
                platform=self.platform,
            )
        )
        self.irq.add("ble_phy")


if __name__ == "__main__":
    litex_sim.SimSoC = BlePhySimSoC
    litex_sim.main()
