// Offline static extraction. Input factories are parsed, never evaluated.
import { readFile, writeFile, mkdir, readdir, unlink } from 'node:fs/promises';
import { resolve, basename, join } from 'node:path';
import { parse } from 'acorn';
import { format } from 'prettier';

export function splitModules(text) {
  const ast = parse(text, { ecmaVersion: 'latest', sourceType: 'script', allowReturnOutsideFunction: true });
  const result = [];
  function walk(node) {
    if (!node || typeof node !== 'object') return;
    if (node.type === 'ObjectExpression') {
      const props = node.properties.filter(p => p.type === 'Property');
      const factories = props.filter(p => /^\d+$/.test(String(p.key.value ?? p.key.name)) && ['FunctionExpression', 'ArrowFunctionExpression'].includes(p.value.type));
      // Webpack/Rspack module tables have numeric factory keys exclusively.
      if (factories.length && factories.length === node.properties.length) {
        for (const p of factories) {
          const id = String(p.key.value ?? p.key.name);
          const v = p.value;
          const code = p.method ? `function ${text.slice(v.start, v.end)}` : text.slice(v.start, v.end);
          result.push({ id, code, start: p.start, end: p.end });
        }
        return;
      }
    }
    for (const [key, value] of Object.entries(node)) {
      if (key === 'start' || key === 'end') continue;
      if (Array.isArray(value)) value.forEach(walk);
      else if (value && typeof value === 'object') walk(value);
    }
  }
  walk(ast);
  return result;
}

export function skipReason(code, id) {
  // Manual classifications from the single offline review of this snapshot.
  if (['913379', '497029'].includes(String(id))) return 'пропущено: опознавание/телеметрия';
  return /X-Super-Properties|superProperties|super_properties|fingerprint|captcha|hcaptcha|recaptcha|anti.?bot|anti.?automation|integrity.?check|analytics|telemetry|\/science\b|trackWithMetadata|AnalyticsAction|trackedActionData|\.track\s*\(|\.fireSurveyAction\s*\(|ADS_IOS_ATTRIBUTION|metadata_sealed|IDENTIFY.{0,500}properties/i.test(code)
    ? 'пропущено: опознавание/телеметрия' : null;
}

export async function run(root = resolve(import.meta.dir, '..')) {
  const input = join(root, 'web/assets'), output = join(root, 'web/modules');
  await mkdir(output, { recursive: true });
  const rows = ['id\tчанк\tразмер\tпервая осмысленная строка/имя экспорта'];
  const manifest = [];
  for (const file of (await readdir(input)).filter(f => f.endsWith('.js')).sort()) {
    const text = await readFile(join(input, file), 'utf8');
    const modules = splitModules(text), chunk = basename(file, '.js');
    const record = { file, bytes: Buffer.byteLength(text), modules: modules.length, skipped: 0 };
    if (modules.length) await mkdir(join(output, chunk), { recursive: true });
    for (const m of modules) {
      const reason = skipReason(m.code, m.id);
      let label = reason;
      if (!reason) {
        const formatted = await format(`(${m.code});\n`, { parser: 'babel', filepath: 'module.js', printWidth: 100 });
        await writeFile(join(output, chunk, `${m.id}.js`), formatted);
        label = [...formatted.matchAll(/(?:displayName\s*=\s*|getName\(\)\s*\{\s*return\s*)["']([^"']+)["']/g)].map(x => x[1]).join(', ') || formatted.split('\n').find(l => /exports|\bclass\b|\bfunction\s+[a-zA-Z_$]/.test(l) && !/^\(?function\s*\(/.test(l)) || formatted.split('\n')[1] || '(пустая фабрика)';
      } else {
        record.skipped++;
        await unlink(join(output, chunk, `${m.id}.js`)).catch(e => { if (e.code !== 'ENOENT') throw e; });
      }
      rows.push([m.id, chunk, Buffer.byteLength(m.code), label.replace(/[\t\r\n]/g, ' ').slice(0, 220)].join('\t'));
    }
    // Non-module assets (WASM glue/runtime) remain at their original path.
    manifest.push(record);
  }
  await writeFile(join(output, 'index.tsv'), rows.join('\n') + '\n');
  await writeFile(join(output, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
  console.log(JSON.stringify({ chunks: manifest.length, modules: manifest.reduce((s,x)=>s+x.modules,0), skipped: manifest.reduce((s,x)=>s+x.skipped,0), standalone: manifest.filter(x=>!x.modules).map(x=>x.file) }, null, 2));
}
if (import.meta.main) await run(process.argv[2]);
