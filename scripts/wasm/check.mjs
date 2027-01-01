// node scripts/wasm/check.mjs: a mail read inside WebAssembly gives what the native library gives.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const target = join(here, '..', '..', 'target');
const cargo = (args) =>
  execFileSync('cargo', [...args, '--locked', '--target-dir', target], { cwd: here, stdio: ['ignore', 'pipe', 'inherit'] });

cargo(['build', '--lib', '--release', '--target', 'wasm32-unknown-unknown']);
const bytes = readFileSync(join(target, 'wasm32-unknown-unknown/release/mailslit_wasm_check.wasm'));
const wasm = new WebAssembly.Module(bytes);
const imports = WebAssembly.Module.imports(wasm);
if (imports.length > 0) throw new Error(`the module asks for ${JSON.stringify(imports)}`);
const { read_mail, memory } = new WebAssembly.Instance(wasm).exports;
const packed = BigInt.asUintN(64, read_mail());
const inside = Buffer.from(new Uint8Array(memory.buffer, Number(packed >> 32n), Number(packed & 0xffffffffn)));
const native = cargo(['run', '--quiet', '--example', 'native']);
if (inside.length < 200 || !inside.equals(native)) throw new Error(`they differ:\n${inside}\n${native}`);
console.log(`wasm: ${inside.length} bytes of text equal to the native ones, no imports, module of ${bytes.length} bytes`);
