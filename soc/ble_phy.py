from pathlib import Path

from migen import *  # pyright: ignore[reportWildcardImportFromLibrary]

from litex.gen import *
from litex.soc.interconnect.csr import *


class BlePhy(LiteXModule):
    def __init__(self, platform):
        verilator_file = (
            Path(__file__).resolve().parent / ".." / "phy" / "ble_phy.f"
        )

        with open(verilator_file, "r") as f:
            paths = f.readlines()
            for path in paths:
                platform.add_source(path.strip())

        self.header = CSRStatus(16, description="")
        self.timestamp = CSRStatus(64, description="")
        self.aa = CSRStatus(32, description="")
        self.ch_idx = CSRStatus(6, description="")
        self.valid = CSRStatus(1, description="")
        self.pdu_len = CSRStatus(8, description="")
        self.pending = CSRStorage(1, reset=1, description="")

        self.specials += Instance(  # pyright: ignore[reportOperatorIssue]
            "ble_phy_TopEmul",
            i_i_aa=Constant(0x8E89BED6),
            i_i_ch_idx=Constant(39),
            i_i_abort=Constant(0),
            o_o_header=self.header.status,
            o_o_timestamp=self.timestamp.status,
            o_o_aa=self.aa.status,
            o_o_ch_idx=self.ch_idx.status,
            o_o_valid=self.valid.status,
            o_o_pdu_len=self.pdu_len.status,
            o_o_header_detect=Signal(),
            o_o_pdu_detect=Signal(),
            i_i_header_pending=self.pending.storage,
            i_i_pdu_pending=self.pending.storage,
            i_i_buf_read_ptr=Constant(0),
            o_o_buf_read_data=Signal(),
            o_o_buf_head_ptr=Signal(),
            i_i_clk=ClockSignal("sys"),
            i_i_rst=~ResetSignal("sys"),
            i_i_clk_en=Constant(1),
        )
