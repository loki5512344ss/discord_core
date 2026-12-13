"""Generate Phoenix architecture docs from functions.tsv and ThirdPartyNotices.html."""

import collections
import html
import re
import sys

tsv, notices, out = sys.argv[1:4]

crates = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0]))  # crate -> file -> [fns, bytes]
for row in open(tsv):
    _, size, path, _, _ = row.rstrip("\n").split("\t")[:5]
    if not path.startswith("discord/"):
        continue
    parts = path.split("/")
    crate = "/".join(parts[1:3]) if parts[1] in ("crates", "desktop", "third_party", "media_engine") else parts[1]
    if parts[1] == "desktop" and parts[2] == "vendor":
        crate = "/".join(parts[1:4])
    entry = crates[crate][path]
    entry[0] += 1
    entry[1] += int(size)

kinds = {
    "crates": "Ядро клиента (платформо-независимые крейты)",
    "desktop": "Десктоп: интерфейс и интеграция с ОС",
    "media_engine": "Медиадвижок",
    "third_party": "Сторонний код в дереве Discord",
}
by_kind = collections.defaultdict(list)
for crate, files in crates.items():
    by_kind[crate.split("/")[0]].append(crate)


def totals(crate):
    files = crates[crate]
    return len(files), sum(f[0] for f in files.values()), sum(f[1] for f in files.values())


lines = ["# Phoenix 2.0.101321: карта кода по крейтам", "",
         "Сгенерировано `scripts/gen_phoenix_docs.py` из `functions.tsv` (функции, привязанные к исходным файлам по путям в panic-сообщениях). "
         "Покрытие неполное: это функции с паниками, не весь код. Назначение крейтов выведено из имён и путей, это предположения.", ""]
for kind in ("crates", "desktop", "media_engine", "third_party"):
    if kind not in by_kind:
        continue
    lines += [f"## {kinds.get(kind, kind)}", "", "| Крейт | Файлов | Функций | Байт | Крупнейшие файлы |", "|---|---|---|---|---|"]
    for crate in sorted(by_kind[kind], key=lambda c: -totals(c)[2]):
        nfiles, nfns, nbytes = totals(crate)
        top = sorted(crates[crate].items(), key=lambda kv: -kv[1][1])[:3]
        names = ", ".join(f"`{p.split('/src/')[-1]}`" for p, _ in top)
        lines.append(f"| `{crate}` | {nfiles} | {nfns} | {nbytes} | {names} |")
    lines.append("")
open(f"{out}/architecture.md", "w").write("\n".join(lines))

text = open(notices, encoding="utf-8", errors="replace").read()
deps = sorted({(m.group(1), m.group(2)) for m in re.finditer(r'crates\.io/crates/([A-Za-z0-9_.-]+)/([0-9][^"\'<>/ ]*)', html.unescape(text))})
lic = ["# Phoenix: сторонние Rust-крейты", "", f"Из `ThirdPartyNotices.html`: {len(deps)} пар имя-версия.", "", "| Крейт | Версия |", "|---|---|"]
lic += [f"| {n} | {v} |" for n, v in deps]
open(f"{out}/dependencies.md", "w").write("\n".join(lic))
print("crates:", len(crates), "deps:", len(deps))
