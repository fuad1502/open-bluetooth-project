from pathlib import Path

from migen import *  # pyright: ignore[reportWildcardImportFromLibrary]

from litex.gen import *
from litex.soc.interconnect.csr import *


class BlePhy(LiteXModule):
    def __init__(self, platform, led3_pad, btn3_pad):
        self.ctrl = CSRStorage(
            1, description="Write 1 to turn LED3 on, 0 to turn off"
        )
        self.status = CSRStatus(
            1, description="Reads synchronized state of BUTTON3"
        )

        sv_path = Path(__file__).resolve().parent / "rtl" / "test.sv"
        platform.add_source(str(Path(sv_path).resolve()))

        self.specials += Instance(  # pyright: ignore[reportOperatorIssue]
            "test",
            i_clk=ClockSignal("sys"),
            i_rst=ResetSignal("sys"),
            i_ctrl_in=self.ctrl.storage,
            i_btn3_in=btn3_pad,
            o_led3_out=led3_pad,
            o_status_out=self.status.status,
        )
