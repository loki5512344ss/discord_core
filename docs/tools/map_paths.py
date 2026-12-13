"""Map functions of a stripped Rust ELF to source files via panic Location structs.

Usage: map_paths.py <binary> <out.tsv>
Output columns: function vaddr (hex), size, source path, first line, all paths.
"""

import collections
import re
import struct
import sys

import numpy as np
from elftools.elf.elffile import ELFFile

binary, out = sys.argv[1], sys.argv[2]
elf = ELFFile(open(binary, "rb"))


def section(name):
    s = elf.get_section_by_name(name)
    return s["sh_addr"], s.data()


ro_addr, ro = section(".rodata")
data_addr, data = section(".data.rel.ro")
text_addr, text = section(".text")
hdr_addr, hdr = section(".eh_frame_hdr")

# Pointers in a PIE are filled by relative relocations; collect slot -> target.
pointers = {}
for s in elf.iter_sections():
    if s["sh_type"] == "SHT_RELA":
        for r in s.iter_relocations():
            if r["r_info_type"] == 8:  # R_X86_64_RELATIVE
                pointers[r["r_offset"]] = r["r_addend"]
    elif s["sh_type"] == "SHT_RELR":
        for r in s.iter_relocations():
            off = r["r_offset"]
            if data_addr <= off < data_addr + len(data):
                pointers[off] = struct.unpack_from("<Q", data, off - data_addr)[0]
print("relocations:", len(pointers))

# Location { file_ptr: u64, file_len: u64, line: u32, col: u32 }
locations = {}
for slot, target in pointers.items():
    off = slot - data_addr
    if not (0 <= off <= len(data) - 24 and ro_addr <= target < ro_addr + len(ro)):
        continue
    length, line, col = struct.unpack_from("<QII", data, off + 8)
    if not (4 <= length <= 300 and 0 < line < 200000 and 0 < col < 1000):
        continue
    raw = ro[target - ro_addr : target - ro_addr + length]
    if raw.endswith(b".rs") and re.fullmatch(rb"[\x20-\x7e]+", raw):
        # Strip the build prefix: .../misc/incubator/libdiscord/... -> discord/...
        path = re.sub(r"^.*?/incubator/lib(?=discord/)", "", raw.decode())
        locations[slot] = (path, line)
print("panic locations:", len(locations))

# .eh_frame_hdr: version, 3 encodings, eh_frame_ptr, fde_count, then sorted pairs.
assert hdr[:4] == b"\x01\x1b\x03\x3b", hdr[:4]
count = struct.unpack_from("<I", hdr, 8)[0]
table = np.frombuffer(hdr, dtype="<i4", count=count * 2, offset=12)
starts = np.sort(table[0::2].astype(np.int64) + hdr_addr)
print("functions:", len(starts))

# RIP-relative LEA: REX.W(48|4c) 8d modrm(mod=00, rm=101) disp32
b = np.frombuffer(text, dtype=np.uint8)
n = len(b) - 7
hits = np.flatnonzero(
    ((b[:n] == 0x48) | (b[:n] == 0x4C)) & (b[1 : n + 1] == 0x8D) & ((b[2 : n + 2] & 0xC7) == 0x05)
)
disp = (
    b[hits + 3].astype(np.uint32)
    | (b[hits + 4].astype(np.uint32) << 8)
    | (b[hits + 5].astype(np.uint32) << 16)
    | (b[hits + 6].astype(np.uint32) << 24)
).astype(np.int32)
sources = text_addr + hits
targets = sources + 7 + disp.astype(np.int64)
mask = np.isin(targets, np.fromiter(locations, dtype=np.int64))
sources, targets = sources[mask], targets[mask]
owners = np.searchsorted(starts, sources, side="right") - 1

refs = collections.defaultdict(list)
for owner, target in zip(owners.tolist(), targets.tolist()):
    if owner >= 0:
        refs[owner].append(locations[target])


def own(path):
    return path.startswith(("discord/", "discord_common/")) or "/discord_common/" in path


rows = 0
with open(out, "w") as f:
    for i in sorted(refs):
        # Inlined std/third-party code also leaves locations; prefer Discord's own.
        mine = [r for r in refs[i] if own(r[0])]
        pool = mine or refs[i]
        path = collections.Counter(p for p, _ in pool).most_common(1)[0][0]
        line = min(l for p, l in pool if p == path)
        size = int(starts[i + 1] - starts[i]) if i + 1 < len(starts) else 0
        every = ",".join(sorted({p for p, _ in refs[i]}))
        f.write(f"{int(starts[i]):x}\t{size}\t{path}\t{line}\t{every}\n")
        rows += 1
print("mapped functions:", rows)
