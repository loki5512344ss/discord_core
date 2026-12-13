# Built-in traffic capture

## Conclusion
The `LIBDISCORD_NET_CAPTURE_AT_LAUNCH` processing path checked below does not enable
capture. This does not rule out devtools: the repeat check on 2026-12-13 found the
Requests panel and a network capture eligibility check. Operation with a regular
account in this build has not been checked; independent capture requires an external
TLS dump.

## Facts
- String at vaddr `0x191a560`, the only reference found (LEA): `0x1117e7a1` in function `0x1117e745`. [disassembly]
- This function reads `DISCORD_DESKTOP_CDP_SOCKET`, `LIBDISCORD_ENV`, `LIBDISCORD_NET_WATCH`, `LIBDISCORD_NET_CAPTURE_AT_LAUNCH` and frees the strings. [disassembly]
- The result of processing the value (`call 0x1117cebd`, at addresses `0x1117e79c` and `0x1117e7cc`) is unused; the function returns nothing. [disassembly]
- The binary contains the `net::capture` module code and the `net::capture::export` export; HAR fields (`startedDateTime`, `httpVersion`, `queryString`) are visible in the export strings. [strings]

## Not checked
- Whether a regular account can enable capture from devtools; the panel code and eligibility check were found in the repeat investigation below.
- Xref completeness: `scripts/xref.py` does not see references to the string that do not use LEA; the repeat check adds RIP-relative operands and ELF relocations.

## Repeat static check, 2026-12-13

Machine code was read again with GNU objdump, without running Phoenix or modifying
the Ghidra project. Here and below, addresses are ELF vaddr (add
`0x100000` in Ghidra). The observation that the variable is ignored is confirmed for the specific
path `0x1117e745`: the value of `LIBDISCORD_NET_CAPTURE_AT_LAUNCH` is read by the call
`0x1117e7b0`, passed to `0x1117cebd` at address `0x1117e7cc`, and then the string
is freed. The function called through GOT `0x188fa5b0` leads to `0x11b8fb77`;
its code traverses the string from both ends and returns a slice (pointer/length),
rather than writing capture state. The calling function
indeed does not use this slice result. This proves that **this path** does not work,
not that the entire build has no other way to enable capture.

The devtools lead was checked beyond the mere presence of a crate name. An alternative
xref using RIP-relative operands and `.rela.dyn` relocations led from `Export HAR`
(`0x01be3fd5`) to function `0x0eab4372`
(`ui/devtools/panels/requests.rs:582`). This does construct the
Requests panel: `Record` (`0x0eab51a7`), `devtools-requests-record` (`0x0eab51f0`),
`Record bodies` (`0x0eab559f`), `Export HAR` (`0x0eab59cc`, length 10),
`devtools-requests-export-har` (`0x0eab5a25`, length 28) and `Export JSON`
(`0x0eab5a86`). These are machine-code references from the UI, not merely adjacent strings.

From HAR exporter `0x16dd422a` (`net/src/capture/export.rs:48`), GOT
`0x18b8b3f8` identified calling function `0x14645693`. In it, the call to
`0x155f82e0` (`client/src/ops/experiments.rs:503`) at address `0x146456b2`
checks eligibility; on false, branch `0x146456ba` leads to construction of an error
from the literal text **`network capture runs only for staff and in developer builds`**
(`0x05d24c8b`, length 59). On successful eligibility, the following are called in sequence:
`0x145f2f21` (contains the error `no open network capture session`), `0x16dc7eb2`
and exporter `0x16dd422a` at address `0x1464580a`. Thus, this build
contains panel code and a restricted export path. The complete connection between
the Record button handler and session creation, and devtools availability to a regular user,
**are not established by static analysis; live traffic and an interface check are needed**.

The restriction was also found outside export: `0x14604fff`
(`ops-surfaces/src/net_capture.rs:302`) calls the same check
`0x155f82e0` at address `0x1460502a`; the rejection branch at `0x146050b7` uses the same text.
The successful branch tracks open sessions (error `this account already has …
network capture sessions open`), then calls `net::capture` at `0x146051f2`
and `0x1460520c`. A similar guard exists in `0x146451cc`, `0x14645408`,
`0x14645549`, `0x14645879`, `0x146459f4`. This is a shared eligibility check for capture operations,
not just a restriction on the HAR button. The guard conditions use runtime fields;
the literal error text cannot establish the full list of
ways to obtain eligibility.

Phoenix was not run in this session, and no TLS/packets were captured. The previously recorded
capture in `gateway.md` concerns **Electron**, not Phoenix. Therefore TODO #19
remains open; #20 was investigated again and the eligibility restriction was established,
but an alternative working method for a regular account is not confirmed.
