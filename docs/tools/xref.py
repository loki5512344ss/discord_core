"""Find code that references a string via RIP-relative LEA.

Usage: xref.py <binary> <functions.tsv> <string>
"""

import struct
import sys

import numpy as np
from elftools.elf.elffile import ELFFile

binary, tsv, needle = sys.argv[1], sys.argv[2], sys.argv[3].encode()
elf = ELFFile(open(binary, "rb"))
ro = elf.get_section_by_name(".rodata")
text = elf.get_section_by_name(".text")
hdr = elf.get_section_by_name(".eh_frame_hdr")
ro_data, ro_addr = ro.data(), ro["sh_addr"]

found = []
pos = ro_data.find(needle)
while pos >= 0:
    found.append(ro_addr + pos)
    pos = ro_data.find(needle, pos + 1)
print("string at:", [hex(a) for a in found])

h = hdr.data()
count = struct.unpack_from("<I", h, 8)[0]
starts = np.sort(
    np.frombuffer(h, dtype="<i4", count=count * 2, offset=12)[0::2].astype(np.int64)
    + hdr["sh_addr"]
)
b = np.frombuffer(text.data(), dtype=np.uint8)
n = len(b) - 7
hits = np.flatnonzero(
    ((b[:n] == 0x48) | (b[:n] == 0x4C)) & (b[1 : n + 1] == 0x8D) & ((b[2 : n + 2] & 0xC7) == 0x05)
)
disp = sum(b[hits + 3 + i].astype(np.uint32) << (8 * i) for i in range(4)).astype(np.int32)
sources = text["sh_addr"] + hits
targets = sources + 7 + disp.astype(np.int64)
names = {int(r.split("\t")[0], 16): r.split("\t")[2:4] for r in open(tsv)}
for src, dst in zip(sources[np.isin(targets, found)], targets[np.isin(targets, found)]):
    fn = int(starts[np.searchsorted(starts, src, side="right") - 1])
    print(f"ref at {int(src):x} -> {int(dst):x} in function {fn:x} {names.get(fn, '?')}")
