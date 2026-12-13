# Offline webpack splitting

`split_webpack.mjs` runs with Bun and **does not execute input JS files**: Acorn builds an AST, then numeric webpack/Rspack factories are extracted. Shorthand methods and function/arrow table values are supported. Once a table is found, objects nested in its factories are not counted again as module tables.

The current environment uses already installed Acorn (the Emmet extension for Zed) and Prettier (the Zed installation); absolute import paths are fixed at the start of the script. Another environment requires these libraries and adjusted paths. The script installs nothing and makes no network requests.

Run from the research directory root (which contains `web/modules/`):

```sh
bun test scripts/split_webpack.test.mjs
bun scripts/split_webpack.mjs
bunx --no-install --bun prettier --print-width 100 --write 'web/modules/**/*.js'
bunx --no-install --bun prettier --print-width 100 --check 'web/modules/**/*.js'
```

The Prettier API formats each module during extraction; `bunx --no-install` then normalizes the result with the installed CLI and checks it without automatic downloads. The API and CLI come from the same Prettier 3.10.2 installation; printWidth 100 is used. Six factories required an additional CLI pass after regeneration; the exact reason for the formatting difference was not established separately. The final CLI pass is therefore included in the reproduction commands.

Outputs: `web/modules/<chunk-name>/<id>.js`, `index.tsv`, and `manifest.json`. The size column gives bytes in the reconstructed factory expression before formatting (with `function` added for a shorthand method); this is neither the original TS size nor the formatted file size. The index preserves id instances across all chunks, including repeated ids. The first line is a contextual hint, not a recovered original symbol name.

The `skipReason` filter checks known textual markers of excluded features and two ids classified during the single review of this snapshot; mixed factories are skipped entirely. Their code is not written; any such file from the previous run is deleted. Only a general note remains in the index. The filter is heuristic: it does not prove the absence of every hidden identification feature. Imported minified function names without markers do not reveal their purpose; they cannot automatically be considered semantically allowed. Conservative omissions reduce research completeness.

Rerunning updates current outputs and deletes factories that have become excluded. It does not delete arbitrary unrelated files or remnants of chunks removed from the input folder; when the input set changes, files must be compared with the index separately. The original assets stored here are not modified.
